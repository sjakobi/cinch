# store/kv/spec

Formal Model M11 (`KvMeshMachine`) and abstract reference specification (`AbstractAtomicKv`) proving cross-core **linearizability** of share-nothing SPSC key-partitioned KV routing (`store/kv/spec`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/kv/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/kv/spec/source/">View source</a><a href="/packages/search/?q=%2Bstore/kv/spec">Search module</a><a href="/reference-sources/store/kv/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Formal Model M11 (`KvMeshMachine`) and abstract reference specification
(`AbstractAtomicKv`) proving cross-core **linearizability** of share-nothing
SPSC key-partitioned KV routing (`Store.Kv.Spec`).

Models 2 cores (`Core0`, `Core1`) sharing an owner-partitioned key owned
exclusively by `Core0`:
  * `Core0` executes local requests (`OpGet`, `OpSet0`, `OpSet1`) directly on
    its owned KV state `owner-val`.
  * `Core1` forwards cross-core requests over a bounded SPSC request ring
    (`Core1 -> Core0`), `Core0` pops and executes them exclusively on
    `owner-val` (the exact linearization point!) and pushes the reply back
    over the SPSC reply ring (`Core0 -> Core1`), and `Core1` pops and
    delivers the reply to its client.

Exhaustively verified at compile time under `CINCH_MODEL_FAIL_ON_CAPPED=1`
(`capped: false`, `0 violations` in `< 3s`):
  * `kvMeshSafety` (`always`):
      - **Exclusive Owner Mutation**: only `Core0` ever mutates `owner-val`
        (`not non-owner-mutated`).
      - **At-Most-Once Reply**: every submitted request receives at most one
        reply (`c0-reply-count <= 1 && c1-reply-count <= 1`).
      - **Response Consistency**: every reply matches the exact linearized
        value observed/written at the `Core0` execution point
        (`reply-consistent`).
      - **SPSC Ring Coherence**: request/reply rings stay strictly coherent
        with `Core1`'s in-flight state.
  * `kvMeshDeadlockFree` (`deadlock_free`): SPSC request/reply mesh never
    deadlocks.
  * `localReqCompletes` & `remoteReqCompletes` (`leads_to` with `fair_each`):
    every submitted local (`Core0`) or cross-core (`Core1`) request eventually
    executes on `Core0` and delivers its reply.
  * `refines KvMeshMachine AbstractAtomicKv` with strictly decreasing
    stuttering `measure = kv-mesh-measure`: proves **cross-core
    linearizability** with zero infinite stuttering!

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsKvState">AbsKvState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsKvState</strong></code></li><li><a class="syn-name" href="#t-AbsPhase">AbsPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsPhase</strong></code></li><li><a class="syn-name" href="#t-C0Phase">C0Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">C0Phase</strong></code></li><li><a class="syn-name" href="#t-C1Phase">C1Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">C1Phase</strong></code></li><li><a class="syn-name" href="#t-Core">Core</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Core</strong></code></li><li><a class="syn-name" href="#t-MeshState">MeshState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MeshState</strong></code></li><li><a class="syn-name" href="#t-Op">Op</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Op</strong></code></li><li><a class="syn-name" href="#t-Reply">Reply</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reply</strong></code></li><li><a class="syn-name" href="#v-abs-kv-init">abs-kv-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-kv-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code></li><li><a class="syn-name" href="#v-abs-kv-invoke">abs-kv-invoke</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-kv-invoke</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code></li><li><a class="syn-name" href="#v-abs-kv-linearize">abs-kv-linearize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-kv-linearize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code></li><li><a class="syn-name" href="#v-abs-kv-return">abs-kv-return</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-kv-return</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code></li><li><a class="syn-name" href="#v-mesh-init">mesh-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code></li><li><a class="syn-name" href="#v-mesh-invariants">mesh-invariants</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-mesh-measure">mesh-measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mesh-view">mesh-view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code></li><li><a class="syn-name" href="#v-step-deliver">step-deliver</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code></li><li><a class="syn-name" href="#v-step-forward-req">step-forward-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-forward-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code></li><li><a class="syn-name" href="#v-step-owner-exec">step-owner-exec</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-owner-exec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code></li><li><a class="syn-name" href="#v-step-recv-reply">step-recv-reply</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-recv-reply</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code></li><li><a class="syn-name" href="#v-step-submit">step-submit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-submit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsKvState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsKvState</strong></code><span class="doc-sig-links"><a href="#t-AbsKvState" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L498" title="View source at line 498">Source</a></span></div>
<div class="doc-body">

Pure atomic single-key linearizable KV specification (`AbstractAtomicKv`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsKvState"><code><strong class="tok-constructor">AbsKvState</strong>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsPhase" title="store/kv/spec.AbsPhase">AbsPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsPhase" title="store/kv/spec.AbsPhase">AbsPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-val</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 }</code><div class="doc-child-prose">Atomic linearizable key value (0..1).</div></li><li><code><span class="tok-variable">abs-c0-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsPhase" title="store/kv/spec.AbsPhase">AbsPhase</a></code><div class="doc-child-prose">External call/return phase of caller Core0.</div></li><li><code><span class="tok-variable">abs-c0-op</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Pending op of caller Core0 (OpNone when not AbsPending).</div></li><li><code><span class="tok-variable">abs-c0-rep</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Linearized reply of caller Core0 (RepNone when not AbsReady).</div></li><li><code><span class="tok-variable">abs-c1-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsPhase" title="store/kv/spec.AbsPhase">AbsPhase</a></code><div class="doc-child-prose">External call/return phase of caller Core1.</div></li><li><code><span class="tok-variable">abs-c1-op</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Pending op of caller Core1 (OpNone when not AbsPending).</div></li><li><code><span class="tok-variable">abs-c1-rep</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Linearized reply of caller Core1 (RepNone when not AbsReady).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-AbsPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsPhase</strong></code><span class="doc-sig-links"><a href="#t-AbsPhase" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Abstract client phase in `AbstractAtomicKv`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsIdle"><code><strong class="tok-constructor">AbsIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsPhase" title="store/kv/spec.AbsPhase">AbsPhase</a></code><div class="doc-child-prose">No in-flight operation.</div></li><li id="k-AbsPending"><code><strong class="tok-constructor">AbsPending</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsPhase" title="store/kv/spec.AbsPhase">AbsPhase</a></code><div class="doc-child-prose">Operation invoked and awaiting its atomic linearization point.</div></li><li id="k-AbsReady"><code><strong class="tok-constructor">AbsReady</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsPhase" title="store/kv/spec.AbsPhase">AbsPhase</a></code><div class="doc-child-prose">Operation linearized atomically; reply ready to return to caller.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-C0Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">C0Phase</strong></code><span class="doc-sig-links"><a href="#t-C0Phase" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Request lifecycle phase on owner core `Core0`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-C0Idle"><code><strong class="tok-constructor">C0Idle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C0Phase" title="store/kv/spec.C0Phase">C0Phase</a></code><div class="doc-child-prose">Core0 has no active local client request.</div></li><li id="k-C0Pending"><code><strong class="tok-constructor">C0Pending</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C0Phase" title="store/kv/spec.C0Phase">C0Phase</a></code><div class="doc-child-prose">Core0 accepted a local request (c0-op) awaiting execution on owner-val.</div></li><li id="k-C0Done"><code><strong class="tok-constructor">C0Done</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C0Phase" title="store/kv/spec.C0Phase">C0Phase</a></code><div class="doc-child-prose">Core0 executed the local request and holds reply c0-rep for delivery.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-C1Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">C1Phase</strong></code><span class="doc-sig-links"><a href="#t-C1Phase" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Request lifecycle phase on remote peer core `Core1`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-C1Idle"><code><strong class="tok-constructor">C1Idle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C1Phase" title="store/kv/spec.C1Phase">C1Phase</a></code><div class="doc-child-prose">Core1 has no active cross-core client request.</div></li><li id="k-C1WaitSend"><code><strong class="tok-constructor">C1WaitSend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C1Phase" title="store/kv/spec.C1Phase">C1Phase</a></code><div class="doc-child-prose">Core1 accepted a remote-key request (c1-op) awaiting SPSC enqueue to Core0.</div></li><li id="k-C1ReqInRing"><code><strong class="tok-constructor">C1ReqInRing</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C1Phase" title="store/kv/spec.C1Phase">C1Phase</a></code><div class="doc-child-prose">Request is sitting in the Core1 -&gt; Core0 SPSC request ring.</div></li><li id="k-C1RepInRing"><code><strong class="tok-constructor">C1RepInRing</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C1Phase" title="store/kv/spec.C1Phase">C1Phase</a></code><div class="doc-child-prose">Core0 executed the request and pushed the reply into the Core0 -&gt; Core1 SPSC reply ring.</div></li><li id="k-C1RepReady"><code><strong class="tok-constructor">C1RepReady</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C1Phase" title="store/kv/spec.C1Phase">C1Phase</a></code><div class="doc-child-prose">Core1 popped the reply from SPSC and is ready to deliver c1-rep to the client.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Core">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Core</strong></code><span class="doc-sig-links"><a href="#t-Core" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Logical CPU core identifier (`Core0` owns the key, `Core1` forwards via SPSC).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Core0"><code><strong class="tok-constructor">Core0</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a></code><div class="doc-child-prose">Owner core holding the exclusive KV shard for the partitioned key.</div></li><li id="k-Core1"><code><strong class="tok-constructor">Core1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a></code><div class="doc-child-prose">Remote peer core forwarding requests for Core0's key over CoreMesh SPSC.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MeshState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MeshState</strong></code><span class="doc-sig-links"><a href="#t-MeshState" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L200" title="View source at line 200">Source</a></span></div>
<div class="doc-body">

Concrete state of M11 `KvMeshMachine`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MeshState"><code><strong class="tok-constructor">MeshState</strong>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C0Phase" title="store/kv/spec.C0Phase">C0Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C1Phase" title="store/kv/spec.C1Phase">C1Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">owner-val</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 }</code><div class="doc-child-prose">Partitioned key's current value stored exclusively on Core0 (0..1).</div></li><li><code><span class="tok-variable">c0-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C0Phase" title="store/kv/spec.C0Phase">C0Phase</a></code><div class="doc-child-prose">Active local request phase on Core0.</div></li><li><code><span class="tok-variable">c0-op</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Active local operation on Core0 (OpNone when not C0Pending).</div></li><li><code><span class="tok-variable">c0-rep</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Completed local reply on Core0 (RepNone when not C0Done).</div></li><li><code><span class="tok-variable">c1-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-C1Phase" title="store/kv/spec.C1Phase">C1Phase</a></code><div class="doc-child-prose">Active remote-forwarding request phase on Core1.</div></li><li><code><span class="tok-variable">c1-op</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Active remote operation on Core1 (OpNone when idle or reply received).</div></li><li><code><span class="tok-variable">c1-rep</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Completed remote reply on Core1 (RepNone until Core0 executes).</div></li><li><code><span class="tok-variable">req-ring</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Bounded 1-slot Core1 -&gt; Core0 SPSC request ring (OpNone when empty).</div></li><li><code><span class="tok-variable">rep-ring</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Bounded 1-slot Core0 -&gt; Core1 SPSC reply ring (RepNone when empty).</div></li><li><code><span class="tok-variable">c0-reply-count</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 }</code><div class="doc-child-prose">Replies emitted for the current Core0 request (0 or 1, at-most-once).</div></li><li><code><span class="tok-variable">c1-reply-count</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 }</code><div class="doc-child-prose">Replies emitted for the current Core1 request (0 or 1, at-most-once).</div></li><li><code><span class="tok-variable">c0-lin-reply</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Ghost snapshot of the linearized reply computed by Core0 for Core0's request.</div></li><li><code><span class="tok-variable">c1-lin-reply</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Ghost snapshot of the linearized reply computed by Core0 for Core1's request.</div></li><li><code><span class="tok-variable">non-owner-mutated</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Ghost safety monitor: remains False iff only Core0 ever mutates owner-val.</div></li><li><code><span class="tok-variable">reply-consistent</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Ghost safety monitor: remains True iff every reply matches the exact linearized snapshot.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Op">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Op</strong></code><span class="doc-sig-links"><a href="#t-Op" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

KV operation submitted by a client on either core (or `OpNone` when idle/empty).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OpNone"><code><strong class="tok-constructor">OpNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Sentinel indicating no pending operation / empty request ring slot.</div></li><li id="k-OpGet"><code><strong class="tok-constructor">OpGet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Read current value (0 or 1).</div></li><li id="k-OpSet0"><code><strong class="tok-constructor">OpSet0</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Write value 0.</div></li><li id="k-OpSet1"><code><strong class="tok-constructor">OpSet1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a></code><div class="doc-child-prose">Write value 1.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Reply">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reply</strong></code><span class="doc-sig-links"><a href="#t-Reply" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Linearized operation reply returned to a client (or `RepNone` when none/empty).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RepNone"><code><strong class="tok-constructor">RepNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">Sentinel indicating no reply / empty reply ring slot.</div></li><li id="k-RepVal0"><code><strong class="tok-constructor">RepVal0</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">GET observed value 0.</div></li><li id="k-RepVal1"><code><strong class="tok-constructor">RepVal1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">GET observed value 1.</div></li><li id="k-RepSetOk"><code><strong class="tok-constructor">RepSetOk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Reply" title="store/kv/spec.Reply">Reply</a></code><div class="doc-child-prose">SET completed with +OK.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-kv-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-kv-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code><span class="doc-sig-links"><a href="#v-abs-kv-init" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L515" title="View source at line 515">Source</a></span></div>
<div class="doc-body">

Initial state of `AbstractAtomicKv`.

</div>
</article>

<article class="doc-entry" id="v-abs-kv-invoke">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-kv-invoke</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code><span class="doc-sig-links"><a href="#v-abs-kv-invoke" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L527" title="View source at line 527">Source</a></span></div>
<div class="doc-body">

Abstract invoke: client on `core` submits `op` (`AbsIdle -> AbsPending`).

</div>
</article>

<article class="doc-entry" id="v-abs-kv-linearize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-kv-linearize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code><span class="doc-sig-links"><a href="#v-abs-kv-linearize" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L540" title="View source at line 540">Source</a></span></div>
<div class="doc-body">

Abstract linearization point: atomically applies `core`'s pending op to
`abs-val` and transitions `AbsPending -> AbsReady`.

</div>
</article>

<article class="doc-entry" id="v-abs-kv-return">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-kv-return</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code><span class="doc-sig-links"><a href="#v-abs-kv-return" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L568" title="View source at line 568">Source</a></span></div>
<div class="doc-body">

Abstract return: caller observes reply and returns to `AbsIdle`.

</div>
</article>

<article class="doc-entry" id="v-mesh-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code><span class="doc-sig-links"><a href="#v-mesh-init" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Initial idle state of `KvMeshMachine`.

</div>
</article>

<article class="doc-entry" id="v-mesh-invariants">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-mesh-invariants" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L484" title="View source at line 484">Source</a></span></div>
<div class="doc-body">

Complete M11 safety invariant verified across every reachable state:
  1. **Exclusive Owner Mutation**: `not s.non-owner-mutated`.
  2. **At-Most-Once Reply**: `s.c0-reply-count <= 1 && s.c1-reply-count <= 1`.
  3. **Response Consistency**: `s.reply-consistent` and live replies match
     the exact linearized snapshots computed on `Core0`.
  4. **SPSC Ring Coherence**: request and reply rings mirror `Core1`'s phase.

</div>
</article>

<article class="doc-entry" id="v-mesh-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mesh-measure" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L620" title="View source at line 620">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure for SPSC transport steps:
  * `kv-step-forward-req` (`C1WaitSend -> C1ReqInRing`): `2 -> 1`
  * `kv-step-recv-reply` (`C1RepInRing -> C1RepReady`): `1 -> 0`

</div>
</article>

<article class="doc-entry" id="v-mesh-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-AbsKvState" title="store/kv/spec.AbsKvState">AbsKvState</a></code><span class="doc-sig-links"><a href="#v-mesh-view" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L606" title="View source at line 606">Source</a></span></div>
<div class="doc-body">

Abstraction map from concrete 2-core SPSC mesh state onto `AbstractAtomicKv`.

</div>
</article>

<article class="doc-entry" id="v-step-deliver">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-deliver</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code><span class="doc-sig-links"><a href="#v-step-deliver" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L406" title="View source at line 406">Source</a></span></div>
<div class="doc-body">

Deliver the completed reply to the calling client on `core`, returning
`core` to idle and checking reply consistency against the linearized snapshot.

</div>
</article>

<article class="doc-entry" id="v-step-forward-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-forward-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code><span class="doc-sig-links"><a href="#v-step-forward-req" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L301" title="View source at line 301">Source</a></span></div>
<div class="doc-body">

`Core1` packs its pending remote-key request into a `MsgEnvelope` and
pushes it onto the `Core1 -> Core0` SPSC ring (does NOT touch `owner-val`).

</div>
</article>

<article class="doc-entry" id="v-step-owner-exec">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-owner-exec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code><span class="doc-sig-links"><a href="#v-step-owner-exec" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

**Owner Core (`Core0`) Exclusive Execution Point** (linearization point):
  * For `Core0`: executes `Core0`'s local request directly on `owner-val`.
  * For `Core1`: `Core0` pops `req-ring`, executes `Core1`'s forwarded
    request exclusively on `owner-val`, and pushes the reply onto `rep-ring`.

</div>
</article>

<article class="doc-entry" id="v-step-recv-reply">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-recv-reply</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code><span class="doc-sig-links"><a href="#v-step-recv-reply" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L379" title="View source at line 379">Source</a></span></div>
<div class="doc-body">

`Core1` pops the completed reply `MsgEnvelope` from the `Core0 -> Core1`
SPSC reply ring (`C1RepInRing -> C1RepReady`).

</div>
</article>

<article class="doc-entry" id="v-step-submit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-submit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Core" title="store/kv/spec.Core">Core</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-Op" title="store/kv/spec.Op">Op</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/spec/#t-MeshState" title="store/kv/spec.MeshState">MeshState</a></code><span class="doc-sig-links"><a href="#v-step-submit" title="Permalink">#</a><a href="/packages/stdlib/store/kv/spec/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Submit a new client request `op` (`OpGet`/`OpSet0`/`OpSet1`) on `core`
(`Core0` local or `Core1` remote).

</div>
</article>
