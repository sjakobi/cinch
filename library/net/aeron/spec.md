# net/aeron/spec

Compile-time TLA+-style explicit-state model of Aeron's 3-partition rotating term buffer, Status-Message receiver flow control, NAK gap retransmission, and abstract reliable-log refinement (`net/aeron/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/aeron/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/aeron/spec/source/">View source</a><a href="/packages/search/?q=%2Bnet/aeron/spec">Search module</a><a href="/reference-sources/net/aeron/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M13 (`AeronTransportMachine`): compile-time TLA+-style
explicit-state model of Aeron's 3-partition rotating term buffer,
Status-Message receiver flow control, NAK gap retransmission, and
abstract reliable-log refinement (`Net.Aeron.Spec`).

Exhaustively verified at compile time (`max_states = 4096`, `capped: false`,
`0 violations` under `CINCH_MODEL_FAIL_ON_CAPPED=1`):
  * `aeronFlowAndPartitionSafety` (`always`):
      - `sub-pos <= pub-pos && pub-pos <= sender-limit` (zero receiver overrun).
      - `active-part < 3` and `active-part == nat-rem active-term 3` (3-partition coherence).
      - Zero dirty-partition overwrite (`not dirty-overwrite`).
  * `aeronClosedAbsorbing` (`stable`): once closed, remains closed forever.
  * `aeronDeadlockFree` (`deadlock_free`): every reachable state has an enabled step.
  * `aeronDeliveryLiveness` (`leads_to` under weak fairness): every published frame
    is eventually delivered to the subscriber even after packet loss + NAK retransmission.
  * `refines AeronTransportMachine AbstractReliableLog` (with `measure = aeron-measure`):
      - Checked stuttering simulation with strictly decreasing measure.

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsLogPhase">AbsLogPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLogPhase</strong></code></li><li><a class="syn-name" href="#t-AbsLogState">AbsLogState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLogState</strong></code></li><li><a class="syn-name" href="#t-Phase">Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phase</strong></code></li><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#v-abs-log-append">abs-log-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-log-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code></li><li><a class="syn-name" href="#v-abs-log-close">abs-log-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-log-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code></li><li><a class="syn-name" href="#v-abs-log-consume">abs-log-consume</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-log-consume</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code></li><li><a class="syn-name" href="#v-abs-log-terminal">abs-log-terminal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-log-terminal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code></li><li><a class="syn-name" href="#v-close">close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-deliver">deliver</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-drop-and-nak">drop-and-nak</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">drop-and-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-init">init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-measure">measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-publish">publish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-retransmit-nak">retransmit-nak</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">retransmit-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-safety-ok">safety-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-status-msg">status-msg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-terminal">terminal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">terminal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsLogPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLogPhase</strong></code><span class="doc-sig-links"><a href="#t-AbsLogPhase" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LogOpen"><code><strong class="tok-constructor">LogOpen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogPhase" title="net/aeron/spec.AbsLogPhase">AbsLogPhase</a></code></li><li id="k-LogClosed"><code><strong class="tok-constructor">LogClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogPhase" title="net/aeron/spec.AbsLogPhase">AbsLogPhase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsLogState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLogState</strong></code><span class="doc-sig-links"><a href="#t-AbsLogState" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsLogState"><code><strong class="tok-constructor">AbsLogState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogPhase" title="net/aeron/spec.AbsLogPhase">AbsLogPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">log-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogPhase" title="net/aeron/spec.AbsLogPhase">AbsLogPhase</a></code></li><li><code><span class="tok-variable">log-pub</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">log-sub</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phase</strong></code><span class="doc-sig-links"><a href="#t-Phase" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Active"><code><strong class="tok-constructor">Active</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-Phase" title="net/aeron/spec.Phase">Phase</a></code></li><li id="k-Closed"><code><strong class="tok-constructor">Closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-Phase" title="net/aeron/spec.Phase">Phase</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-State"><code><strong class="tok-constructor">State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-Phase" title="net/aeron/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-Phase" title="net/aeron/spec.Phase">Phase</a></code></li><li><code><span class="tok-variable">pub-pos</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">sub-pos</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">sender-limit</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">active-term</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">active-part</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">nak-pending</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">dirty-overwrite</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-log-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-log-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-abs-log-append" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L220" title="View source at line 220">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-log-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-log-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-abs-log-close" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L236" title="View source at line 236">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-log-consume">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-log-consume</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-abs-log-consume" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L228" title="View source at line 228">Source</a></span></div>
</article>

<article class="doc-entry" id="v-abs-log-terminal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-log-terminal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-abs-log-terminal" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L244" title="View source at line 244">Source</a></span></div>
</article>

<article class="doc-entry" id="v-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-close" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Graceful session close once all published frames have been delivered.

</div>
</article>

<article class="doc-entry" id="v-deliver">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-deliver" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

In-order subscriber delivery of the next frame (when no NAK gap is outstanding).

</div>
</article>

<article class="doc-entry" id="v-drop-and-nak">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">drop-and-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-drop-and-nak" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

UDP loss detected by subscriber gap detector -> emits Aeron NAK frame.

</div>
</article>

<article class="doc-entry" id="v-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-init" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L55" title="View source at line 55">Source</a></span></div>
</article>

<article class="doc-entry" id="v-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-measure" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

Strictly decreases on every concrete-only stuttering step (`aeron-drop-and-nak`
sets `nak-pending = True`, `aeron-status-msg` increases `sender-limit` toward 6).

</div>
</article>

<article class="doc-entry" id="v-publish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">publish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-publish" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Publisher writes next 32B-aligned frame within receiver flow-control limit.
Rotates into the next 3-partition term every 2 frames; refuses if `pub-pos >= sender-limit`.

</div>
</article>

<article class="doc-entry" id="v-retransmit-nak">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">retransmit-nak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-retransmit-nak" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Publisher services NAK from its retained 3-partition term buffer and delivers frame.

</div>
</article>

<article class="doc-entry" id="v-safety-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">safety-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-safety-ok" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L196" title="View source at line 196">Source</a></span></div>
</article>

<article class="doc-entry" id="v-status-msg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-msg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-status-msg" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Subscriber emits Status Message (SM) advancing `sender-limit` up to `min(sub-pos + 2, 6)`.

</div>
</article>

<article class="doc-entry" id="v-terminal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">terminal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-terminal" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Absorbing terminal self-loop for `AeronClosed`.

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-State" title="net/aeron/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/aeron/spec/#t-AbsLogState" title="net/aeron/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/net/aeron/spec/source/#L257" title="View source at line 257">Source</a></span></div>
</article>
