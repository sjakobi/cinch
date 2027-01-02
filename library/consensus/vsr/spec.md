# consensus/vsr/spec

Formal Model M12 (`VsrMachine`) and abstract reference specification (`AbstractReplicatedLog`) for Viewstamped Replication Revisited (Liskov & Cowling 2012) (`consensus/vsr/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import consensus/vsr/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/consensus/vsr/spec/source/">View source</a><a href="/packages/search/?q=%2Bconsensus/vsr/spec">Search module</a><a href="/reference-sources/consensus/vsr/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M12 (`VsrMachine`) and abstract reference specification
(`AbstractReplicatedLog`) for Viewstamped Replication Revisited (Liskov &
Cowling 2012) (`Consensus.Vsr.Spec`).

Models a 3-replica VSR cluster (`R0`, `R1`, `R2`; quorum = 2) over bounded
views `0..2`, log slots `1..2`, and binary command values (`1 = ValA`,
`2 = ValB`; `0 = empty`), with conflicting per-view proposals so every view
change actively tests agreement, quorum intersection, and uncommitted-suffix
truncation across all four abstract `(c1, c2)` commit outcomes:
  * Normal replication: primary `Prepare`, backup `Prepare` reception (with
    non-deterministic delivery/reordering/drop and piggybacked commit),
    primary quorum `PrepareOk` commit, and backup `Commit` propagation.
  * View Change protocol: `StartViewChange` (on primary crash/timeout or
    higher-view propagation) -> quorum `DoViewChange` log selection by
    highest `(normal-view, op-num)` + `max(commit-num)` -> `StartView`
    broadcast & backup installation (truncating divergent uncommitted
    suffixes while strictly preserving every committed entry).
  * Primary crash / partition (`R0Down`, `R1Down`) and post-recovery heal
    (`HealedAllUp`) preserving `quorum_up` and finite stuttering refinement
    onto `AbstractReplicatedLog`.

Exhaustively verified at compile time under `CINCH_MODEL_FAIL_ON_CAPPED=1`
(`capped: false`, `0 violations` in `< 5s`):
  * `vsrSafety` (`always`):
      - **Agreement**: no two replicas ever commit different values at the
        same log index.
      - **Log Matching / Commit Prefix**: `commit <= len`, contiguous log
        prefixes, and any two committed prefixes agree on every shared index.
      - **Quorum Safety**: every new view primary preserves every value
        committed in any earlier view.
  * `prefixStability`, `viewMonotonic`, `quorumNormalStable` (`stable`):
      - **Prefix Stability**: once `(index, val)` is committed at any replica
        (`op 1 = A`, `op 1 = B`, or `op 2`), it remains committed forever.
      - **View Monotonicity**: replica views never decrease (`safety-ok`).
      - **Quorum Stabilization**: under fairness, the cluster settles into a
        `Normal` quorum in `max-view` and remains stable.
  * `viewChangeConverges` & `proposedOpCommits` (`leads_to` with `fair_each`):
      - **Liveness**: under fairness (`quorum_up` + fair delivery/view change),
        every view change converges to a `Normal` quorum and every proposed
        operation eventually commits across a quorum.
  * `refines VsrMachine AbstractReplicatedLog` with strictly decreasing
    `measure = vsr-measure`.

</details>

<details class="doc-synopsis"><summary>Synopsis (23 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsLogState">AbsLogState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLogState</strong></code></li><li><a class="syn-name" href="#t-CrashState">CrashState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CrashState</strong></code></li><li><a class="syn-name" href="#t-Node">Node</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code></li><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#v-abs-log-commit1">abs-log-commit1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-log-commit1</strong>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 2) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code></li><li><a class="syn-name" href="#v-abs-log-commit2">abs-log-commit2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-log-commit2</strong>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 2) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code></li><li><a class="syn-name" href="#v-abs-log-init">abs-log-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-log-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code></li><li><a class="syn-name" href="#v-any-in-vc">any-in-vc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-in-vc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-init">init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-invariants">invariants</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-measure">measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-quorum-committed1">quorum-committed1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quorum-committed1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-quorum-normal-max-view">quorum-normal-max-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quorum-normal-max-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-commit-backup">step-commit-backup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-commit-backup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-commit-primary">step-commit-primary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-commit-primary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-crash">step-crash</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-crash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-heal">step-heal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-heal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-install-start-view">step-install-start-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-install-start-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-prepare-recv">step-prepare-recv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-prepare-recv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-propose">step-propose</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-propose</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-start-vc">step-start-vc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-start-vc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-step-start-view">step-start-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-start-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsLogState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsLogState</strong></code><span class="doc-sig-links"><a href="#t-AbsLogState" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L571" title="View source at line 571">Source</a></span></div>
<div class="doc-body">

Pure abstract replicated log committing slots `1..2` monotonically.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsLogState"><code><strong class="tok-constructor">AbsLogState</strong>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-c1</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Irreversibly committed command at log index 1 (0 = empty, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">abs-c2</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Irreversibly committed command at log index 2 (0 = empty, 1 = A, 2 = B).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-CrashState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CrashState</strong></code><span class="doc-sig-links"><a href="#t-CrashState" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Primary crash/partition lifecycle (at most 1 replica down so quorum = 2 holds).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FreshAllUp"><code><strong class="tok-constructor">FreshAllUp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-CrashState" title="consensus/vsr/spec.CrashState">CrashState</a></code><div class="doc-child-prose">All 3 replicas up initially (fault budget available).</div></li><li id="k-R0Down"><code><strong class="tok-constructor">R0Down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-CrashState" title="consensus/vsr/spec.CrashState">CrashState</a></code><div class="doc-child-prose">Replica 0 (view-0 primary) crashed or partitioned from quorum {R1, R2}.</div></li><li id="k-R1Down"><code><strong class="tok-constructor">R1Down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-CrashState" title="consensus/vsr/spec.CrashState">CrashState</a></code><div class="doc-child-prose">Replica 1 (view-1 primary) crashed or partitioned from quorum {R0, R2}.</div></li><li id="k-HealedAllUp"><code><strong class="tok-constructor">HealedAllUp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-CrashState" title="consensus/vsr/spec.CrashState">CrashState</a></code><div class="doc-child-prose">All 3 replicas up after healing a primary crash/partition.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Node">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code><span class="doc-sig-links"><a href="#t-Node" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Replica identifier in the 3-node VSR cluster (`R0`, `R1`, `R2`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-R0"><code><strong class="tok-constructor">R0</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a></code><div class="doc-child-prose">Replica 0 (primary of view 0).</div></li><li id="k-R1"><code><strong class="tok-constructor">R1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a></code><div class="doc-child-prose">Replica 1 (primary of view 1).</div></li><li id="k-R2"><code><strong class="tok-constructor">R2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a></code><div class="doc-child-prose">Replica 2 (primary of view 2).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Concrete 3-replica VSR cluster state for Formal Model M12 `VsrMachine`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-State"><code><strong class="tok-constructor">State</strong>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-CrashState" title="consensus/vsr/spec.CrashState">CrashState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">r0-view</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Current view of R0 (0..2, monotonically non-decreasing).</div></li><li><code><span class="tok-variable">r0-nview</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Highest Normal view of R0 (0..2).</div></li><li><code><span class="tok-variable">r0-vc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">True when R0 is in ViewChange, False when Normal.</div></li><li><code><span class="tok-variable">r0-s1</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Log entry at index 1 on R0 (0 = empty, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">r0-s2</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Log entry at index 2 on R0 (0 = empty, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">r0-commit</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Commit index on R0 (0..2, &lt;= log-len).</div></li><li><code><span class="tok-variable">r1-view</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Current view of R1 (0..2, monotonically non-decreasing).</div></li><li><code><span class="tok-variable">r1-nview</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Highest Normal view of R1 (0..2).</div></li><li><code><span class="tok-variable">r1-vc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">True when R1 is in ViewChange, False when Normal.</div></li><li><code><span class="tok-variable">r1-s1</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Log entry at index 1 on R1 (0 = empty, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">r1-s2</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Log entry at index 2 on R1 (0 = empty, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">r1-commit</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Commit index on R1 (0..2, &lt;= log-len).</div></li><li><code><span class="tok-variable">r2-view</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Current view of R2 (0..2, monotonically non-decreasing).</div></li><li><code><span class="tok-variable">r2-nview</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Highest Normal view of R2 (0..2).</div></li><li><code><span class="tok-variable">r2-vc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">True when R2 is in ViewChange, False when Normal.</div></li><li><code><span class="tok-variable">r2-s1</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Log entry at index 1 on R2 (0 = empty, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">r2-s2</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Log entry at index 2 on R2 (0 = empty, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">r2-commit</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Commit index on R2 (0..2, &lt;= log-len).</div></li><li><code><span class="tok-variable">crashed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-CrashState" title="consensus/vsr/spec.CrashState">CrashState</a></code><div class="doc-child-prose">Active primary crash/partition lifecycle state.</div></li><li><code><span class="tok-variable">req-active</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">True once a client operation has been proposed (tracks liveness).</div></li><li><code><span class="tok-variable">hist-c1</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Ghost history of first committed value at log index 1 (0 = none, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">hist-c2</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 2 }</code><div class="doc-child-prose">Ghost history of first committed value at log index 2 (0 = none, 1 = A, 2 = B).</div></li><li><code><span class="tok-variable">safety-ok</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Ghost safety/monotonicity monitor: stays True iff Agreement, Quorum Safety, and View Monotonicity all hold on every transition.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-log-commit1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-log-commit1</strong>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 2) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-abs-log-commit1" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L582" title="View source at line 582">Source</a></span></div>
<div class="doc-body">

Abstract commit of index 1 with command value `v` (`1 = A` or `2 = B`).

</div>
</article>

<article class="doc-entry" id="v-abs-log-commit2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-log-commit2</strong>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 2) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-abs-log-commit2" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L589" title="View source at line 589">Source</a></span></div>
<div class="doc-body">

Abstract commit of index 2 with command value `v` once index 1 is committed.

</div>
</article>

<article class="doc-entry" id="v-abs-log-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-log-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-abs-log-init" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L578" title="View source at line 578">Source</a></span></div>
<div class="doc-body">

Initial empty `AbstractReplicatedLog`.

</div>
</article>

<article class="doc-entry" id="v-any-in-vc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-in-vc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-any-in-vc" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L549" title="View source at line 549">Source</a></span></div>
<div class="doc-body">

True iff at least one replica is currently in `ViewChange`.

</div>
</article>

<article class="doc-entry" id="v-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-init" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

Initial state of M12 `VsrMachine`: all 3 replicas `Normal` in view `0`, empty logs.

</div>
</article>

<article class="doc-entry" id="v-invariants">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-invariants" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L526" title="View source at line 526">Source</a></span></div>
<div class="doc-body">

Complete M12 safety invariant verified across every reachable state:
  1. **Agreement**: no two replicas ever commit different values at the same index.
  2. **Log Matching / Commit Prefix**: `commit <= len`, contiguous logs,
     and committed prefixes match across all pairs and ghost commit history.
  3. **Quorum Safety**: every new view primary preserves every value
     committed in any earlier view (`safety-ok`).

</div>
</article>

<article class="doc-entry" id="v-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-measure" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L618" title="View source at line 618">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure for every concrete step that leaves
`vsr-view` unchanged.

</div>
</article>

<article class="doc-entry" id="v-quorum-committed1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quorum-committed1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-quorum-committed1" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L321" title="View source at line 321">Source</a></span></div>
<div class="doc-body">

True iff at least 2 (a quorum) of replicas have committed index 1.

</div>
</article>

<article class="doc-entry" id="v-quorum-normal-max-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quorum-normal-max-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-quorum-normal-max-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L312" title="View source at line 312">Source</a></span></div>
<div class="doc-body">

True iff at least 2 (a quorum) of up replicas are `Normal` in `max-view s`.

</div>
</article>

<article class="doc-entry" id="v-step-commit-backup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-commit-backup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-commit-backup" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L398" title="View source at line 398">Source</a></span></div>
<div class="doc-body">

Normal Operation (Backup receives `Commit` in same view `v`):
backup `b` advances `commit-num` by 1 up to `min(p.commit, len(b))`.

</div>
</article>

<article class="doc-entry" id="v-step-commit-primary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-commit-primary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-commit-primary" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L377" title="View source at line 377">Source</a></span></div>
<div class="doc-body">

Normal Operation (Primary quorum `PrepareOk` -> `Commit`):
once primary `p` and at least one backup in `max-view s` have prepared `commit + 1`,
primary advances `commit-num` by 1.

</div>
</article>

<article class="doc-entry" id="v-step-crash">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-crash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-crash" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L479" title="View source at line 479">Source</a></span></div>
<div class="doc-body">

Fault Injection: crash/partition the active view's primary (`R0` in view 0
or `R1` in view 1) while preserving `quorum_up` (at most 1 replica down).

</div>
</article>

<article class="doc-entry" id="v-step-heal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-heal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-heal" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L504" title="View source at line 504">Source</a></span></div>
<div class="doc-body">

Fault Recovery: heal crashed/partitioned primary back to `HealedAllUp`
once the surviving quorum has established a `Normal` higher view and
committed `op 1`, so the recovered replica rejoins via `StartView`.

</div>
</article>

<article class="doc-entry" id="v-step-install-start-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-install-start-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-install-start-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L459" title="View source at line 459">Source</a></span></div>
<div class="doc-body">

View Change Step 3 (Backup installs `StartView(mv)` from `Normal` primary):
overwrites uncommitted suffix with `p`'s authoritative log, transitions to
`Normal` in `mv`, and adopts `max(b.commit, p.commit)`.

</div>
</article>

<article class="doc-entry" id="v-step-prepare-recv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-prepare-recv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-prepare-recv" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L356" title="View source at line 356">Source</a></span></div>
<div class="doc-body">

Normal Operation (Backup receives `Prepare` in same view `v`):
backup `b` appends `len(b) + 1` from primary `p` and applies piggybacked `p.commit`.

</div>
</article>

<article class="doc-entry" id="v-step-propose">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-propose</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-propose" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L339" title="View source at line 339">Source</a></span></div>
<div class="doc-body">

Normal Operation (Primary `Prepare`): up `Normal` primary of `max-view s`
appends its view-distinct command (`op 1`, or `op 2` once `op 1` committed).

</div>
</article>

<article class="doc-entry" id="v-step-start-vc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-start-vc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-start-vc" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L416" title="View source at line 416">Source</a></span></div>
<div class="doc-body">

View Change Step 1 (`StartViewChange`):
an up replica `n` advances `view` by 1 (`0 -> 1` or `1 -> 2`) and enters
`ViewChange`, keeping `normal-view` unchanged.

</div>
</article>

<article class="doc-entry" id="v-step-start-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-start-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-Node" title="consensus/vsr/spec.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a></code><span class="doc-sig-links"><a href="#v-step-start-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L434" title="View source at line 434">Source</a></span></div>
<div class="doc-body">

View Change Step 2 (`DoViewChange` Quorum -> New Primary `StartView`):
new primary `p = primary(v)` collects `DoViewChange(v)` from itself and peer
`q /= p` (quorum = 2), selects highest `(normal-view, log-len)`, adopts
`max(commit)`, checks Quorum Safety, and transitions to `Normal` in `v`.

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-State" title="consensus/vsr/spec.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/consensus/vsr/spec/#t-AbsLogState" title="consensus/vsr/spec.AbsLogState">AbsLogState</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/consensus/vsr/spec/source/#L606" title="View source at line 606">Source</a></span></div>
<div class="doc-body">

Abstraction projection mapping concrete 3-replica VSR state onto the
globally committed prefix of `AbstractReplicatedLog`.

</div>
</article>
