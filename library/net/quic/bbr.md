# net/quic/bbr

Zero-allocation **BBRv2** (`State`) and **CUBIC** (RFC 9438 + HyStart++, `CubicState`) QUIC congestion controllers.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/quic/bbr</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/quic/bbr/source/">View source</a><a href="/packages/search/?q=%2Bnet/quic/bbr">Search module</a><a href="/reference-sources/net/quic/bbr.cinch" download="bbr.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [data/wide](../../data/wide.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation **BBRv2** (`BbrState`) and **CUBIC** (RFC 9438 + HyStart++,
`CubicState`) QUIC congestion controllers.

Memory & performance contract:
  * Both `BbrState` and `CubicState` are 8-byte `#[repr(C, value)]` POD
    handles backed by a single 4 KiB page-aligned DMA slab (`bbr-new` /
    `cubic-new`), or initialized in-place inside a caller-owned slab
    (`bbr-init-at` / `cubic-init-at`).
  * Every steady-state congestion-control callback (`bbr-on-ack`,
    `bbr-on-ecn`, `bbr-on-persistent-congestion`, `cubic-on-ack`,
    `cubic-on-loss`, `cubic-on-persistent-congestion`, and all query
    functions) is `#[no-alloc]` with exact `U128` fixed-point arithmetic
    (zero heap allocations, zero RC traffic, zero floating-point drift).

BBRv2 model highlights:
  * Full 7-mode state machine: `BbrStartup`, `BbrDrain`, `BbrProbeBwDown`,
    `BbrProbeBwCruise`, `BbrProbeBwRefill`, `BbrProbeBwUp`, `BbrProbeRtt`.
  * Exact 10-round windowed `max_bw` filter + 10-second `min_rtt` filter.
  * Explicit model bounds `bdp = max_bw * min_rtt`, `inflight_hi`,
    `inflight_lo`, `bw_hi`, `bw_lo`.
  * Exact fixed-point gains (scale 256): Startup `2.77x`/`2.0x`, Drain
    `0.35x`, ProbeBW `1.25x`/`0.75x`/`1.0x`, ProbeRTT `4 * MSS`.
  * 2% loss-rate threshold (ignoring random non-congestion loss < 2% to keep
    high link utilization) and `0.7` (`beta`) ECN/congestion backoff.

</details>

<details class="doc-synopsis"><summary>Synopsis (57 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CubicState">CubicState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CubicState</strong></code></li><li><a class="syn-name" href="#t-Mode">Mode</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Mode</strong></code></li><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#v-bdp">bdp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bdp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bw-hi">bw-hi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bw-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bw-lo">bw-lo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bw-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cubic-cwnd">cubic-cwnd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-cwnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cubic-destroy">cubic-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-cubic-icbrt-u64">cubic-icbrt-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-icbrt-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cubic-in-hystart-css">cubic-in-hystart-css</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-in-hystart-css</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cubic-init-at">cubic-init-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-init-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a></code></li><li><a class="syn-name" href="#v-cubic-new">cubic-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a></code></li><li><a class="syn-name" href="#v-cubic-on-ack">cubic-on-ack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-on-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-cubic-on-loss">cubic-on-loss</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-on-loss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-cubic-on-persistent-congestion">cubic-on-persistent-congestion</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-on-persistent-congestion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-cubic-pacing-rate">cubic-pacing-rate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-pacing-rate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cubic-ssthresh">cubic-ssthresh</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-ssthresh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cubic-w-max">cubic-w-max</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cubic-w-max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cwnd">cwnd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cwnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cwnd-gain">cwnd-gain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cwnd-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-cwnd-raw">cwnd-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cwnd-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-drain-pacing-gain">drain-pacing-gain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">drain-pacing-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-filled-pipe">filled-pipe</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">filled-pipe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-gain-unit">gain-unit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gain-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-inflight-hi">inflight-hi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">inflight-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-inflight-lo">inflight-lo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">inflight-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-init-at">init-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a></code></li><li><a class="syn-name" href="#v-max-bw">max-bw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-bw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-min-rtt-filter-ns">min-rtt-filter-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">min-rtt-filter-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-min-rtt-ns">min-rtt-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">min-rtt-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-mode">mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li><a class="syn-name" href="#v-mode-drain">mode-drain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-drain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-from-u8">mode-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li><a class="syn-name" href="#v-mode-probe-bw-cruise">mode-probe-bw-cruise</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-cruise</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-probe-bw-down">mode-probe-bw-down</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-probe-bw-refill">mode-probe-bw-refill</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-refill</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-probe-bw-up">mode-probe-bw-up</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-up</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-probe-rtt">mode-probe-rtt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-probe-rtt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-startup">mode-startup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-startup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-to-u8">mode-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mode-u8">mode-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a></code></li><li><a class="syn-name" href="#v-on-ack">on-ack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-on-ack-raw">on-ack-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-ack-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-on-ecn">on-ecn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-ecn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-on-persistent-congestion">on-persistent-congestion</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-persistent-congestion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-on-persistent-congestion-raw">on-persistent-congestion-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-persistent-congestion-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-pacing-gain">pacing-gain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pacing-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pacing-rate">pacing-rate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pacing-rate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-pacing-rate-raw">pacing-rate-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pacing-rate-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-probe-down-gain">probe-down-gain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">probe-down-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-probe-rtt-duration-ns">probe-rtt-duration-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">probe-rtt-duration-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-probe-up-gain">probe-up-gain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">probe-up-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-round-count">round-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">round-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-startup-cwnd-gain">startup-cwnd-gain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">startup-cwnd-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-startup-pacing-gain">startup-pacing-gain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">startup-pacing-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CubicState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CubicState</strong></code><span class="doc-sig-links"><a href="#t-CubicState" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L954" title="View source at line 954">Source</a></span></div>
<div class="doc-body">

Handle to a zero-allocation RFC 9438 CUBIC + HyStart++ controller (8B POD).

Layout in DMA slab:
  +0   cwnd                  :: U64  (bytes)
  +8   ssthresh              :: U64  (bytes)
  +16  w-max                 :: U64  (bytes)
  +24  w-last-max            :: U64  (bytes, fast convergence)
  +32  w-est                 :: U64  (bytes, TCP-friendly Reno estimate)
  +40  epoch-start-ns        :: U64  (0 = not in CA epoch)
  +48  k-ms                  :: U64  (inflection point K in milliseconds)
  +56  recovery-start-ns     :: U64  (RFC 9002 §7.3.2 recovery epoch)
  +64  pacing-rate           :: U64  (bytes/sec)
  +72  hy-last-min-rtt       :: U64  (HyStart++ previous round min RTT)
  +80  hy-curr-min-rtt       :: U64  (HyStart++ current round min RTT)
  +88  hy-css-baseline-rtt   :: U64  (HyStart++ CSS baseline min RTT)
  +96  hy-round-end-pn       :: U64
  +104 mss                   :: U32
  +108 hy-sample-cnt         :: U32
  +112 hy-css-rounds         :: U32
  +116 hy-in-css             :: U8
  +117 owns-slab             :: U8

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CubicState"><code><strong class="tok-constructor">CubicState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">cubic-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Mode">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Mode</strong></code><span class="doc-sig-links"><a href="#t-Mode" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Startup"><code><strong class="tok-constructor">Startup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li id="k-Drain"><code><strong class="tok-constructor">Drain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li id="k-ProbeBwDown"><code><strong class="tok-constructor">ProbeBwDown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li id="k-ProbeBwCruise"><code><strong class="tok-constructor">ProbeBwCruise</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li id="k-ProbeBwRefill"><code><strong class="tok-constructor">ProbeBwRefill</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li id="k-ProbeBwUp"><code><strong class="tok-constructor">ProbeBwUp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li><li id="k-ProbeRtt"><code><strong class="tok-constructor">ProbeRtt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Handle to a zero-allocation BBRv2 congestion controller (8-byte POD).

Layout in DMA slab:
  +0   cwnd                  :: U64
  +8   pacing-rate           :: U64  (bytes/sec)
  +16  max-bw                :: U64  (bytes/sec, 10-round windowed max)
  +24  bw-hi                 :: U64  (max_u64 = unset)
  +32  bw-lo                 :: U64  (max_u64 = unset)
  +40  min-rtt-ns            :: U64  (max_u64 = unset)
  +48  min-rtt-stamp-ns      :: U64
  +56  bdp                   :: U64
  +64  inflight-hi           :: U64  (max_u64 = unset)
  +72  inflight-lo           :: U64  (max_u64 = unset)
  +80  pacing-gain           :: U64  (scale 256)
  +88  cwnd-gain             :: U64  (scale 256)
  +96  round-count           :: U64
  +104 next-round-delivered  :: U64
  +112 full-bw               :: U64
  +120 cycle-stamp-ns        :: U64
  +128 probe-rtt-done-ns     :: U64
  +136 round-deliv-start     :: U64
  +144 round-lost-bytes      :: U64
  +152 round-ecn-bytes       :: U64
  +160 bw-latest             :: U64
  +168 inflight-latest       :: U64
  +176 cycle-start-round     :: U64
  +184 probe-up-cnt          :: U64
  +192 probe-up-acks         :: U64
  +200 mss                   :: U32
  +204 full-bw-cnt           :: U32
  +208 mode                  :: U8
  +209 filled-pipe           :: U8
  +210 probe-rtt-round-done  :: U8
  +211 has-min-rtt           :: U8
  +212 owns-slab             :: U8
  +213 loss-in-round-events  :: U8
  +216 startup-loss-rounds   :: U32
  +256 bw-win-val[10]        :: [U64; 10] (256..335)
  +336 bw-win-round[10]      :: [U64; 10] (336..415)
  +416 bw-win-valid[10]      :: [U8; 10]  (416..425)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-State"><code><strong class="tok-constructor">State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">bbr-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-bdp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bdp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bdp" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L436" title="View source at line 436">Source</a></span></div>
</article>

<article class="doc-entry" id="v-bw-hi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bw-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bw-hi" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L445" title="View source at line 445">Source</a></span></div>
</article>

<article class="doc-entry" id="v-bw-lo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bw-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bw-lo" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L448" title="View source at line 448">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-cwnd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-cwnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cubic-cwnd" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1040" title="View source at line 1040">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-cubic-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1029" title="View source at line 1029">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-icbrt-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-icbrt-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cubic-icbrt-u64" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L928" title="View source at line 928">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-in-hystart-css">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-in-hystart-css</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cubic-in-hystart-css" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1052" title="View source at line 1052">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-init-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-init-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a></code><span class="doc-sig-links"><a href="#v-cubic-init-at" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1019" title="View source at line 1019">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a></code><span class="doc-sig-links"><a href="#v-cubic-new" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1022" title="View source at line 1022">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-on-ack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-on-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-cubic-on-ack" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1086" title="View source at line 1086">Source</a></span></div>
<div class="doc-body">

RFC 9438 CUBIC + RFC 9406 HyStart++ ACK handler (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-cubic-on-loss">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-on-loss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-cubic-on-loss" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1201" title="View source at line 1201">Source</a></span></div>
<div class="doc-body">

RFC 9438 CUBIC loss handler (`beta = 0.7`, fast convergence, one reduction
per recovery epoch per RFC 9002 §7.3.2).

</div>
</article>

<article class="doc-entry" id="v-cubic-on-persistent-congestion">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-on-persistent-congestion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-cubic-on-persistent-congestion" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1228" title="View source at line 1228">Source</a></span></div>
<div class="doc-body">

RFC 9002 Section 7.6.2 persistent congestion reset for CUBIC (`2 * MSS`).

</div>
</article>

<article class="doc-entry" id="v-cubic-pacing-rate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-pacing-rate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cubic-pacing-rate" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1049" title="View source at line 1049">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-ssthresh">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-ssthresh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cubic-ssthresh" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1043" title="View source at line 1043">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cubic-w-max">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cubic-w-max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-CubicState" title="net/quic/bbr.CubicState">CubicState</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cubic-w-max" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L1046" title="View source at line 1046">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cwnd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cwnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cwnd" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L421" title="View source at line 421">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cwnd-gain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cwnd-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cwnd-gain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L454" title="View source at line 454">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cwnd-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cwnd-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-cwnd-raw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L418" title="View source at line 418">Source</a></span></div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Destroy a `BbrState` allocated by `bbr-new`.

</div>
</article>

<article class="doc-entry" id="v-drain-pacing-gain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">drain-pacing-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-drain-pacing-gain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L182" title="View source at line 182">Source</a></span></div>
<div class="doc-body">

Drain pacing gain: 0.35x (90 / 256 ~= 0.3516x).

</div>
</article>

<article class="doc-entry" id="v-filled-pipe">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">filled-pipe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-filled-pipe" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L460" title="View source at line 460">Source</a></span></div>
</article>

<article class="doc-entry" id="v-gain-unit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gain-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-gain-unit" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Fixed-point gain scale: 256 = 1.0x.

</div>
</article>

<article class="doc-entry" id="v-inflight-hi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">inflight-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-inflight-hi" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L439" title="View source at line 439">Source</a></span></div>
</article>

<article class="doc-entry" id="v-inflight-lo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">inflight-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-inflight-lo" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L442" title="View source at line 442">Source</a></span></div>
</article>

<article class="doc-entry" id="v-init-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a></code><span class="doc-sig-links"><a href="#v-init-at" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L385" title="View source at line 385">Source</a></span></div>
<div class="doc-body">

Initialize a `BbrState` in-place at caller-owned 512-byte DMA address `addr`.

</div>
</article>

<article class="doc-entry" id="v-max-bw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-bw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-max-bw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L430" title="View source at line 430">Source</a></span></div>
</article>

<article class="doc-entry" id="v-min-rtt-filter-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">min-rtt-filter-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-min-rtt-filter-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L198" title="View source at line 198">Source</a></span></div>
<div class="doc-body">

min_rtt filter expiry window: 10 seconds.

</div>
</article>

<article class="doc-entry" id="v-min-rtt-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">min-rtt-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-min-rtt-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L433" title="View source at line 433">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code><span class="doc-sig-links"><a href="#v-mode" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L415" title="View source at line 415">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-drain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-drain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-drain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L135" title="View source at line 135">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a></code><span class="doc-sig-links"><a href="#v-mode-from-u8" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L159" title="View source at line 159">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-probe-bw-cruise">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-cruise</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-probe-bw-cruise" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L139" title="View source at line 139">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-probe-bw-down">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-probe-bw-down" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L137" title="View source at line 137">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-probe-bw-refill">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-refill</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-probe-bw-refill" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L141" title="View source at line 141">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-probe-bw-up">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-probe-bw-up</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-probe-bw-up" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L143" title="View source at line 143">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-probe-rtt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-probe-rtt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-probe-rtt" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L145" title="View source at line 145">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-startup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-startup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-startup" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L133" title="View source at line 133">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-Mode" title="net/quic/bbr.Mode">Mode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-to-u8" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L149" title="View source at line 149">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mode-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mode-u8" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L412" title="View source at line 412">Source</a></span></div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L389" title="View source at line 389">Source</a></span></div>
<div class="doc-body">

Allocate a new DMA-backed `BbrState` (`mss` in bytes, e.g. `1200`).

</div>
</article>

<article class="doc-entry" id="v-on-ack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-on-ack" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L906" title="View source at line 906">Source</a></span></div>
<div class="doc-body">

Main BBRv2 ACK + Loss feedback entry point (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-on-ack-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-ack-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-on-ack-raw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L675" title="View source at line 675">Source</a></span></div>
<div class="doc-body">

Main BBRv2 ACK + Loss feedback entry point (`#[no-alloc]`, raw DMA base).

</div>
</article>

<article class="doc-entry" id="v-on-ecn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-ecn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-on-ecn" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L642" title="View source at line 642">Source</a></span></div>
<div class="doc-body">

Handle ECN CE congestion signal (`ecn-ce-bytes` marked in flight) per
BBRv2 beta = 0.7 backoff.

</div>
</article>

<article class="doc-entry" id="v-on-persistent-congestion">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-persistent-congestion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-on-persistent-congestion" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L670" title="View source at line 670">Source</a></span></div>
</article>

<article class="doc-entry" id="v-on-persistent-congestion-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-persistent-congestion-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-on-persistent-congestion-raw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L655" title="View source at line 655">Source</a></span></div>
<div class="doc-body">

Handle RFC 9002 persistent congestion by collapsing cwnd to `4 * MSS`
and restarting bandwidth discovery cleanly.

</div>
</article>

<article class="doc-entry" id="v-pacing-gain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pacing-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pacing-gain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L451" title="View source at line 451">Source</a></span></div>
</article>

<article class="doc-entry" id="v-pacing-rate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pacing-rate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pacing-rate" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L427" title="View source at line 427">Source</a></span></div>
</article>

<article class="doc-entry" id="v-pacing-rate-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pacing-rate-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pacing-rate-raw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L424" title="View source at line 424">Source</a></span></div>
</article>

<article class="doc-entry" id="v-probe-down-gain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">probe-down-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-probe-down-gain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

ProbeBW_DOWN pacing gain: 0.75x (192 / 256).

</div>
</article>

<article class="doc-entry" id="v-probe-rtt-duration-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">probe-rtt-duration-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-probe-rtt-duration-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

ProbeRTT dwell duration: 200 ms.

</div>
</article>

<article class="doc-entry" id="v-probe-up-gain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">probe-up-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-probe-up-gain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L186" title="View source at line 186">Source</a></span></div>
<div class="doc-body">

ProbeBW_UP pacing gain: 1.25x (320 / 256).

</div>
</article>

<article class="doc-entry" id="v-round-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">round-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/bbr/#t-State" title="net/quic/bbr.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-round-count" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L457" title="View source at line 457">Source</a></span></div>
</article>

<article class="doc-entry" id="v-startup-cwnd-gain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">startup-cwnd-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-startup-cwnd-gain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L178" title="View source at line 178">Source</a></span></div>
<div class="doc-body">

Startup & ProbeBW cwnd gain: 2.0x (512 / 256).

</div>
</article>

<article class="doc-entry" id="v-startup-pacing-gain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">startup-pacing-gain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-startup-pacing-gain" title="Permalink">#</a><a href="/packages/stdlib/net/quic/bbr/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Startup pacing gain: 2.77x (709 / 256 ~= 2.7695x).

</div>
</article>
