# store/wal/spec

Compile-time formal TLA+-style model M10 (`WalMachine`) and abstract specification (`AbstractDurableLog`) for the 4 KiB-aligned group-commit WAL (`store/wal/engine`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/wal/spec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/wal/spec/source/">View source</a><a href="/packages/search/?q=%2Bstore/wal/spec">Search module</a><a href="/reference-sources/store/wal/spec.cinch" download="spec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md).

<details class="doc-notes"><summary>Module notes</summary>

Compile-time formal TLA+-style model M10 (`WalMachine`) and abstract
specification (`AbstractDurableLog`) for the 4 KiB-aligned group-commit WAL
(`Store.Wal.Engine`).

Models a bounded WAL (`0..3` LSNs, 2 segments `0..1`) with explicit volatile
RAM batch staging (`appended-lsn`), un-fsynced volatile disk write cache
(`written-lsn`), `fsync`-persisted durable prefix (`durable-lsn`), client
acknowledgement watermark (`acked-lsn`), segment rotation (`segment-id`),
clean power-loss crashes (`wal-step-crash-clean`), mid-write torn-sector
crashes (`wal-step-crash-torn-sector`), and crash recovery (`wal-step-recover`).

Exhaustively model-checked at compile time (`max_states = 65536`,
`capped: false`, `0 violations` under `CINCH_MODEL_FAIL_ON_CAPPED=1`):
  * `walDurabilityAndSafety` (`always`):
      - **Durability**: every acknowledged LSN survives any `crash_clean` or
        `crash_torn_sector` + `recover` (`acked-lsn <= durable-lsn`).
      - **Contiguous Prefix**: `durable-lsn <= written-lsn <= appended-lsn`
        and zero gaps after recovery (`not gap-detected`).
      - **Torn-Tail Safety**: a torn un-fsynced sector is discarded cleanly on
        recovery without ever corrupting any earlier acknowledged LSN
        (`not torn-corrupted-acked`, `not torn-tail` while `WalRunning`).
  * `walDeadlockFree` (`deadlock_free`): every reachable state has at least
    one enabled transition.
  * `stagedEventuallyResolves` & `crashedEventuallyRecovers` (`leads_to`):
    under weak fairness, staged appends eventually commit durably or cleanly
    recover after crash, and any crashed node always recovers cleanly.
  * `refines WalMachine AbstractDurableLog` (with strictly decreasing
    `measure = wal-stutter-measure`): checked stuttering simulation proving
    volatile cache staging, client ack lag, and segment rotation refine a
    pure abstract durable log without infinite stuttering.

</details>

<details class="doc-synopsis"><summary>Synopsis (22 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AbsWalState">AbsWalState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsWalState</strong></code></li><li><a class="syn-name" href="#t-ModelState">ModelState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code></li><li><a class="syn-name" href="#t-Phase">Phase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phase</strong></code></li><li><a class="syn-name" href="#v-abs-wal-append">abs-wal-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-wal-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code></li><li><a class="syn-name" href="#v-abs-wal-commit">abs-wal-commit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-wal-commit</strong>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 3) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code></li><li><a class="syn-name" href="#v-abs-wal-crash">abs-wal-crash</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-wal-crash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code></li><li><a class="syn-name" href="#v-abs-wal-init">abs-wal-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-wal-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code></li><li><a class="syn-name" href="#v-abs-wal-recover">abs-wal-recover</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs-wal-recover</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code></li><li><a class="syn-name" href="#v-is-crashed">is-crashed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-crashed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-running">is-running</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-running</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-model-init">model-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-model-invariants">model-invariants</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">model-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-ack">step-ack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-append">step-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-crash-clean">step-crash-clean</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-crash-clean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-crash-torn-sector">step-crash-torn-sector</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-crash-torn-sector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-fsync">step-fsync</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-fsync</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-recover">step-recover</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-recover</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-rotate">step-rotate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-rotate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-step-write-cache">step-write-cache</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-write-cache</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li><li><a class="syn-name" href="#v-stutter-measure">stutter-measure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stutter-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-view">view</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AbsWalState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AbsWalState</strong></code><span class="doc-sig-links"><a href="#t-AbsWalState" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L290" title="View source at line 290">Source</a></span></div>
<div class="doc-body">

Pure abstract durable log state without volatile disk cache, ack lag,
torn-tail sectors, or segment rotation details.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AbsWalState"><code><strong class="tok-constructor">AbsWalState</strong>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">abs-durable</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code><div class="doc-child-prose">Durably committed log length (0..3).</div></li><li><code><span class="tok-variable">abs-staged</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code><div class="doc-child-prose">Highest staged log length (abs-durable..3).</div></li><li><code><span class="tok-variable">abs-online</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Whether the log service is currently online (True) or recovering (False).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ModelState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ModelState</strong></code><span class="doc-sig-links"><a href="#t-ModelState" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Finite concrete state of M10 `WalMachine` (`MAX_LSN = 3`, segments `0..1`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ModelState"><code><strong class="tok-constructor">ModelState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 } <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a></code><div class="doc-child-prose">Running vs.</div></li><li><code><span class="tok-variable">acked-lsn</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code><div class="doc-child-prose">Highest LSN acknowledged to clients (only advances &lt;= durable-lsn).</div></li><li><code><span class="tok-variable">durable-lsn</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code><div class="doc-child-prose">Highest contiguous valid LSN persisted via fsync on disk.</div></li><li><code><span class="tok-variable">written-lsn</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code><div class="doc-child-prose">Highest LSN written to disk volatile cache via 4 KiB pwrite (un-fsynced).</div></li><li><code><span class="tok-variable">appended-lsn</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 3 }</code><div class="doc-child-prose">Highest LSN staged in RAM batch buffer.</div></li><li><code><span class="tok-variable">segment-id</span>: { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 1 }</code><div class="doc-child-prose">Active WAL segment (0 initial, 1 after rotation).</div></li><li><code><span class="tok-variable">torn-tail</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">True iff disk currently holds a torn un-fsynced tail sector past durable-lsn.</div></li><li><code><span class="tok-variable">gap-detected</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Ghost monitor: True if recovery ever observed an LSN gap or lost an acked LSN.</div></li><li><code><span class="tok-variable">torn-corrupted-acked</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Ghost monitor: True if a torn tail sector ever corrupted an earlier acked LSN.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Phase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Phase</strong></code><span class="doc-sig-links"><a href="#t-Phase" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

Operational phase of the WAL node (`WalRunning` or `WalCrashed`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Running"><code><strong class="tok-constructor">Running</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a></code><div class="doc-child-prose">Normal operation accepting appends, group commits, rotations, or crashes.</div></li><li id="k-Crashed"><code><strong class="tok-constructor">Crashed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a></code><div class="doc-child-prose">Power lost; volatile RAM &amp; write cache wiped, awaiting wal-step-recover.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs-wal-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-wal-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code><span class="doc-sig-links"><a href="#v-abs-wal-append" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L307" title="View source at line 307">Source</a></span></div>
<div class="doc-body">

Abstract append: stage one record (`abs-staged + 1`).

</div>
</article>

<article class="doc-entry" id="v-abs-wal-commit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-wal-commit</strong>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 1) 3) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code><span class="doc-sig-links"><a href="#v-abs-wal-commit" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

Abstract group commit: durably commit any contiguous prefix `k` in
`(abs-durable .. abs-staged]`.

</div>
</article>

<article class="doc-entry" id="v-abs-wal-crash">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-wal-crash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code><span class="doc-sig-links"><a href="#v-abs-wal-crash" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L324" title="View source at line 324">Source</a></span></div>
<div class="doc-body">

Abstract crash: take the log offline and drop all uncommitted staged
records while preserving `abs-durable`.

</div>
</article>

<article class="doc-entry" id="v-abs-wal-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-wal-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code><span class="doc-sig-links"><a href="#v-abs-wal-init" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L299" title="View source at line 299">Source</a></span></div>
<div class="doc-body">

Initial empty online `AbstractDurableLog`.

</div>
</article>

<article class="doc-entry" id="v-abs-wal-recover">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs-wal-recover</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code><span class="doc-sig-links"><a href="#v-abs-wal-recover" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L331" title="View source at line 331">Source</a></span></div>
<div class="doc-body">

Abstract recovery: restore online operation at the exact durable prefix.

</div>
</article>

<article class="doc-entry" id="v-is-crashed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-crashed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-crashed" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

True when the WAL node is in `WalCrashed`.

</div>
</article>

<article class="doc-entry" id="v-is-running">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-running</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-Phase" title="store/wal/spec.Phase">Phase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-running" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

True when the WAL node is in `WalRunning`.

</div>
</article>

<article class="doc-entry" id="v-model-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-model-init" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Initial empty WAL state: running on segment `0`, all LSNs `0`, no torn tail.

</div>
</article>

<article class="doc-entry" id="v-model-invariants">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">model-invariants</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-model-invariants" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L276" title="View source at line 276">Source</a></span></div>
<div class="doc-body">

Complete M10 durability, contiguous-prefix, and torn-tail safety invariant:
  1. **Durability**: `acked-lsn <= durable-lsn` in EVERY reachable state
     (including during and after clean crashes and torn-sector crashes).
  2. **Contiguous Prefix**: `durable-lsn <= written-lsn <= appended-lsn <= 3`,
     and `not gap-detected`.
  3. **Torn-Tail Safety**: `not torn-corrupted-acked`, and whenever
     `WalRunning`, no torn tail remains active (`not torn-tail`).
  4. **Crash Wipe Consistency**: in `WalCrashed`, volatile RAM and write
     cache match `durable-lsn` (`written-lsn == durable-lsn` and
     `appended-lsn == durable-lsn`).

</div>
</article>

<article class="doc-entry" id="v-step-ack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-ack" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Acknowledge committed LSNs to clients (`acked-lsn := durable-lsn`).
Strictly gated on `acked-lsn < durable-lsn` so clients NEVER receive an ACK
prior to `fsync` completion.

</div>
</article>

<article class="doc-entry" id="v-step-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-append" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Stage a new WAL record in the 4 KiB-aligned RAM group-commit batch buffer
(`appended-lsn + 1`). Does not yet touch disk or advance `durable-lsn`.

</div>
</article>

<article class="doc-entry" id="v-step-crash-clean">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-crash-clean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-crash-clean" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L203" title="View source at line 203">Source</a></span></div>
<div class="doc-body">

Clean power-loss crash (`crash_clean`): wipes volatile RAM batch buffer
and un-fsynced disk write cache (`appended-lsn := durable-lsn`,
`written-lsn := durable-lsn`), preserving `durable-lsn` and `acked-lsn`.

</div>
</article>

<article class="doc-entry" id="v-step-crash-torn-sector">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-crash-torn-sector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-crash-torn-sector" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

Adversarial torn-sector power-loss crash (`crash_torn_sector`): when an
un-fsynced write is in disk volatile cache (`written-lsn > durable-lsn`),
power fails mid-sector, leaving a torn 512B/4 KiB tail block past
`durable-lsn` (`torn-tail = True`) while all earlier immutable `fsync`ed
blocks (`<= durable-lsn`) remain untouched.

</div>
</article>

<article class="doc-entry" id="v-step-fsync">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-fsync</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-fsync" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Issue `fsync`/`fdatasync`, atomically promoting all written blocks in
volatile disk cache to durable storage (`durable-lsn := written-lsn`).

</div>
</article>

<article class="doc-entry" id="v-step-recover">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-recover</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-recover" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

Crash recovery (`recover`): sequentially validates segment headers and
hash-chained CRC32C 4 KiB blocks, cleanly discards any `torn-tail` sector
(`torn-tail := False`), verifies zero LSN gaps and full preservation of all
acknowledged LSNs, and returns to `WalRunning`.

</div>
</article>

<article class="doc-entry" id="v-step-rotate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-rotate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-rotate" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Rotate WAL from segment `0` to segment `1` once `durable-lsn >= 2` and no
uncommitted writes are pending, chaining `(durable-lsn + 1, durable-crc)`.

</div>
</article>

<article class="doc-entry" id="v-step-write-cache">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-write-cache</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a></code><span class="doc-sig-links"><a href="#v-step-write-cache" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Issue ONE 4 KiB-aligned `pwrite` of the staged batch into disk's volatile
write cache (`written-lsn := appended-lsn`). Still un-fsynced!

</div>
</article>

<article class="doc-entry" id="v-stutter-measure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stutter-measure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-stutter-measure" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

Strictly decreasing stuttering measure for concrete internal steps that
leave `wal-view` unchanged:
  * `wal-step-write-cache`: strictly decreases `appended-lsn - written-lsn`
  * `wal-step-ack`: strictly decreases `durable-lsn - acked-lsn`
  * `wal-step-rotate`: strictly decreases `1 - segment-id`

</div>
</article>

<article class="doc-entry" id="v-view">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">view</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-ModelState" title="store/wal/spec.ModelState">ModelState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/spec/#t-AbsWalState" title="store/wal/spec.AbsWalState">AbsWalState</a></code><span class="doc-sig-links"><a href="#v-view" title="Permalink">#</a><a href="/packages/stdlib/store/wal/spec/source/#L346" title="View source at line 346">Source</a></span></div>
<div class="doc-body">

Abstraction projection mapping concrete `WalModelState` onto `AbsWalState`.

</div>
</article>
