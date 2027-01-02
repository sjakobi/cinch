# net/http/v1/spec

Compile-time TLA+-style explicit-state model of the RFC 9112 HTTP/1.1 connection state machine, request-smuggling impossibility, FIFO pipelining, body framing consistency, absorbing error / closed states, response liveness, and abstract request-response pipe stuttering refinement (`net/http/v1/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/v1/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/v1/spec/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/v1/spec">Search module</a><a href="/reference-sources/net/http/v1/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/nat](../../../data/nat.md), [data/option](../../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M5 (`Http1Machine`): compile-time TLA+-style explicit-state
model of the RFC 9112 HTTP/1.1 connection state machine, request-smuggling
impossibility, FIFO pipelining, body framing consistency, absorbing error /
closed states, response liveness, and abstract request-response pipe
stuttering refinement (`Net.Http.V1.Spec`).

Exhaustively verified at compile time (`max_states = 4096`, `capped: false`,
`0 violations` under `CINCH_MODEL_FAIL_ON_CAPPED=1`):
  * `noSmugglingAndFifoFraming` (`always`):
      - Smuggling impossibility: `not (s.has-cl && s.has-te)` and
        `not s.smuggle-accepted` across every reachable state.
      - FIFO pipelining: `s.responses-sent <= s.requests-parsed`,
        `s.in-flight == s.requests-parsed - s.responses-sent`, and
        `s.in-flight <= 2`.
      - Exact body framing coherence across `MReadingHead`, `MReadingFixedBody`,
        `MReadingChunkSize`, `MReadingChunkData`, `MReadingChunkCrlf`,
        `MReadingTrailers`, `MClosing`, `MClosed`, and `MProtocolError`.
      - No request is ever accepted in `MProtocolError` or `MClosed`.
  * `protocolErrorAbsorbing`, `closedAbsorbing`, & `eventuallyTerminates` (`stable`):
      - Once `MProtocolError` is entered, it stays in `MProtocolError` forever.
      - Once `MClosed` is entered, it stays in `MClosed` forever.
      - Every fair execution stabilizes in `MClosed` or `MProtocolError`.
  * `requestsYieldResponseOrClose` & `honestRequestsDrain` (`leads_to`):
      - Under fairness, every parsed valid request eventually yields a
        response or clean close (and every non-error connection drains all
        in-flight responses back to `0`).
  * `refines Http1Machine AbstractReqResPipe` (with strictly decreasing
    `measure = h1-framing-measure`):
      - Checked stuttering simulation proving all fixed-body and chunked
        framing sub-steps refine a pure abstract FIFO request-response pipe
        without infinite silent stuttering.

</details>

<details class="doc-synopsis"><summary>Synopsis (20 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsPipePhase">AbsPipePhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsPipePhase</strong></code></li><li><a class="syn-name" href="#t-AbsPipeState">AbsPipeState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsPipeState</strong></code></li><li><a class="syn-name" href="#t-H1Phase">H1Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">H1Phase</strong></code></li><li><a class="syn-name" href="#t-ModelState">ModelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code></li><li><a class="syn-name" href="#t-ReqInput">ReqInput</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReqInput</strong></code></li><li><a class="syn-name" href="#v-abs-accept-req">abs-accept-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-accept-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code></li><li><a class="syn-name" href="#v-abs-close">abs-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code></li><li><a class="syn-name" href="#v-abs-error">abs-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code></li><li><a class="syn-name" href="#v-abs-pipe-init">abs-pipe-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-pipe-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code></li><li><a class="syn-name" href="#v-abs-send-resp">abs-send-resp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-send-resp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code></li><li><a class="syn-name" href="#v-framing-measure">framing-measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">framing-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-model-init">model-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-phase-eq">phase-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-safety-ok">safety-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-body">step-body</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-body-fault">step-body-fault</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-body-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-close">step-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-recv-head">step-recv-head</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-recv-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-send-response">step-send-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-send-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsPipePhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsPipePhase</strong></code><span class="doc-sig-links"><a href="#t-AbsPipePhase" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L528" title="View source at line 528">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Open"><code><strong class="tok-constructor">Open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipePhase" title="net/http/v1/spec.AbsPipePhase">AbsPipePhase</a></code></li><li id="k-Closed"><code><strong class="tok-constructor">Closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipePhase" title="net/http/v1/spec.AbsPipePhase">AbsPipePhase</a></code></li><li id="k-Error"><code><strong class="tok-constructor">Error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipePhase" title="net/http/v1/spec.AbsPipePhase">AbsPipePhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsPipeState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsPipeState</strong></code><span class="doc-sig-links"><a href="#t-AbsPipeState" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L533" title="View source at line 533">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsPipeState"><code><strong class="tok-constructor">AbsPipeState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipePhase" title="net/http/v1/spec.AbsPipePhase">AbsPipePhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipePhase" title="net/http/v1/spec.AbsPipePhase">AbsPipePhase</a></code></li><li><code><span class="tok-variable">abs-reqs</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">abs-resps</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-H1Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">H1Phase</strong></code><span class="doc-sig-links"><a href="#t-H1Phase" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MReadingHead"><code><strong class="tok-constructor">MReadingHead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MReadingFixedBody"><code><strong class="tok-constructor">MReadingFixedBody</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MReadingChunkSize"><code><strong class="tok-constructor">MReadingChunkSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MReadingChunkData"><code><strong class="tok-constructor">MReadingChunkData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MReadingChunkCrlf"><code><strong class="tok-constructor">MReadingChunkCrlf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MReadingTrailers"><code><strong class="tok-constructor">MReadingTrailers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MClosing"><code><strong class="tok-constructor">MClosing</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MClosed"><code><strong class="tok-constructor">MClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li id="k-MProtocolError"><code><strong class="tok-constructor">MProtocolError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code><span class="doc-sig-links"><a href="#t-ModelState" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Concrete HTTP/1.1 connection state tracked by M5 `Http1Machine`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ModelState"><code><strong class="tok-constructor">ModelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a></code></li><li><code><span class="tok-variable">has-cl</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">has-te</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">keep-alive</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">body-rem</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">requests-parsed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">responses-sent</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">in-flight</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">err-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">closed-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">smuggle-accepted</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">req-in-terminal</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ReqInput">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReqInput</strong></code><span class="doc-sig-links"><a href="#t-ReqInput" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GetKa"><code><strong class="tok-constructor">GetKa</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a></code></li><li id="k-GetClose"><code><strong class="tok-constructor">GetClose</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a></code></li><li id="k-FixedBody"><code><strong class="tok-constructor">FixedBody</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a></code></li><li id="k-ChunkedBody"><code><strong class="tok-constructor">ChunkedBody</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a></code></li><li id="k-SmuggleTeCl"><code><strong class="tok-constructor">SmuggleTeCl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a></code></li><li id="k-Malformed"><code><strong class="tok-constructor">Malformed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-accept-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-accept-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code><span class="doc-sig-links"><a href="#v-abs-accept-req" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L545" title="View source at line 545">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code><span class="doc-sig-links"><a href="#v-abs-close" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L561" title="View source at line 561">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code><span class="doc-sig-links"><a href="#v-abs-error" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L569" title="View source at line 569">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-pipe-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-pipe-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code><span class="doc-sig-links"><a href="#v-abs-pipe-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L538" title="View source at line 538">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-send-resp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-send-resp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code><span class="doc-sig-links"><a href="#v-abs-send-resp" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L553" title="View source at line 553">Source</a></span></div>
</article>

<article class="doc-entry" id="v-framing-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">framing-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-framing-measure" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L595" title="View source at line 595">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure over unread body-framing work:
  * Fixed body: `2 -> 1 -> 0`
  * Chunked body: `ChunkSize(1)=5 -> ChunkData(1)=4 -> ChunkCrlf(0)=3
                   -> ChunkSize(0)=2 -> Trailers=1 -> ReadingHead=0`

</div>
</article>

<article class="doc-entry" id="v-model-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-model-init" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L103" title="View source at line 103">Source</a></span></div>
</article>

<article class="doc-entry" id="v-phase-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-H1Phase" title="net/http/v1/spec.H1Phase">H1Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-phase-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L85" title="View source at line 85">Source</a></span></div>
</article>

<article class="doc-entry" id="v-safety-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-safety-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L511" title="View source at line 511">Source</a></span></div>
<div class="doc-body">

Combined M5 safety invariant:
  1. Smuggling impossibility (`not (has-cl && has-te)` & `not smuggle-accepted`)
  2. Exact FIFO pipelining (`responses-sent <= requests-parsed`, exact `in-flight <= 2`)
  3. Framing-mode coherence per connection phase
  4. No request accepted in `MProtocolError` or `MClosed`

</div>
</article>

<article class="doc-entry" id="v-step-body">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-body" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L228" title="View source at line 228">Source</a></span></div>
<div class="doc-body">

Incremental body framing progress step (fixed-length or chunked).
Strictly decreases `h1-framing-measure` on every stuttering transition.

</div>
</article>

<article class="doc-entry" id="v-step-body-fault">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-body-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-body-fault" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L346" title="View source at line 346">Source</a></span></div>
<div class="doc-body">

Malformed chunk size, missing chunk CRLF, or illegal trailer header
immediately transitions the connection into the absorbing `MProtocolError`.

</div>
</article>

<article class="doc-entry" id="v-step-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-close" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L454" title="View source at line 454">Source</a></span></div>
<div class="doc-body">

Clean connection close once all in-flight responses have been flushed.

</div>
</article>

<article class="doc-entry" id="v-step-recv-head">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-recv-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ReqInput" title="net/http/v1/spec.ReqInput">ReqInput</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-recv-head" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Parse one incoming HTTP/1.1 request head in `MReadingHead`.
  * Valid requests increment `requests-parsed` and `in-flight` and install
    mutually exclusive body framing (`has-cl` XOR `has-te`, or neither).
  * `ReqSmuggleTeCl` (both CL and TE) and `ReqMalformed` are ALWAYS rejected
    without accepting a request and enter the absorbing `MProtocolError` state.
  * Disabled in `MProtocolError`, `MClosed`, `MClosing`, and mid-body phases.

</div>
</article>

<article class="doc-entry" id="v-step-send-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-send-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-send-response" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L398" title="View source at line 398">Source</a></span></div>
<div class="doc-body">

Send the next FIFO response for a completed in-flight request.
Enabled when either a previous pipelined request is ready (`in-flight > 1`)
or the single in-flight request's body has finished (`MReadingHead`/`MClosing`).

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-ModelState" title="net/http/v1/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/v1/spec/#t-AbsPipeState" title="net/http/v1/spec.AbsPipeState">AbsPipeState</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/net/http/v1/spec/source/#L585" title="View source at line 585">Source</a></span></div>
<div class="doc-body">

Abstraction projection mapping concrete HTTP/1.1 framing states onto
the pure FIFO request-response pipe `AbstractReqResPipe`.

</div>
</article>
