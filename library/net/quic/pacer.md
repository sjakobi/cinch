# net/quic/pacer

Zero-allocation token-bucket & `SO_TXTIME` (EDT) QUIC packet pacer (`State`) with `UDP_GSO` burst coalescing.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/quic/pacer</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/quic/pacer/source/">View source</a><a href="/packages/search/?q=%2Bnet/quic/pacer">Search module</a><a href="/reference-sources/net/quic/pacer.cinch" download="pacer.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/wide](../../data/wide.md), [engine/types](../../engine/types.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation token-bucket & `SO_TXTIME` (EDT) QUIC packet pacer
(`PacerState`) with `UDP_GSO` burst coalescing.

Memory & performance contract:
  * `PacerState` is a 48-byte `#[repr(C, value)]` POD record with zero heap
    allocations and zero RC traffic (`#[no-alloc]`).
  * Uses exact `U128` fixed-point token replenishment with a sub-byte
    nanosecond remainder (`pacer-frac-num`) so pacing rate matches target
    bytes/sec without rounding drift from 1 Mbps through 100+ Gbps.
  * Supports burst coalescing up to `max-burst-bytes = 10 * mtu` for
    `UDP_GSO` while clamping ahead-of-time `SO_TXTIME` release timestamps
    to `now + max-ahead-ns`.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#v-burst-budget">burst-budget</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">burst-budget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-can-send-now">can-send-now</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">can-send-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-default-burst-packets">default-burst-packets</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-burst-packets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-default-max-ahead-ns">default-max-ahead-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-max-ahead-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-init">init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code></li><li><a class="syn-name" href="#v-init-with-burst">init-with-burst</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init-with-burst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code></li><li><a class="syn-name" href="#v-max-ahead-ns">max-ahead-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-ahead-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-max-burst-bytes">max-burst-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-burst-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mtu">mtu</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mtu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-next-burst-time-ns">next-burst-time-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next-burst-time-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-next-send-time-ns">next-send-time-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next-send-time-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-on-packet-sent">on-packet-sent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-packet-sent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code></li><li><a class="syn-name" href="#v-refill">refill</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">refill</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code></li><li><a class="syn-name" href="#v-tokens-bytes">tokens-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tokens-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Zero-allocation token-bucket & `SO_TXTIME` pacer state (48-byte POD).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-State"><code><strong class="tok-constructor">State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">pacer-next-release</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">pacer-tokens</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">pacer-frac-num</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">pacer-last-update-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">pacer-max-ahead</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">pacer-mtu-val</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">pacer-max-burst</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-burst-budget">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">burst-budget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-burst-budget" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

Return the current byte burst budget available immediately at `now-ns`
(capped at `max-burst-bytes = 10 * mtu`) for `UDP_GSO` coalescing.
Returns `0` when the pacer is waiting for its next release timestamp.

</div>
</article>

<article class="doc-entry" id="v-can-send-now">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">can-send-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-can-send-now" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L225" title="View source at line 225">Source</a></span></div>
<div class="doc-body">

Return `True` if a packet/burst of `bytes` may be transmitted immediately
at `now-ns` under `pacing-rate-bps`.

</div>
</article>

<article class="doc-entry" id="v-default-burst-packets">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-burst-packets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-default-burst-packets" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Default GSO burst limit: 10 MTU packets.

</div>
</article>

<article class="doc-entry" id="v-default-max-ahead-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-max-ahead-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-default-max-ahead-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Default `SO_TXTIME` ahead-of-time clamp: 10 ms (10,000,000 ns).

</div>
</article>

<article class="doc-entry" id="v-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code><span class="doc-sig-links"><a href="#v-init" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Initialize a pacer with `mtu` (bytes), default burst `10 * mtu` for
`UDP_GSO`, and default `SO_TXTIME` ahead clamp of `10 ms` at `now-ns`.

</div>
</article>

<article class="doc-entry" id="v-init-with-burst">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init-with-burst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code><span class="doc-sig-links"><a href="#v-init-with-burst" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Initialize a pacer with explicit `mtu`, `max-burst-bytes`, `max-ahead-ns`,
and initial monotonic timestamp `now-ns`.

</div>
</article>

<article class="doc-entry" id="v-max-ahead-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-ahead-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-max-ahead-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L146" title="View source at line 146">Source</a></span></div>
</article>

<article class="doc-entry" id="v-max-burst-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-burst-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-burst-bytes" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L141" title="View source at line 141">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mtu">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mtu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mtu" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L136" title="View source at line 136">Source</a></span></div>
</article>

<article class="doc-entry" id="v-next-burst-time-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next-burst-time-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-next-burst-time-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

Compute the exact release timestamp (nanoseconds) for a burst of `nbytes`
(clamped to `[mtu, max-burst]`) under `pacing-rate-bps` (bytes/sec).

</div>
</article>

<article class="doc-entry" id="v-next-send-time-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next-send-time-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-next-send-time-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Compute the exact release timestamp (nanoseconds) for `SO_TXTIME` or a
software pacing timer at `now-ns` under `pacing-rate-bps` (bytes/sec).

Returns `now-ns` when burst tokens are available (`tokens >= mtu`), or the
earliest timestamp when a full MTU can be released, clamped to
`now-ns + pacer-max-ahead` against excessive ahead-of-time drift.

</div>
</article>

<article class="doc-entry" id="v-on-packet-sent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-packet-sent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code><span class="doc-sig-links"><a href="#v-on-packet-sent" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Debit `bytes` sent at `now-ns` under `pacing-rate-bps` (bytes/sec),
updating token balance and advancing `next-release-ns` by
`bytes * 1_000_000_000 / pacing-rate-bps` (clamped to `now-ns + max-ahead-ns`).

</div>
</article>

<article class="doc-entry" id="v-refill">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">refill</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a></code><span class="doc-sig-links"><a href="#v-refill" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Replenish byte tokens up to `now-ns` at `pacing-rate-bps` (bytes/sec),
preserving sub-byte remainder for zero long-run rate drift.

</div>
</article>

<article class="doc-entry" id="v-tokens-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tokens-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/pacer/#t-State" title="net/quic/pacer.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-tokens-bytes" title="Permalink">#</a><a href="/packages/stdlib/net/quic/pacer/source/#L131" title="View source at line 131">Source</a></span></div>
</article>
