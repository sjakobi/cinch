# net/http/v3/spec

Compile-time TLA+-style explicit-state model of RFC 9114 HTTP/3 critical unidirectional streams, `SETTINGS`-first control-stream discipline, QPACK zero-HOL invariant, critical-stream closure error handling, monotonic request-stream acceptance with `GOAWAY` drain, absorbing `H3Error`/`Closed` states, request completion liveness, and stuttering refinement onto `AbstractMultiplexedHttp` (`net/http/v3/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/v3/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/v3/spec/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/v3/spec">Search module</a><a href="/reference-sources/net/http/v3/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/nat](../../../data/nat.md), [data/option](../../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M9 (`Http3Machine`): compile-time TLA+-style explicit-state
model of RFC 9114 HTTP/3 critical unidirectional streams, `SETTINGS`-first
control-stream discipline, QPACK zero-HOL invariant, critical-stream closure
error handling, monotonic request-stream acceptance with `GOAWAY` drain,
absorbing `H3Error`/`Closed` states, request completion liveness, and
stuttering refinement onto `AbstractMultiplexedHttp` (`Net.Http.V3.Spec`).

Exhaustively verified at compile time (`max_states = 8192`, `capped: false`,
`0 violations` under `CINCH_MODEL_FAIL_ON_CAPPED=1`):
  * `h3SafetyInvariants` (`always`):
      - Single peer Control stream: `peer-ctrl-count <= 1`.
      - `SETTINGS` must be first frame on Control stream:
        `non-settings-ctrl-seen => ctrl-settings-seen`.
      - QPACK zero-HOL invariant: `max-table-cap == 0 => blocked-streams == 0`.
      - Critical-stream closure triggers error:
        `ctrl-stream-closed => (conn-phase == H3MError || conn-phase == H3MClosed)`.
      - Monotonic request-stream acceptance & no accept after `GOAWAY`:
        `max-req-sid <= 2`, `r1` idle or `max-req-sid >= 1`,
        `r2` idle or `max-req-sid >= 2`, and
        `not req-accepted-after-goaway`.
  * `errorAbsorbing`, `closedAbsorbing`, `terminalAbsorbing` (`stable`):
      - `H3MError` and `H3MClosed` are strictly absorbing.
  * `req1CompletesOrTerminates`, `req2CompletesOrTerminates` (`leads_to`):
      - Under fairness, every accepted request stream eventually completes
        its response or closes cleanly on `GOAWAY` / error.
  * `refines Http3Machine AbstractMultiplexedHttp` (with strictly decreasing
    `measure = h3-measure`):
      - Checked stuttering simulation proving Control-stream setup, `SETTINGS`,
        control frames, and request-FIN sub-steps refine `AbstractMultiplexedHttp`
        without infinite stuttering.

</details>

<details class="doc-synopsis"><summary>Synopsis (27 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsH3Phase">AbsH3Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH3Phase</strong></code></li><li><a class="syn-name" href="#t-AbsH3Req">AbsH3Req</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH3Req</strong></code></li><li><a class="syn-name" href="#t-AbsH3State">AbsH3State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH3State</strong></code></li><li><a class="syn-name" href="#t-FaultKind">FaultKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FaultKind</strong></code></li><li><a class="syn-name" href="#t-MPhase">MPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MPhase</strong></code></li><li><a class="syn-name" href="#t-ModelState">ModelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code></li><li><a class="syn-name" href="#t-ReqState">ReqState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReqState</strong></code></li><li><a class="syn-name" href="#v-abs-h3-complete-req">abs-h3-complete-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-h3-complete-req</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code></li><li><a class="syn-name" href="#v-abs-h3-goaway">abs-h3-goaway</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-h3-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code></li><li><a class="syn-name" href="#v-abs-h3-init">abs-h3-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-h3-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code></li><li><a class="syn-name" href="#v-abs-h3-open-req">abs-h3-open-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-h3-open-req</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code></li><li><a class="syn-name" href="#v-abs-h3-terminate">abs-h3-terminate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-h3-terminate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code></li><li><a class="syn-name" href="#v-measure">measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-model-init">model-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-mphase-eq">mphase-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mphase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-req-eq">req-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">req-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-safety-ok">safety-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-accept-req">step-accept-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-accept-req</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-close">step-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-ctrl-frame">step-ctrl-frame</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-ctrl-frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-fault">step-fault</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-FaultKind" title="net/http/v3/spec.FaultKind">FaultKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-goaway">step-goaway</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-open-ctrl">step-open-ctrl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-open-ctrl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-recv-req-fin">step-recv-req-fin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-recv-req-fin</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-recv-settings">step-recv-settings</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-recv-settings</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-send-response">step-send-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-send-response</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsH3Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH3Phase</strong></code><span class="doc-sig-links"><a href="#t-AbsH3Phase" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L511" title="View source at line 511">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-H3Active"><code><strong class="tok-constructor">H3Active</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Phase" title="net/http/v3/spec.AbsH3Phase">AbsH3Phase</a></code></li><li id="k-H3GoAway"><code><strong class="tok-constructor">H3GoAway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Phase" title="net/http/v3/spec.AbsH3Phase">AbsH3Phase</a></code></li><li id="k-H3Terminal"><code><strong class="tok-constructor">H3Terminal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Phase" title="net/http/v3/spec.AbsH3Phase">AbsH3Phase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsH3Req">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH3Req</strong></code><span class="doc-sig-links"><a href="#t-AbsH3Req" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L516" title="View source at line 516">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsRIdle"><code><strong class="tok-constructor">AbsRIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Req" title="net/http/v3/spec.AbsH3Req">AbsH3Req</a></code></li><li id="k-AbsRActive"><code><strong class="tok-constructor">AbsRActive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Req" title="net/http/v3/spec.AbsH3Req">AbsH3Req</a></code></li><li id="k-AbsRDone"><code><strong class="tok-constructor">AbsRDone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Req" title="net/http/v3/spec.AbsH3Req">AbsH3Req</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsH3State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsH3State</strong></code><span class="doc-sig-links"><a href="#t-AbsH3State" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L539" title="View source at line 539">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsH3State"><code><strong class="tok-constructor">AbsH3State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Phase" title="net/http/v3/spec.AbsH3Phase">AbsH3Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Req" title="net/http/v3/spec.AbsH3Req">AbsH3Req</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Req" title="net/http/v3/spec.AbsH3Req">AbsH3Req</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-conn</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Phase" title="net/http/v3/spec.AbsH3Phase">AbsH3Phase</a></code></li><li><code><span class="tok-variable">abs-r1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Req" title="net/http/v3/spec.AbsH3Req">AbsH3Req</a></code></li><li><code><span class="tok-variable">abs-r2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3Req" title="net/http/v3/spec.AbsH3Req">AbsH3Req</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FaultKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FaultKind</strong></code><span class="doc-sig-links"><a href="#t-FaultKind" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FaultDupCtrl"><code><strong class="tok-constructor">FaultDupCtrl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-FaultKind" title="net/http/v3/spec.FaultKind">FaultKind</a></code></li><li id="k-FaultMissingSettings"><code><strong class="tok-constructor">FaultMissingSettings</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-FaultKind" title="net/http/v3/spec.FaultKind">FaultKind</a></code></li><li id="k-FaultCloseCritical"><code><strong class="tok-constructor">FaultCloseCritical</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-FaultKind" title="net/http/v3/spec.FaultKind">FaultKind</a></code></li><li id="k-FaultUnexpectedFrame"><code><strong class="tok-constructor">FaultUnexpectedFrame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-FaultKind" title="net/http/v3/spec.FaultKind">FaultKind</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MPhase</strong></code><span class="doc-sig-links"><a href="#t-MPhase" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MInit"><code><strong class="tok-constructor">MInit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a></code></li><li id="k-MOpen"><code><strong class="tok-constructor">MOpen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a></code></li><li id="k-MGoAway"><code><strong class="tok-constructor">MGoAway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a></code></li><li id="k-MError"><code><strong class="tok-constructor">MError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a></code></li><li id="k-MClosed"><code><strong class="tok-constructor">MClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code><span class="doc-sig-links"><a href="#t-ModelState" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Concrete HTTP/3 connection state tracked by M9 `Http3Machine`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ModelState"><code><strong class="tok-constructor">ModelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">conn-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a></code></li><li><code><span class="tok-variable">r1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a></code></li><li><code><span class="tok-variable">r2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a></code></li><li><code><span class="tok-variable">peer-ctrl-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">ctrl-settings-seen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">non-settings-ctrl-seen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">ctrl-stream-closed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">max-table-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">blocked-streams</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">max-req-sid</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">goaway-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">req-accepted-after-goaway</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">error-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">closed-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ReqState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReqState</strong></code><span class="doc-sig-links"><a href="#t-ReqState" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-H3RIdle"><code><strong class="tok-constructor">H3RIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a></code></li><li id="k-H3RHeaders"><code><strong class="tok-constructor">H3RHeaders</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a></code></li><li id="k-H3RBodyDone"><code><strong class="tok-constructor">H3RBodyDone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a></code></li><li id="k-H3RDone"><code><strong class="tok-constructor">H3RDone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-h3-complete-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-h3-complete-req</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code><span class="doc-sig-links"><a href="#v-abs-h3-complete-req" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L561" title="View source at line 561">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-h3-goaway">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-h3-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code><span class="doc-sig-links"><a href="#v-abs-h3-goaway" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L571" title="View source at line 571">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-h3-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-h3-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code><span class="doc-sig-links"><a href="#v-abs-h3-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L544" title="View source at line 544">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-h3-open-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-h3-open-req</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code><span class="doc-sig-links"><a href="#v-abs-h3-open-req" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L551" title="View source at line 551">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-h3-terminate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-h3-terminate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code><span class="doc-sig-links"><a href="#v-abs-h3-terminate" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L577" title="View source at line 577">Source</a></span></div>
</article>

<article class="doc-entry" id="v-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-measure" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L618" title="View source at line 618">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure over Control-stream open,
`SETTINGS` receipt, non-SETTINGS control frame, and request-FIN sub-steps.

</div>
</article>

<article class="doc-entry" id="v-model-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-model-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L117" title="View source at line 117">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mphase-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mphase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-MPhase" title="net/http/v3/spec.MPhase">MPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-mphase-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L80" title="View source at line 80">Source</a></span></div>
</article>

<article class="doc-entry" id="v-req-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">req-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ReqState" title="net/http/v3/spec.ReqState">ReqState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-req-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L90" title="View source at line 90">Source</a></span></div>
</article>

<article class="doc-entry" id="v-safety-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-safety-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L493" title="View source at line 493">Source</a></span></div>
<div class="doc-body">

Combined M9 RFC 9114 safety invariant verified across every reachable state.

</div>
</article>

<article class="doc-entry" id="v-step-accept-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-accept-req</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-accept-req" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

Accept a client-initiated bidirectional request stream (`0` or `4`)
monotonically while `H3MOpen` (never after `GOAWAY`).

</div>
</article>

<article class="doc-entry" id="v-step-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-close" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

Clean connection close (`H3MGoAway -> H3MClosed`, or `H3MOpen -> H3MClosed` when idle).

</div>
</article>

<article class="doc-entry" id="v-step-ctrl-frame">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-ctrl-frame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-ctrl-frame" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Peer sends a valid non-SETTINGS control frame (e.g. `PRIORITY_UPDATE` or GREASE)
strictly AFTER `SETTINGS` has been received.

</div>
</article>

<article class="doc-entry" id="v-step-fault">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-FaultKind" title="net/http/v3/spec.FaultKind">FaultKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-fault" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L360" title="View source at line 360">Source</a></span></div>
<div class="doc-body">

RFC 9114 protocol fault transitions:
  * `H3FaultDupCtrl` -> `H3_STREAM_CREATION_ERROR` (without increasing `peer-ctrl-count > 1`)
  * `H3FaultMissingSettings` -> `H3_MISSING_SETTINGS`
  * `H3FaultCloseCritical` -> `H3_CLOSED_CRITICAL_STREAM`
  * `H3FaultUnexpectedFrame` -> `H3_FRAME_UNEXPECTED`
Every fault transitions directly to absorbing `H3MError` and aborts active requests.

</div>
</article>

<article class="doc-entry" id="v-step-goaway">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-goaway</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-goaway" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L333" title="View source at line 333">Source</a></span></div>
<div class="doc-body">

Initiate graceful `GOAWAY` drain (`H3MOpen -> H3MGoAway`).
In-flight requests may still finish responses; no new requests are accepted.

</div>
</article>

<article class="doc-entry" id="v-step-open-ctrl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-open-ctrl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-open-ctrl" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Peer opens its single Control unidirectional stream (`0x00`).

</div>
</article>

<article class="doc-entry" id="v-step-recv-req-fin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-recv-req-fin</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-recv-req-fin" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Receive request body `DATA` + QUIC `FIN` (`H3RHeaders -> H3RBodyDone`).

</div>
</article>

<article class="doc-entry" id="v-step-recv-settings">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-recv-settings</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-recv-settings" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Peer sends `SETTINGS` as the first frame on its Control stream (`H3MInit -> H3MOpen`).

</div>
</article>

<article class="doc-entry" id="v-step-send-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-send-response</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-send-response" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L291" title="View source at line 291">Source</a></span></div>
<div class="doc-body">

Send HTTP/3 response (`HEADERS` + `DATA` + FIN) completing an accepted
request stream (allowed in both `H3MOpen` and `H3MGoAway` graceful drain).

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-ModelState" title="net/http/v3/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v3/spec/#t-AbsH3State" title="net/http/v3/spec.AbsH3State">AbsH3State</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/net/http/v3/spec/source/#L601" title="View source at line 601">Source</a></span></div>
<div class="doc-body">

Abstraction projection mapping concrete HTTP/3 states onto `AbstractMultiplexedHttp`.

</div>
</article>
