# engine/timer

O(1) 4-level hierarchical hashed timer wheel (`Wheel`) and cached 1-second RFC 9110 HTTP `Date:` formatter (`CoarseClockCache`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/timer</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/timer/source/">View source</a><a href="/packages/search/?q=%2Bengine/timer">Search module</a><a href="/reference-sources/engine/timer.cinch" download="timer.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/core](../data/core.md), [data/machine](../data/machine.md), [data/option](../data/option.md), [data/string](../data/string.md), [engine/types](types.md), [prim/atomic](../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

O(1) 4-level hierarchical hashed timer wheel (`TimerWheel`) and cached
1-second RFC 9110 HTTP `Date:` formatter (`CoarseClockCache`).

Memory & allocation contract:
  * Both `TimerWheel` and `CoarseClockCache` are 16-byte `#[repr(C, value)]`
    POD handles backed by page-aligned DMA slabs (`engine-dma-alloc`).
  * Zero heap allocations and zero atomic RC traffic in steady state across
    `timer-wheel-schedule`, `timer-wheel-cancel`, `timer-wheel-reschedule`,
    `timer-wheel-advance`, `timer-wheel-next-deadline-raw`, and
    `coarse-date-refresh`.

Wheel geometry (XOR hierarchical indexing):
  * 4 levels x 256 buckets = 1024 wheel buckets + 1 overflow bucket:
    - L0: 256 x 1 ms      = 256 ms
    - L1: 256 x 256 ms    = 65.536 s
    - L2: 256 x 65.536 s  = 4.66 h
    - L3: 256 x 4.66 h    = 49.7 d
    - Overflow: deadlines beyond the current 2^32 ms epoch
  * Intrusive doubly-linked 32-byte timer nodes + intrusive freelist +
    4x4 `U64` occupancy bitmaps for O(1) `trailing-zeros-u64` next-deadline
    lookup and empty-span skipping during `timer-wheel-advance`.
  * Stale-proof `GenHandle`s (`(gen << 32) | idx`, with `gen /= 0`) reject
    double-cancel, stale-cancel, and stale-reschedule in O(1).

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CoarseClockCache">CoarseClockCache</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CoarseClockCache</strong></code></li><li><a class="syn-name" href="#t-Wheel">Wheel</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Wheel</strong></code></li><li><a class="syn-name" href="#v-coarse-clock-destroy">coarse-clock-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-clock-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-coarse-clock-new">coarse-clock-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-clock-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a></code></li><li><a class="syn-name" href="#v-coarse-date-addr">coarse-date-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-date-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-coarse-date-byte">coarse-date-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-date-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-coarse-date-last-sec">coarse-date-last-sec</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-date-last-sec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-coarse-date-len">coarse-date-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-date-len</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-coarse-date-refresh">coarse-date-refresh</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-date-refresh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-coarse-date-to-string">coarse-date-to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">coarse-date-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-wheel-active-count">wheel-active-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-active-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-wheel-advance">wheel-advance</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-advance</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-wheel-cancel">wheel-cancel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-wheel-capacity">wheel-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-wheel-destroy">wheel-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-wheel-new">wheel-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a></code></li><li><a class="syn-name" href="#v-wheel-next-deadline-ms">wheel-next-deadline-ms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-next-deadline-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wheel-next-deadline-raw">wheel-next-deadline-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-next-deadline-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wheel-now-ms">wheel-now-ms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-now-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wheel-reschedule">wheel-reschedule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-reschedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code></li><li><a class="syn-name" href="#v-wheel-schedule">wheel-schedule</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wheel-schedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CoarseClockCache">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CoarseClockCache</strong></code><span class="doc-sig-links"><a href="#t-CoarseClockCache" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Handle to a DMA-backed 1-second RFC 9110 HTTP Date cache.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CoarseClockCache"><code><strong class="tok-constructor">CoarseClockCache</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Wheel">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Wheel</strong></code><span class="doc-sig-links"><a href="#t-Wheel" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Handle to a DMA-backed 4-level hierarchical hashed timer wheel.
Allocated once in `timer-wheel-new`; all steady-state operations mutate
the backing DMA slab in place with zero heap allocations and zero atomic RC.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Wheel"><code><strong class="tok-constructor">Wheel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-coarse-clock-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-clock-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-coarse-clock-destroy" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L645" title="View source at line 645">Source</a></span></div>
<div class="doc-body">

Free the DMA slab owned by `cache`.

</div>
</article>

<article class="doc-entry" id="v-coarse-clock-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-clock-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a></code><span class="doc-sig-links"><a href="#v-coarse-clock-new" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L634" title="View source at line 634">Source</a></span></div>
<div class="doc-body">

Allocate a DMA-backed `CoarseClockCache`.

</div>
</article>

<article class="doc-entry" id="v-coarse-date-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-date-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-coarse-date-addr" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L655" title="View source at line 655">Source</a></span></div>
<div class="doc-body">

Raw address of the 29-byte RFC 9110 IMF-fixdate buffer in DMA memory.

</div>
</article>

<article class="doc-entry" id="v-coarse-date-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-date-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-coarse-date-byte" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L668" title="View source at line 668">Source</a></span></div>
<div class="doc-body">

Read byte `idx` (`0..28`) from the cached 29-byte RFC 9110 date buffer.

</div>
</article>

<article class="doc-entry" id="v-coarse-date-last-sec">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-date-last-sec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-coarse-date-last-sec" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L664" title="View source at line 664">Source</a></span></div>
<div class="doc-body">

Return the cached Unix timestamp in seconds.

</div>
</article>

<article class="doc-entry" id="v-coarse-date-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-date-len</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-coarse-date-len" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L660" title="View source at line 660">Source</a></span></div>
<div class="doc-body">

Fixed length (29 bytes) of an RFC 9110 IMF-fixdate header value.

</div>
</article>

<article class="doc-entry" id="v-coarse-date-refresh">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-date-refresh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-coarse-date-refresh" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L772" title="View source at line 772">Source</a></span></div>
<div class="doc-body">

Refresh the cached 29-byte RFC 9110 `Date:` value if and only if
`unix-sec /= last-sec` (or on initial call). Returns `True` when reformatted
and `False` immediately in 1 compare on a same-second cache hit. Zero-alloc.

</div>
</article>

<article class="doc-entry" id="v-coarse-date-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">coarse-date-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-coarse-date-to-string" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L802" title="View source at line 802">Source</a></span></div>
<div class="doc-body">

Copy the cached 29-byte RFC 9110 IMF-fixdate into a `String` (helper for
diagnostics and tests; steady-state HTTP writers read `coarse-date-addr`).

</div>
</article>

<article class="doc-entry" id="v-wheel-active-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-active-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-wheel-active-count" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

Return the number of currently active (scheduled, uncancelled, unfired) timers.

</div>
</article>

<article class="doc-entry" id="v-wheel-advance">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-advance</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-wheel-advance" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L610" title="View source at line 610">Source</a></span></div>
<div class="doc-body">

Advance the timer wheel to `target-now-ms`, cascading higher levels cleanly
and invoking `cb` for every expired timer in deadline + FIFO order.
Returns the number of expired timers fired. If `target-now-ms < now-ms`,
returns `0` without moving the wheel backward.

</div>
</article>

<article class="doc-entry" id="v-wheel-cancel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-cancel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-wheel-cancel" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L441" title="View source at line 441">Source</a></span></div>
<div class="doc-body">

O(1) cancel an active timer handle, unlinking it and bumping its slot generation.
Returns `False` for null, out-of-range, already-fired, or already-cancelled handles.

</div>
</article>

<article class="doc-entry" id="v-wheel-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-wheel-capacity" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L411" title="View source at line 411">Source</a></span></div>
<div class="doc-body">

Return the wheel's fixed timer capacity.

</div>
</article>

<article class="doc-entry" id="v-wheel-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-wheel-destroy" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Release the DMA slab owned by `tw`.

</div>
</article>

<article class="doc-entry" id="v-wheel-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a></code><span class="doc-sig-links"><a href="#v-wheel-new" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L374" title="View source at line 374">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a 4-level hierarchical timer wheel with capacity
`cap` timers starting at `start-now-ms`. Returns `None` if `cap == 0`,
`cap > 16777216`, or DMA allocation fails.

</div>
</article>

<article class="doc-entry" id="v-wheel-next-deadline-ms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-next-deadline-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wheel-next-deadline-ms" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L518" title="View source at line 518">Source</a></span></div>
<div class="doc-body">

O(1) bitmap scan returning the next wake deadline for `io_uring` / `kqueue`
reactor wait timeouts (`None` iff no active timers). Exact for L0 timers;
conservative bucket start (`now < d <= min-deadline`) for higher levels.

</div>
</article>

<article class="doc-entry" id="v-wheel-next-deadline-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-next-deadline-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wheel-next-deadline-raw" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L504" title="View source at line 504">Source</a></span></div>
<div class="doc-body">

Zero-alloc O(1) bitmap scan returning the next wake deadline in ms,
or `max-bound-u64` when the wheel is empty.

</div>
</article>

<article class="doc-entry" id="v-wheel-now-ms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-now-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wheel-now-ms" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L407" title="View source at line 407">Source</a></span></div>
<div class="doc-body">

Return the wheel's current monotonic time in milliseconds.

</div>
</article>

<article class="doc-entry" id="v-wheel-reschedule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-reschedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code><span class="doc-sig-links"><a href="#v-wheel-reschedule" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L473" title="View source at line 473">Source</a></span></div>
<div class="doc-body">

O(1) reschedule an active timer in place (e.g. HTTP keep-alive refresh)
without touching the freelist. Bumps slot generation so the old handle becomes
stale and returns the refreshed `GenHandle` (or `gen-handle-null ()` if stale).

</div>
</article>

<article class="doc-entry" id="v-wheel-schedule">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wheel-schedule</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-GenHandle" title="engine/types.GenHandle">GenHandle</a></code><span class="doc-sig-links"><a href="#v-wheel-schedule" title="Permalink">#</a><a href="/packages/stdlib/engine/timer/source/#L420" title="View source at line 420">Source</a></span></div>
<div class="doc-body">

O(1) schedule a timer to fire at `deadline-ms` with payload `tok`.
Returns a stale-proof `GenHandle`, or `gen-handle-null ()` if the wheel is full.

</div>
</article>
