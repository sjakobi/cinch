# data/sql/kernel

Single-source-of-truth executable SQL transaction, savepoint, XA, and connection-pool checkin hygiene kernels shared by `effect/sql/backend`, `packages/postgres` and future dialect drivers (such as MySQL).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/sql/kernel</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/sql/kernel/source/">View source</a><a href="/packages/search/?q=%2Bdata/sql/kernel">Search module</a><a href="/reference-sources/data/sql/kernel.cinch" download="kernel.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../../algebra/semigroup.md), [data/bool](../bool.md), [data/finite](../finite.md), [data/machine](../machine.md), [data/option](../option.md), [relation/eq](../../relation/eq.md), [text/show](../../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

Single-source-of-truth executable SQL transaction, savepoint, XA, and
connection-pool checkin hygiene kernels shared by `effect/sql/backend`,
`packages/postgres`, and future dialect drivers (such as MySQL).

The public API exposes algebraic domain types (`TxPhase`, `TxEvent`, `TxState`,
`CheckinInput`, `CheckinAction`) with `Eq` and `Show` instances, backed 1-to-1
by packed POD transition kernels proved across all machine states via `by bv_decide`.

</details>

<details class="doc-synopsis"><summary>Synopsis (20 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CheckinAction">CheckinAction</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CheckinAction</strong></code></li><li><a class="syn-name" href="#t-CheckinInput">CheckinInput</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CheckinInput</strong></code></li><li><a class="syn-name" href="#t-TxEvent">TxEvent</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxEvent</strong></code></li><li><a class="syn-name" href="#t-TxPhase">TxPhase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxPhase</strong></code></li><li><a class="syn-name" href="#t-TxState">TxState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxState</strong></code></li><li><a class="syn-name" href="#t-TxKernelPod">TxKernelPod</a><code class="syn-sig"><span class="tok-keyword">type</span> <strong class="doc-decl-name tok-constructor">TxKernelPod</strong> = <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-action-from-code">action-from-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">action-from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code></li><li><a class="syn-name" href="#v-decide-checkin">decide-checkin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decide-checkin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinInput" title="data/sql/kernel.CheckinInput">CheckinInput</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code></li><li><a class="syn-name" href="#v-event-to-code">event-to-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">event-to-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-phase-from-code">phase-from-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phase-from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code></li><li><a class="syn-name" href="#v-phase-to-code">phase-to-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phase-to-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-pod-checkin-action">pod-checkin-action</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pod-checkin-action</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-pod-init">pod-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pod-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-pod-ok">pod-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pod-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-pod-phase">pod-phase</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pod-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-pod-read-only">pod-read-only</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pod-read-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-pod-sp-depth">pod-sp-depth</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pod-sp-depth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-pod-step">pod-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pod-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-step-tx">step-tx</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code></li><li><a class="syn-name" href="#v-tx-init">tx-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tx-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CheckinAction">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CheckinAction</strong></code><span class="doc-sig-links"><a href="#t-CheckinAction" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Mandatory hygiene action required before a checked-out connection returns to the idle pool.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-KeepClean"><code><strong class="tok-constructor">KeepClean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code><div class="doc-child-prose">Connection is completely clean and within max-idle; push directly to idle stack.</div></li><li id="k-RollbackThenKeep"><code><strong class="tok-constructor">RollbackThenKeep</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code><div class="doc-child-prose">Execute ROLLBACK to clear open/aborted transaction, then retain if healthy.</div></li><li id="k-ResetThenKeep"><code><strong class="tok-constructor">ResetThenKeep</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code><div class="doc-child-prose">Execute DISCARD ALL / COMRESETCONNECTION to clear session state, then retain if healthy.</div></li><li id="k-RollbackAndReset"><code><strong class="tok-constructor">RollbackAndReset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code><div class="doc-child-prose">Execute ROLLBACK followed by session reset, then retain if healthy.</div></li><li id="k-CloseConn"><code><strong class="tok-constructor">CloseConn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code><div class="doc-child-prose">Close the physical connection and release its pool capacity slot.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-CheckinInput">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CheckinInput</strong></code><span class="doc-sig-links"><a href="#t-CheckinInput" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L328" title="View source at line 328">Source</a></span></div>
<div class="doc-body">

Ergonomic domain input for `decide-checkin`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CheckinInput"><code><strong class="tok-constructor">CheckinInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinInput" title="data/sql/kernel.CheckinInput">CheckinInput</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">pool-closed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">conn-broken</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">tx-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code></li><li><code><span class="tok-variable">session-dirty</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">idle-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">max-idle</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TxEvent">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxEvent</strong></code><span class="doc-sig-links"><a href="#t-TxEvent" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Transaction, savepoint, and XA transition events.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BeginRw"><code><strong class="tok-constructor">BeginRw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">Begin a read-write local transaction.</div></li><li id="k-BeginRo"><code><strong class="tok-constructor">BeginRo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">Begin a read-only local transaction.</div></li><li id="k-QueryRo"><code><strong class="tok-constructor">QueryRo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">Execute a read-only query.</div></li><li id="k-QueryRw"><code><strong class="tok-constructor">QueryRw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">Execute a mutating statement.</div></li><li id="k-StmtFail"><code><strong class="tok-constructor">StmtFail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">Backend reported a statement failure inside the current transaction block.</div></li><li id="k-Savepoint"><code><strong class="tok-constructor">Savepoint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">Push a nested SAVEPOINT.</div></li><li id="k-RollbackTo"><code><strong class="tok-constructor">RollbackTo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">ROLLBACK TO SAVEPOINT (recovers Aborted back to Active while keeping savepoint defined).</div></li><li id="k-ReleaseSavepoint"><code><strong class="tok-constructor">ReleaseSavepoint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">RELEASE SAVEPOINT (pops innermost savepoint).</div></li><li id="k-Commit"><code><strong class="tok-constructor">Commit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">COMMIT active transaction.</div></li><li id="k-Rollback"><code><strong class="tok-constructor">Rollback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">ROLLBACK active or aborted transaction.</div></li><li id="k-XaStart"><code><strong class="tok-constructor">XaStart</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">XA START.</div></li><li id="k-XaEnd"><code><strong class="tok-constructor">XaEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">XA END.</div></li><li id="k-XaPrepare"><code><strong class="tok-constructor">XaPrepare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">XA PREPARE.</div></li><li id="k-XaCommit"><code><strong class="tok-constructor">XaCommit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">XA COMMIT.</div></li><li id="k-XaRollback"><code><strong class="tok-constructor">XaRollback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code><div class="doc-child-prose">XA ROLLBACK.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (3)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-TxPhase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxPhase</strong></code><span class="doc-sig-links"><a href="#t-TxPhase" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">

Logical transaction and XA lifecycle phase of a database connection.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Idle"><code><strong class="tok-constructor">Idle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code><div class="doc-child-prose">Autocommit / idle outside any transaction block ('I').</div></li><li id="k-Active"><code><strong class="tok-constructor">Active</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code><div class="doc-child-prose">Healthy open transaction block ('T').</div></li><li id="k-Aborted"><code><strong class="tok-constructor">Aborted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code><div class="doc-child-prose">Poisoned / aborted transaction block ('E', SQLSTATE 25P02); only rollback or savepoint recovery is legal.</div></li><li id="k-XaActive"><code><strong class="tok-constructor">XaActive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code><div class="doc-child-prose">Attached to an active XA branch (XA START).</div></li><li id="k-XaIdle"><code><strong class="tok-constructor">XaIdle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code><div class="doc-child-prose">Detached from XA branch (XA END) awaiting XA PREPARE or XA ROLLBACK.</div></li><li id="k-XaPrepared"><code><strong class="tok-constructor">XaPrepared</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code><div class="doc-child-prose">Two-phase commit branch prepared (XA PREPARE / PREPARE TRANSACTION).</div></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-TxState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TxState</strong></code><span class="doc-sig-links"><a href="#t-TxState" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L291" title="View source at line 291">Source</a></span></div>
<div class="doc-body">

Ergonomic domain transaction state wrapping the verified kernel.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TxState"><code><strong class="tok-constructor">TxState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code></li><li><code><span class="tok-variable">sp-depth</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">read-only</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/sql/kernel/#instances">data/sql/kernel</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-TxKernelPod">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">type</span> <strong class="doc-decl-name tok-constructor">TxKernelPod</strong> = <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#t-TxKernelPod" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Packed 32-bit register word (`phase | (ok << 8) | (sp_depth << 16) | (read_only << 24)`)
verified by `by bv_decide` across all `2^32` states.

</div>
</article>

# Values

<article class="doc-entry" id="v-action-from-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">action-from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code><span class="doc-sig-links"><a href="#v-action-from-code" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Decode a dense kernel verdict code into `CheckinAction`.

</div>
</article>

<article class="doc-entry" id="v-decide-checkin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decide-checkin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinInput" title="data/sql/kernel.CheckinInput">CheckinInput</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code><span class="doc-sig-links"><a href="#v-decide-checkin" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L338" title="View source at line 338">Source</a></span></div>
<div class="doc-body">

Compute the required pool checkin hygiene action via `pod-checkin-action`.

</div>
</article>

<article class="doc-entry" id="v-event-to-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">event-to-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-event-to-code" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Encode `TxEvent` to its dense `U8` kernel tag.

</div>
</article>

<article class="doc-entry" id="v-phase-from-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phase-from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code><span class="doc-sig-links"><a href="#v-phase-from-code" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Decode a dense `U8` kernel tag to `TxPhase`.

</div>
</article>

<article class="doc-entry" id="v-phase-to-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phase-to-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-phase-to-code" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Encode `TxPhase` to its dense `U8` kernel tag.

</div>
</article>

<article class="doc-entry" id="v-pod-checkin-action">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pod-checkin-action</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-pod-checkin-action" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L319" title="View source at line 319">Source</a></span></div>
<div class="doc-body">

Pure POD checkin hygiene kernel proved by `by bv_decide`.

</div>
</article>

<article class="doc-entry" id="v-pod-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pod-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pod-init" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Initial POD transaction state (`phase = 0`, `ok = 1`, `sp = 0`, `ro = 0`).

</div>
</article>

<article class="doc-entry" id="v-pod-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pod-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-pod-ok" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Project `ok` (bits `8..15`) from `TxKernelPod`.

</div>
</article>

<article class="doc-entry" id="v-pod-phase">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pod-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-pod-phase" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

Project `phase` (bits `0..7`) from `TxKernelPod`.

</div>
</article>

<article class="doc-entry" id="v-pod-read-only">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pod-read-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-pod-read-only" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L229" title="View source at line 229">Source</a></span></div>
<div class="doc-body">

Project `read-only` (bits `24..31`) from `TxKernelPod`.

</div>
</article>

<article class="doc-entry" id="v-pod-sp-depth">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pod-sp-depth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-pod-sp-depth" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L223" title="View source at line 223">Source</a></span></div>
<div class="doc-body">

Project `sp-depth` (bits `16..23`) from `TxKernelPod`.

</div>
</article>

<article class="doc-entry" id="v-pod-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pod-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pod-step" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L247" title="View source at line 247">Source</a></span></div>
<div class="doc-body">

Pure bitvector transition kernel proved directly by `by bv_decide` below.

</div>
</article>

<article class="doc-entry" id="v-step-tx">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-tx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code><span class="doc-sig-links"><a href="#v-step-tx" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

Step `TxState` on `TxEvent` directly through `pod-step`, returning `None` when forbidden.

</div>
</article>

<article class="doc-entry" id="v-tx-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tx-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code><span class="doc-sig-links"><a href="#v-tx-init" title="Permalink">#</a><a href="/packages/stdlib/data/sql/kernel/source/#L298" title="View source at line 298">Source</a></span></div>
<div class="doc-body">

Initial idle `TxState`.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_TxEvent"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel.Eq_TxEvent</code></span></li>
<li id="i-Eq_TxState"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel.Eq_TxState</code></span></li>
<li id="i-Finite_TxEvent"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/finite/#c-Finite" title="data/finite.Finite">Finite</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel.Finite_TxEvent</code></span></li>
<li id="i-Show_TxEvent"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxEvent" title="data/sql/kernel.TxEvent">TxEvent</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel.Show_TxEvent</code></span></li>
<li id="i-Show_TxState"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxState" title="data/sql/kernel.TxState">TxState</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel.Show_TxState</code></span></li>
<li id="i-_inst_127_1"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel._inst_127_1</code></span><div class="doc-child-prose">Structural equality for CheckinAction.</div></li>
<li id="i-_inst_132_1"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-CheckinAction" title="data/sql/kernel.CheckinAction">CheckinAction</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel._inst_132_1</code></span><div class="doc-child-prose">Diagnostic rendering for CheckinAction.</div></li>
<li id="i-_inst_47_1"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel._inst_47_1</code></span><div class="doc-child-prose">Structural equality for TxPhase.</div></li>
<li id="i-_inst_52_1"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/sql/kernel/#t-TxPhase" title="data/sql/kernel.TxPhase">TxPhase</a></code> <span class="doc-inst-meta">Implicit · <code>data/sql/kernel._inst_52_1</code></span><div class="doc-child-prose">Diagnostic rendering for TxPhase.</div></li>
</ul>
