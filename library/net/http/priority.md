# net/http/priority

RFC 9218 Extensible Prioritization Scheme for HTTP (`StreamPriority`, `#[no-alloc]` Structured Fields `Priority` header parser, and O(1) DMA-backed 8-bucket intrusive ring `Scheduler`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/priority</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/priority/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/priority">Search module</a><a href="/reference-sources/net/http/priority.cinch" download="priority.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

RFC 9218 Extensible Prioritization Scheme for HTTP (`StreamPriority`,
`#[no-alloc]` Structured Fields `Priority` header parser, and O(1) DMA-backed
8-bucket intrusive ring `PriorityScheduler`).

Memory & performance contract:
  * `StreamPriority` is a 4-byte `#[repr(C, value)]` POD record.
  * `PriorityScheduler` is an 8-byte `#[repr(C, value)]` POD handle backed by
    a single page-aligned DMA slab (`engine-dma-alloc` / `engine-dma-free`).
  * All steady-state operations (`parse-priority-header-dma`,
    `prio-sched-enqueue`, `prio-sched-remove`, `prio-sched-reprioritize`,
    `prio-sched-next`, `prio-sched-active-count`) are `#[no-alloc]` with
    O(1) highest-urgency dispatch via a `U8` bucket bitmask + `trailing-zeros-u32`
    and intrusive doubly-linked circular rings per urgency bucket `0..7`.

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Scheduler">Scheduler</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Scheduler</strong></code></li><li><a class="syn-name" href="#t-StreamPriority">StreamPriority</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamPriority</strong></code></li><li><a class="syn-name" href="#v-parse-header-dma">parse-header-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code></li><li><a class="syn-name" href="#v-prio-sched-active-count">prio-sched-active-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-active-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-prio-sched-bucket-mask">prio-sched-bucket-mask</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-bucket-mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-prio-sched-capacity">prio-sched-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-prio-sched-destroy">prio-sched-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-prio-sched-enqueue">prio-sched-enqueue</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-enqueue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-prio-sched-new">prio-sched-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a></code></li><li><a class="syn-name" href="#v-prio-sched-next">prio-sched-next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-prio-sched-next-opt">prio-sched-next-opt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-next-opt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-prio-sched-remove">prio-sched-remove</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-remove</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-prio-sched-reprioritize">prio-sched-reprioritize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-sched-reprioritize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-prio-slot-none">prio-slot-none</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prio-slot-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-stream-priority-default">stream-priority-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-priority-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code></li><li><a class="syn-name" href="#v-stream-priority-eq">stream-priority-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-priority-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-stream-priority-is-incremental">stream-priority-is-incremental</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-priority-is-incremental</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-stream-priority-make">stream-priority-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-priority-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code></li><li><a class="syn-name" href="#v-stream-priority-make-raw">stream-priority-make-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-priority-make-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Scheduler">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Scheduler</strong></code><span class="doc-sig-links"><a href="#t-Scheduler" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Handle to a DMA-backed RFC 9218 8-urgency-bucket priority scheduler.
Allocated once in `prio-sched-new`; all steady-state operations mutate the
backing DMA slab in place with zero heap allocations and zero atomic RC.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Scheduler"><code><strong class="tok-constructor">Scheduler</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StreamPriority">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StreamPriority</strong></code><span class="doc-sig-links"><a href="#t-StreamPriority" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

RFC 9218 stream priority: `prio-urgency` in `0..7` (default `3`, `0` is
highest urgency), `prio-incremental` in `{0, 1}` (default `0`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StreamPriority"><code><strong class="tok-constructor">StreamPriority</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">urgency</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">incremental</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-parse-header-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-header-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code><span class="doc-sig-links"><a href="#v-parse-header-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

Parse an RFC 9218 `Priority` Structured Fields header value at DMA
`[addr, addr + len)` with zero heap allocations.
Defaults to `StreamPriority { prio-urgency = 3, prio-incremental = 0 }` and
ignores unknown members, parameters, and out-of-range values per RFC 9218.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-active-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-active-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-prio-sched-active-count" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L483" title="View source at line 483">Source</a></span></div>
<div class="doc-body">

Return the number of currently active (enqueued) streams in `sched`.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-bucket-mask">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-bucket-mask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-prio-sched-bucket-mask" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L499" title="View source at line 499">Source</a></span></div>
<div class="doc-body">

Return the 8-bit non-empty urgency bucket bitmask (`bit u == 1` iff bucket `u` is non-empty).

</div>
</article>

<article class="doc-entry" id="v-prio-sched-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-prio-sched-capacity" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L491" title="View source at line 491">Source</a></span></div>
<div class="doc-body">

Return the fixed stream slot capacity of `sched`.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-prio-sched-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab owned by `sched`.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-enqueue">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-enqueue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-prio-sched-enqueue" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L507" title="View source at line 507">Source</a></span></div>
<div class="doc-body">

Enqueue `stream-slot` at `prio` in O(1) (`#[no-alloc]`).
Returns `False` if `stream-slot` is out of range or already enqueued.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a></code><span class="doc-sig-links"><a href="#v-prio-sched-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L453" title="View source at line 453">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a DMA-backed RFC 9218 `PriorityScheduler` for
stream slots `0 .. max-streams - 1`. Returns `None` if `max-streams == 0`,
`max-streams > 16777216`, or DMA mapping fails.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-prio-sched-next" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L577" title="View source at line 577">Source</a></span></div>
<div class="doc-body">

O(1) highest-urgency dispatch (`#[no-alloc]`): picks the lowest urgency
bucket `u` via `trailing-zeros-u32` on the `U8` bucket bitmask and returns
its head `stream-slot` (or `prio-slot-none` when empty).
  * If `incremental == 1`, rotates the slot to the tail of bucket `u`
    (1-store round-robin: `head = next[slot]`).
  * If `incremental == 0`, keeps the slot at the head of bucket `u` (strict FIFO).

</div>
</article>

<article class="doc-entry" id="v-prio-sched-next-opt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-next-opt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-prio-sched-next-opt" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L593" title="View source at line 593">Source</a></span></div>
<div class="doc-body">

Convenience `Option U32` wrapper around `prio-sched-next`.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-remove">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-remove</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-prio-sched-remove" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L529" title="View source at line 529">Source</a></span></div>
<div class="doc-body">

Remove `stream-slot` from the scheduler in O(1) (`#[no-alloc]`).
Returns `False` if `stream-slot` is out of range or not currently enqueued.

</div>
</article>

<article class="doc-entry" id="v-prio-sched-reprioritize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-sched-reprioritize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-Scheduler" title="net/http/priority.Scheduler">Scheduler</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-prio-sched-reprioritize" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L550" title="View source at line 550">Source</a></span></div>
<div class="doc-body">

Dynamically reprioritize an active `stream-slot` to `new-prio` in O(1) (`#[no-alloc]`).
If urgency changes, unlinks from the old bucket and appends to the new bucket;
if urgency is unchanged, updates `incremental` in place.
Returns `False` if `stream-slot` is out of range or not currently enqueued.

</div>
</article>

<article class="doc-entry" id="v-prio-slot-none">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prio-slot-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-prio-slot-none" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

Sentinel stream-slot returned by `prio-sched-next` when no streams are active.

</div>
</article>

<article class="doc-entry" id="v-stream-priority-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-priority-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code><span class="doc-sig-links"><a href="#v-stream-priority-default" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

Default RFC 9218 priority (`u=3, i=?0`).

</div>
</article>

<article class="doc-entry" id="v-stream-priority-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-priority-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-stream-priority-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L105" title="View source at line 105">Source</a></span></div>
</article>

<article class="doc-entry" id="v-stream-priority-is-incremental">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-priority-is-incremental</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-stream-priority-is-incremental" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L100" title="View source at line 100">Source</a></span></div>
</article>

<article class="doc-entry" id="v-stream-priority-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-priority-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code><span class="doc-sig-links"><a href="#v-stream-priority-make" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Construct a normalized `StreamPriority` from urgency (`0..7`) and `Bool`.

</div>
</article>

<article class="doc-entry" id="v-stream-priority-make-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-priority-make-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/priority/#t-StreamPriority" title="net/http/priority.StreamPriority">StreamPriority</a></code><span class="doc-sig-links"><a href="#v-stream-priority-make-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/priority/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Construct a normalized `StreamPriority` from raw `U8` urgency (clamped to
`0..7`) and raw `U8` incremental flag (`0` or `1`).

</div>
</article>
