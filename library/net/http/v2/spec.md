# net/http/v2/spec

Compile-time TLA+-style explicit-state model of RFC 9113 HTTP/2 multiplexing, strict `CONTINUATION` locking, flow-control window safety, monotonic stream-IDs (no closed-stream reopen), CVE-2023-44487 Rapid-Reset flood defense, absorbing `GOAWAY`/`Closed` states, stream completion liveness, and abstract multiplexed HTTP refinement (`net/http/v2/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/v2/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/v2/spec/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/v2/spec">Search module</a><a href="/reference-sources/net/http/v2/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/nat](../../../data/nat.md), [data/option](../../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M7 (`Http2Machine`): compile-time TLA+-style explicit-state
model of RFC 9113 HTTP/2 multiplexing, strict `CONTINUATION` locking,
flow-control window safety, monotonic stream-IDs (no closed-stream reopen),
CVE-2023-44487 Rapid-Reset flood defense, absorbing `GOAWAY`/`Closed`
states, stream completion liveness, and abstract multiplexed HTTP refinement
(`Net.Http.V2.Spec`).

Exhaustively verified at compile time (`max_states = 8192`, `capped: false`,
`0 violations` under `CINCH_MODEL_FAIL_ON_CAPPED=1`):
  * `h2SafetyInvariants` (`always`):
      - No `CONTINUATION` interleaving: `cont-lock /= 0 => active-cont` and
        `not cont-interleaved`, and at most one stream holds the lock.
      - Flow-control safety: `not send-exceeded-window` and `send-win <= 1`.
      - No closed-stream reopen & monotonic stream IDs:
        `not closed-reopened`, `s1-closed-ever => s1 == MSClosed`,
        `s2-closed-ever => s2 == MSClosed`, and `max-sid` tracks opened IDs.
      - CVE-2023-44487 Rapid-Reset flood cap:
        `reset-budget-exceeded => (conn-phase == MGoAway || conn-phase == MClosed)`.
  * `goawayAbsorbing` & `closedAbsorbing` (`stable`):
      - Once `MGoAway` is entered, connection stays in `MGoAway` or `MClosed`.
      - Once `MClosed` is entered, connection stays in `MClosed` forever.
  * `streamsEventuallyCompleteOrGoAway` (`leads_to` with `fair_each`):
      - Under fairness, every opened stream eventually reaches `MSClosed`
        or cleanly terminates on `MGoAway` / `MClosed`.
  * `refines Http2Machine AbstractMultiplexedHttp` (with strictly decreasing
    `measure = h2-measure`):
      - Checked stuttering simulation proving preface, `CONTINUATION`,
        half-close, and `WINDOW_UPDATE` sub-steps refine
        `AbstractMultiplexedHttp` without infinite stuttering.

</details>

<details class="doc-synopsis"><summary>Synopsis (30 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsH2Phase">AbsH2Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH2Phase</strong></code></li><li><a class="syn-name" href="#t-AbsH2State">AbsH2State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH2State</strong></code></li><li><a class="syn-name" href="#t-AbsStreamPhase">AbsStreamPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsStreamPhase</strong></code></li><li><a class="syn-name" href="#t-FaultKind">FaultKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FaultKind</strong></code></li><li><a class="syn-name" href="#t-MPhase">MPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MPhase</strong></code></li><li><a class="syn-name" href="#t-MStreamState">MStreamState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MStreamState</strong></code></li><li><a class="syn-name" href="#t-ModelState">ModelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code></li><li><a class="syn-name" href="#t-OpenMode">OpenMode</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OpenMode</strong></code></li><li><a class="syn-name" href="#v-abs-close">abs-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li><li><a class="syn-name" href="#v-abs-complete-stream">abs-complete-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-complete-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li><li><a class="syn-name" href="#v-abs-goaway">abs-goaway</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li><li><a class="syn-name" href="#v-abs-goaway-abort-stream">abs-goaway-abort-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-goaway-abort-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li><li><a class="syn-name" href="#v-abs-h2-init">abs-h2-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-h2-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li><li><a class="syn-name" href="#v-abs-open-stream">abs-open-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-open-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li><li><a class="syn-name" href="#v-abs-reset-goaway">abs-reset-goaway</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-reset-goaway</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li><li><a class="syn-name" href="#v-measure">measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-model-init">model-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-mphase-eq">mphase-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mphase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ms-eq">ms-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ms-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-safety-ok">safety-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-close">step-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-continuation">step-continuation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-continuation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-fault">step-fault</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-FaultKind" title="net/http/v2/spec.FaultKind">FaultKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-open-stream">step-open-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-open-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-OpenMode" title="net/http/v2/spec.OpenMode">OpenMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-preface">step-preface</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-preface</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-recv-end-stream">step-recv-end-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-recv-end-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-rst-stream">step-rst-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-rst-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-send-response">step-send-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-send-response</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-window-update">step-window-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-window-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsH2Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH2Phase</strong></code><span class="doc-sig-links"><a href="#t-AbsH2Phase" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L589" title="View source at line 589">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-H2Active"><code><strong class="tok-constructor">H2Active</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2Phase" title="net/http/v2/spec.AbsH2Phase">AbsH2Phase</a></code></li><li id="k-H2GoAway"><code><strong class="tok-constructor">H2GoAway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2Phase" title="net/http/v2/spec.AbsH2Phase">AbsH2Phase</a></code></li><li id="k-H2Closed"><code><strong class="tok-constructor">H2Closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2Phase" title="net/http/v2/spec.AbsH2Phase">AbsH2Phase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsH2State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH2State</strong></code><span class="doc-sig-links"><a href="#t-AbsH2State" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L617" title="View source at line 617">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsH2State"><code><strong class="tok-constructor">AbsH2State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2Phase" title="net/http/v2/spec.AbsH2Phase">AbsH2Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsStreamPhase" title="net/http/v2/spec.AbsStreamPhase">AbsStreamPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsStreamPhase" title="net/http/v2/spec.AbsStreamPhase">AbsStreamPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-conn</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2Phase" title="net/http/v2/spec.AbsH2Phase">AbsH2Phase</a></code></li><li><code><span class="tok-variable">abs-s1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsStreamPhase" title="net/http/v2/spec.AbsStreamPhase">AbsStreamPhase</a></code></li><li><code><span class="tok-variable">abs-s2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsStreamPhase" title="net/http/v2/spec.AbsStreamPhase">AbsStreamPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsStreamPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsStreamPhase</strong></code><span class="doc-sig-links"><a href="#t-AbsStreamPhase" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L594" title="View source at line 594">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SIdle"><code><strong class="tok-constructor">SIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsStreamPhase" title="net/http/v2/spec.AbsStreamPhase">AbsStreamPhase</a></code></li><li id="k-SActive"><code><strong class="tok-constructor">SActive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsStreamPhase" title="net/http/v2/spec.AbsStreamPhase">AbsStreamPhase</a></code></li><li id="k-SDone"><code><strong class="tok-constructor">SDone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsStreamPhase" title="net/http/v2/spec.AbsStreamPhase">AbsStreamPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FaultKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FaultKind</strong></code><span class="doc-sig-links"><a href="#t-FaultKind" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ContInterleave"><code><strong class="tok-constructor">ContInterleave</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-FaultKind" title="net/http/v2/spec.FaultKind">FaultKind</a></code></li><li id="k-ClosedReopen"><code><strong class="tok-constructor">ClosedReopen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-FaultKind" title="net/http/v2/spec.FaultKind">FaultKind</a></code></li><li id="k-WindowOverflow"><code><strong class="tok-constructor">WindowOverflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-FaultKind" title="net/http/v2/spec.FaultKind">FaultKind</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MPhase</strong></code><span class="doc-sig-links"><a href="#t-MPhase" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MPreface"><code><strong class="tok-constructor">MPreface</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a></code></li><li id="k-MOpen"><code><strong class="tok-constructor">MOpen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a></code></li><li id="k-MGoAway"><code><strong class="tok-constructor">MGoAway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a></code></li><li id="k-MClosed"><code><strong class="tok-constructor">MClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MStreamState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MStreamState</strong></code><span class="doc-sig-links"><a href="#t-MStreamState" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MSIdle"><code><strong class="tok-constructor">MSIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a></code></li><li id="k-MSHeadersCont"><code><strong class="tok-constructor">MSHeadersCont</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a></code></li><li id="k-MSOpen"><code><strong class="tok-constructor">MSOpen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a></code></li><li id="k-MSHalfClosedRemote"><code><strong class="tok-constructor">MSHalfClosedRemote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a></code></li><li id="k-MSClosed"><code><strong class="tok-constructor">MSClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code><span class="doc-sig-links"><a href="#t-ModelState" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Concrete HTTP/2 multiplexed connection state tracked by M7 `Http2Machine`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ModelState"><code><strong class="tok-constructor">ModelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">conn-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a></code></li><li><code><span class="tok-variable">s1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a></code></li><li><code><span class="tok-variable">s2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a></code></li><li><code><span class="tok-variable">max-sid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">cont-lock</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">send-win</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">rst-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">goaway-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">closed-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">s1-closed-ever</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">s2-closed-ever</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">cont-interleaved</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">send-exceeded-win</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">closed-reopened</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OpenMode">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OpenMode</strong></code><span class="doc-sig-links"><a href="#t-OpenMode" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OpenDirect"><code><strong class="tok-constructor">OpenDirect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-OpenMode" title="net/http/v2/spec.OpenMode">OpenMode</a></code></li><li id="k-OpenWithCont"><code><strong class="tok-constructor">OpenWithCont</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-OpenMode" title="net/http/v2/spec.OpenMode">OpenMode</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-abs-close" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L668" title="View source at line 668">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-complete-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-complete-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-abs-complete-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L639" title="View source at line 639">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-goaway">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-abs-goaway" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L659" title="View source at line 659">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-goaway-abort-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-goaway-abort-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-abs-goaway-abort-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L665" title="View source at line 665">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-h2-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-h2-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-abs-h2-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L622" title="View source at line 622">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-open-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-open-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-abs-open-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L629" title="View source at line 629">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-reset-goaway">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-reset-goaway</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-abs-reset-goaway" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L649" title="View source at line 649">Source</a></span></div>
</article>

<article class="doc-entry" id="v-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-measure" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L721" title="View source at line 721">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure over preface, `CONTINUATION`,
half-close, and flow-control `WINDOW_UPDATE` refill sub-steps.

</div>
</article>

<article class="doc-entry" id="v-model-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-model-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L118" title="View source at line 118">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mphase-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mphase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MPhase" title="net/http/v2/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-mphase-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L83" title="View source at line 83">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ms-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ms-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-MStreamState" title="net/http/v2/spec.MStreamState">MStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ms-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L94" title="View source at line 94">Source</a></span></div>
</article>

<article class="doc-entry" id="v-safety-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-safety-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L573" title="View source at line 573">Source</a></span></div>
<div class="doc-body">

Combined M7 safety invariant verified across every reachable state.

</div>
</article>

<article class="doc-entry" id="v-step-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-close" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L505" title="View source at line 505">Source</a></span></div>
<div class="doc-body">

Clean connection close:
  * From `MGoAway`: closes connection and terminates any remaining open stream.
  * From `MOpen`: closes cleanly once no active streams remain.

</div>
</article>

<article class="doc-entry" id="v-step-continuation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-continuation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-continuation" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L219" title="View source at line 219">Source</a></span></div>
<div class="doc-body">

Receive matching `CONTINUATION(END_HEADERS)` for the locked stream,
releasing `cont-lock` and transitioning `MSHeadersCont -> MSOpen`.

</div>
</article>

<article class="doc-entry" id="v-step-fault">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-FaultKind" title="net/http/v2/spec.FaultKind">FaultKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-fault" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L419" title="View source at line 419">Source</a></span></div>
<div class="doc-body">

Protocol violation faults (`CONTINUATION` interleaving while `cont-lock /= 0`,
closed-stream reopen attempt, or `WINDOW_UPDATE` overflow) immediately
trigger `GOAWAY` without ever violating safety invariants.

</div>
</article>

<article class="doc-entry" id="v-step-open-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-open-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-OpenMode" title="net/http/v2/spec.OpenMode">OpenMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-open-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Open stream 1 (`sid = 0`) or stream 2 (`sid = 1`) monotonically when
`conn-phase == MOpen` and `cont-lock == 0`, either with `END_HEADERS`
(`OpenDirect`) or without `END_HEADERS` (`OpenWithCont`, acquiring lock).

</div>
</article>

<article class="doc-entry" id="v-step-preface">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-preface</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-preface" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

Client preface + initial SETTINGS exchange (`MPreface -> MOpen`).

</div>
</article>

<article class="doc-entry" id="v-step-recv-end-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-recv-end-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-recv-end-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Receive `DATA(END_STREAM)` on an `MSOpen` stream when `cont-lock == 0`,
transitioning `MSOpen -> MSHalfClosedRemote`.

</div>
</article>

<article class="doc-entry" id="v-step-rst-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-rst-stream</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-rst-stream" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Client `RST_STREAM` on an open stream with CVE-2023-44487 Rapid-Reset
defense: when `rst-count + 1 >= 2`, immediately emits `GOAWAY(ENHANCE_YOUR_CALM)`.

</div>
</article>

<article class="doc-entry" id="v-step-send-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-send-response</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-send-response" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

Transmit response `HEADERS + DATA(END_STREAM)` for stream `sid`,
strictly requiring `send-win > 0` and consuming 1 flow-control credit.

</div>
</article>

<article class="doc-entry" id="v-step-window-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-window-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-window-update" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L305" title="View source at line 305">Source</a></span></div>
<div class="doc-body">

Receive `WINDOW_UPDATE` replenishing `send-win` (`0 -> 1`) when a stream
is blocked waiting to transmit response `DATA`.

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-ModelState" title="net/http/v2/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v2/spec/#t-AbsH2State" title="net/http/v2/spec.AbsH2State">AbsH2State</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/net/http/v2/spec/source/#L697" title="View source at line 697">Source</a></span></div>
<div class="doc-body">

Abstraction projection mapping concrete HTTP/2 states onto `AbstractMultiplexedHttp`.

</div>
</article>
