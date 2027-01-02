# net/quic/spec

Compile-time TLA+-style explicit-state model of the RFC 9000 / RFC 9001 / RFC 9002 QUIC connection state machine, strict 3x anti-amplification enforcement, NAT connection migration (`PATH_CHALLENGE` / `PATH_RESPONSE`), out-of-order stream reassembly with packet loss & retransmission, draining/closed absorption, and abstract ordered byte-stream refinement (`net/quic/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/quic/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/quic/spec/source/">View source</a><a href="/packages/search/?q=%2Bnet/quic/spec">Search module</a><a href="/reference-sources/net/quic/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/bool](../../data/bool.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M8 (`QuicMachine`): compile-time TLA+-style explicit-state
model of the RFC 9000 / RFC 9001 / RFC 9002 QUIC connection state machine,
strict 3x anti-amplification enforcement, NAT connection migration
(`PATH_CHALLENGE` / `PATH_RESPONSE`), out-of-order stream reassembly with
packet loss & retransmission, draining/closed absorption, and abstract
ordered byte-stream refinement (`Net.Quic.Spec`).

Exhaustively verified at compile time (`max_states = 65536`, `capped: false`,
`0 violations` under `CINCH_MODEL_FAIL_ON_CAPPED=1`):
  * `quicSafetyAll` (`always`):
      - 3x anti-amplification never violated before address validation
        (`s.validated || s.sent-units <= s.recv-units * 3`).
      - Migrated path never switches without valid `PATH_RESPONSE`
        (`s.active-path == 0 || mig-phase-eq s.mig-phase MigValidated`).
      - Stream delivered prefix is monotonic & never skips gaps
        (`s.prev-delivered <= s.delivered`,
         `s.delivered <= contiguous-prefix s.recv-mask`,
         `contiguous-prefix s.recv-mask <= s.stream-sent`).
      - No 1-RTT application data accepted before handshake keys ready
        (`not s.app-data-before-hs`).
  * `drainingAndClosedAbsorbing` & `closedAbsorbing` (`stable`):
      - Once `QDraining` or `QClosed` is entered, the connection never
        returns to active phases; once `QClosed` is entered, it stays
        `QClosed` forever.
  * `unvalidatedPeerResolves` (`leads_to`):
      - Under fairness, every unvalidated peer eventually validates its
        address or closes.
  * `sentStreamDeliversReliably` (`leads_to`):
      - Under fairness, every sent stream chunk eventually delivers in exact
        order despite packet loss & out-of-order arrival (unless closed).
  * `refines QuicMachine AbstractOrderedByteStream` (with strictly decreasing
    `measure = quic-measure`):
      - Checked stuttering simulation proving anti-amplification, handshake
        sub-steps, connection migration challenges, out-of-order reassembly,
        and packet loss/retransmission refine a pure ordered byte stream
        without infinite silent stuttering.

</details>

<details class="doc-synopsis"><summary>Synopsis (32 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsStreamPhase">AbsStreamPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsStreamPhase</strong></code></li><li><a class="syn-name" href="#t-AbsStreamState">AbsStreamState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsStreamState</strong></code></li><li><a class="syn-name" href="#t-MigPhase">MigPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MigPhase</strong></code></li><li><a class="syn-name" href="#t-ModelState">ModelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code></li><li><a class="syn-name" href="#t-Phase">Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phase</strong></code></li><li><a class="syn-name" href="#v-abs-stream-close">abs-stream-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-stream-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li><li><a class="syn-name" href="#v-abs-stream-deliver">abs-stream-deliver</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-stream-deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li><li><a class="syn-name" href="#v-abs-stream-drain">abs-stream-drain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-stream-drain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li><li><a class="syn-name" href="#v-abs-stream-init">abs-stream-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-stream-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li><li><a class="syn-name" href="#v-abs-stream-open">abs-stream-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-stream-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li><li><a class="syn-name" href="#v-abs-stream-send">abs-stream-send</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-stream-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li><li><a class="syn-name" href="#v-contiguous-prefix">contiguous-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">contiguous-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-measure">measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mig-phase-eq">mig-phase-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mig-phase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-model-init">model-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-phase-eq">phase-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-safety-ok">safety-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-app-deliver">step-app-deliver</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-app-deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-close">step-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-complete-handshake">step-complete-handshake</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-complete-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-drain">step-drain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-drain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-early-app-fault">step-early-app-fault</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-early-app-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-mig-challenge">step-mig-challenge</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-mig-challenge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-mig-response">step-mig-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-mig-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-recv-initial">step-recv-initial</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-recv-initial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-retransmit">step-retransmit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-retransmit</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-send-unvalidated">step-send-unvalidated</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-send-unvalidated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-stream-send">step-stream-send</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-stream-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-validate-and-handshake">step-validate-and-handshake</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-validate-and-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-wire-deliver">step-wire-deliver</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-wire-deliver</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-wire-loss">step-wire-loss</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-wire-loss</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsStreamPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsStreamPhase</strong></code><span class="doc-sig-links"><a href="#t-AbsStreamPhase" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L590" title="View source at line 590">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Connecting"><code><strong class="tok-constructor">Connecting</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamPhase" title="net/quic/spec.AbsStreamPhase">AbsStreamPhase</a></code></li><li id="k-Open"><code><strong class="tok-constructor">Open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamPhase" title="net/quic/spec.AbsStreamPhase">AbsStreamPhase</a></code></li><li id="k-Closing"><code><strong class="tok-constructor">Closing</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamPhase" title="net/quic/spec.AbsStreamPhase">AbsStreamPhase</a></code></li><li id="k-Closed"><code><strong class="tok-constructor">Closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamPhase" title="net/quic/spec.AbsStreamPhase">AbsStreamPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsStreamState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsStreamState</strong></code><span class="doc-sig-links"><a href="#t-AbsStreamState" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L596" title="View source at line 596">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsStreamState"><code><strong class="tok-constructor">AbsStreamState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamPhase" title="net/quic/spec.AbsStreamPhase">AbsStreamPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamPhase" title="net/quic/spec.AbsStreamPhase">AbsStreamPhase</a></code></li><li><code><span class="tok-variable">abs-sent</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">abs-delivered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MigPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MigPhase</strong></code><span class="doc-sig-links"><a href="#t-MigPhase" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MigNone"><code><strong class="tok-constructor">MigNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a></code></li><li id="k-MigChallenged"><code><strong class="tok-constructor">MigChallenged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a></code></li><li id="k-MigValidated"><code><strong class="tok-constructor">MigValidated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code><span class="doc-sig-links"><a href="#t-ModelState" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Concrete QUIC connection state tracked by M8 `QuicMachine`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ModelState"><code><strong class="tok-constructor">ModelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a></code></li><li><code><span class="tok-variable">validated</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">recv-units</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">sent-units</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">mig-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a></code></li><li><code><span class="tok-variable">active-path</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">stream-sent</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">in-flight-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">recv-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">delivered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">prev-delivered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">losses-left</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">app-data-before-hs</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">draining-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">closed-entered</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phase</strong></code><span class="doc-sig-links"><a href="#t-Phase" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-QInitial"><code><strong class="tok-constructor">QInitial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a></code></li><li id="k-QHandshake"><code><strong class="tok-constructor">QHandshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a></code></li><li id="k-QEstablished"><code><strong class="tok-constructor">QEstablished</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a></code></li><li id="k-QDraining"><code><strong class="tok-constructor">QDraining</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a></code></li><li id="k-QClosed"><code><strong class="tok-constructor">QClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-stream-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-stream-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code><span class="doc-sig-links"><a href="#v-abs-stream-close" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L640" title="View source at line 640">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-stream-deliver">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-stream-deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code><span class="doc-sig-links"><a href="#v-abs-stream-deliver" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L622" title="View source at line 622">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-stream-drain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-stream-drain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code><span class="doc-sig-links"><a href="#v-abs-stream-drain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L630" title="View source at line 630">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-stream-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-stream-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code><span class="doc-sig-links"><a href="#v-abs-stream-init" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L601" title="View source at line 601">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-stream-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-stream-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code><span class="doc-sig-links"><a href="#v-abs-stream-open" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L608" title="View source at line 608">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-stream-send">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-stream-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code><span class="doc-sig-links"><a href="#v-abs-stream-send" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L614" title="View source at line 614">Source</a></span></div>
</article>

<article class="doc-entry" id="v-contiguous-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">contiguous-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-contiguous-prefix" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Contiguous received prefix length over chunks `{0, 1}`:
  mask = 0 (none) -> 0
  mask = 1 ({0})  -> 1
  mask = 2 ({1})  -> 0  (gap at chunk 0: MUST NOT deliver chunk 1!)
  mask = 3 ({0,1})-> 2

</div>
</article>

<article class="doc-entry" id="v-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-measure" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L672" title="View source at line 672">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure proving no infinite silent loops
during anti-amplification, handshake, migration, loss, or retransmission.

</div>
</article>

<article class="doc-entry" id="v-mig-phase-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mig-phase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-MigPhase" title="net/quic/spec.MigPhase">MigPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-mig-phase-eq" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L92" title="View source at line 92">Source</a></span></div>
</article>

<article class="doc-entry" id="v-model-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-model-init" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L150" title="View source at line 150">Source</a></span></div>
</article>

<article class="doc-entry" id="v-phase-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phase-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-Phase" title="net/quic/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-phase-eq" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L83" title="View source at line 83">Source</a></span></div>
</article>

<article class="doc-entry" id="v-safety-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-safety-ok" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L579" title="View source at line 579">Source</a></span></div>
</article>

<article class="doc-entry" id="v-step-app-deliver">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-app-deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-app-deliver" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

Deliver the next contiguous in-order reassembled chunk to the application.
NEVER skips a gap (guarded by `s.delivered < contiguous-prefix s.recv-mask`).

</div>
</article>

<article class="doc-entry" id="v-step-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-close" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L527" title="View source at line 527">Source</a></span></div>
<div class="doc-body">

Transition from `QDraining` to absorbing `QClosed` after 3*PTO drain timer.

</div>
</article>

<article class="doc-entry" id="v-step-complete-handshake">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-complete-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-complete-handshake" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Complete TLS 1.3 Finished exchange, install 1-RTT AppData keys, and emit HANDSHAKE_DONE.

</div>
</article>

<article class="doc-entry" id="v-step-drain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-drain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-drain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L502" title="View source at line 502">Source</a></span></div>
<div class="doc-body">

Graceful CONNECTION_CLOSE transition into Draining once established stream
work is complete (or during idle timeout).

</div>
</article>

<article class="doc-entry" id="v-step-early-app-fault">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-early-app-fault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-early-app-fault" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L274" title="View source at line 274">Source</a></span></div>
<div class="doc-body">

Premature 1-RTT AppData before handshake completion is ALWAYS rejected -> QDraining.

</div>
</article>

<article class="doc-entry" id="v-step-mig-challenge">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-mig-challenge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-mig-challenge" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L450" title="View source at line 450">Source</a></span></div>
<div class="doc-body">

RFC 9000 §9 Connection Migration step 1: peer packet arrives from new
NAT address; emit `PATH_CHALLENGE` WITHOUT switching `active-path` yet!

</div>
</article>

<article class="doc-entry" id="v-step-mig-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-mig-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-mig-response" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

RFC 9000 §9 Connection Migration step 2: valid matching `PATH_RESPONSE`
received from candidate path -> validate and switch `active-path = 1`.

</div>
</article>

<article class="doc-entry" id="v-step-recv-initial">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-recv-initial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-recv-initial" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Receive an Initial datagram from an unvalidated peer (`recv-units: 0 -> 1 -> 2`).

</div>
</article>

<article class="doc-entry" id="v-step-retransmit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-retransmit</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-retransmit" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L396" title="View source at line 396">Source</a></span></div>
<div class="doc-body">

RFC 9002 loss detection / PTO retransmits a lost unreceived chunk `cid`.

</div>
</article>

<article class="doc-entry" id="v-step-send-unvalidated">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-send-unvalidated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-send-unvalidated" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L200" title="View source at line 200">Source</a></span></div>
<div class="doc-body">

Send a server Initial/Retry response unit while unvalidated, strictly
enforcing RFC 9000 §8.1 3x anti-amplification (`sent-units + 1 <= 3 * recv-units`).

</div>
</article>

<article class="doc-entry" id="v-step-stream-send">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-stream-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-stream-send" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Queue & transmit the next ordered stream chunk (`0` then `1`) in 1-RTT.

</div>
</article>

<article class="doc-entry" id="v-step-validate-and-handshake">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-validate-and-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-validate-and-handshake" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L226" title="View source at line 226">Source</a></span></div>
<div class="doc-body">

Validate peer address (via Stateless Retry token or authenticated Handshake
packet once at least 1 Initial was received) and install Handshake keys.

</div>
</article>

<article class="doc-entry" id="v-step-wire-deliver">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-wire-deliver</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-wire-deliver" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L342" title="View source at line 342">Source</a></span></div>
<div class="doc-body">

Network delivers in-flight stream chunk `cid` (possibly OUT OF ORDER:
chunk `1` may arrive before chunk `0`!).

</div>
</article>

<article class="doc-entry" id="v-step-wire-loss">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-wire-loss</strong>: <span class="tok-constructor">Fin</span> 2 <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-wire-loss" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L369" title="View source at line 369">Source</a></span></div>
<div class="doc-body">

Network drops in-flight stream chunk `cid` (bounded by `losses-left`).

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-ModelState" title="net/quic/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/spec/#t-AbsStreamState" title="net/quic/spec.AbsStreamState">AbsStreamState</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/net/quic/spec/source/#L655" title="View source at line 655">Source</a></span></div>
<div class="doc-body">

Abstraction map projecting `QuicModelState` onto `AbstractOrderedByteStream`.

</div>
</article>
