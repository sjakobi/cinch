# net/quic/ack-map

Zero-allocation 256-bit sliding-window QUIC receive packet-number tracker (`AckMap`) and RFC 9000 Section 19.3 ACK range extractor.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/quic/ack-map</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/quic/ack-map/source/">View source</a><a href="/packages/search/?q=%2Bnet/quic/ack-map">Search module</a><a href="/reference-sources/net/quic/ack-map.cinch" download="ack-map.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation 256-bit sliding-window QUIC receive packet-number tracker
(`AckMap`) and RFC 9000 Section 19.3 ACK range extractor.

Memory & performance contract:
  * `AckMap` is a 56-byte `#[repr(C, value)]` POD record carrying four `U64`
    bitset words (`w0..w3`), the largest received packet number, its receive
    timestamp, and the pending ack-eliciting packet counter.
  * Bit `d` (`0 <= d < 256`) represents packet number `largest - d`, with
    word `d >> 6` and bit `d & 63`. Whenever `has-any == 1`, bit 0 of `w0`
    is set (representing `largest`).
  * All operations (`ack-map-empty`, `ack-map-is-duplicate`, `ack-map-has-pn`,
    `ack-map-on-recv`, `ack-map-on-recv-checked`, `ack-map-first-range`,
    `ack-map-extract-ranges-raw`) are `#[no-alloc]` with O(1) packet receipt
    and `trailing-zeros-u64` run-skipping ACK range extraction.

</details>

<details class="doc-synopsis" open><summary>Synopsis (18 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AckMap">AckMap</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AckMap</strong></code></li><li><a class="syn-name" href="#t-RecvResult">RecvResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecvResult</strong></code></li><li><a class="syn-name" href="#v-ack-delay-ns">ack-delay-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ack-delay-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ack-eliciting-pending">ack-eliciting-pending</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ack-eliciting-pending</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-empty">empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code></li><li><a class="syn-name" href="#v-extract-ranges-raw">extract-ranges-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">extract-ranges-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-first-range">first-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">first-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-has-any">has-any</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">has-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-has-pn">has-pn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">has-pn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-duplicate">is-duplicate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-duplicate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-largest">largest</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">largest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-largest-recv-ns">largest-recv-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">largest-recv-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-mark-acked">mark-acked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mark-acked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code></li><li><a class="syn-name" href="#v-needs-ack">needs-ack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">needs-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-on-recv">on-recv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-recv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code></li><li><a class="syn-name" href="#v-on-recv-checked">on-recv-checked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on-recv-checked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-RecvResult" title="net/quic/ack-map.RecvResult">RecvResult</a></code></li><li><a class="syn-name" href="#v-recv-accepted">recv-accepted</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recv-accepted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-RecvResult" title="net/quic/ack-map.RecvResult">RecvResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-recv-map">recv-map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recv-map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-RecvResult" title="net/quic/ack-map.RecvResult">RecvResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AckMap">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AckMap</strong></code><span class="doc-sig-links"><a href="#t-AckMap" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

256-bit sliding receive packet-number tracker (56-byte POD).

Tracks packet numbers in `[largest - 255, largest]`. Any packet strictly
older than `largest - 255` is treated as duplicate/untrackable so replay
packets outside the window are never falsely accepted.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AckMap"><code><strong class="tok-constructor">AckMap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ack-largest</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ack-largest-recv-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ack-w0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ack-w1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ack-w2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ack-w3</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">ack-eliciting-pending</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">ack-has-any</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ack-pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ack-pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RecvResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecvResult</strong></code><span class="doc-sig-links"><a href="#t-RecvResult" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Combined result of `ack-map-on-recv-checked` avoiding tuple boxing.
`ack-res-accepted` is `1` if the packet was newly recorded and `0` if it
was a duplicate or too old (`pn + 256 <= largest`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RecvResult"><code><strong class="tok-constructor">RecvResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-RecvResult" title="net/quic/ack-map.RecvResult">RecvResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ack-res-map</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code></li><li><code><span class="tok-variable">ack-res-accepted</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ack-res-pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ack-res-pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">ack-res-pad2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-ack-delay-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ack-delay-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ack-delay-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Compute the ACK delay (`now-ns - largest-recv-ns`) in nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-ack-eliciting-pending">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ack-eliciting-pending</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ack-eliciting-pending" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L118" title="View source at line 118">Source</a></span></div>
</article>

<article class="doc-entry" id="v-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code><span class="doc-sig-links"><a href="#v-empty" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Create an empty `AckMap` with no packets received.

</div>
</article>

<article class="doc-entry" id="v-extract-ranges-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">extract-ranges-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-extract-ranges-raw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Extract additional RFC 9000 ACK ranges (after `First ACK Range`) into a
flat DMA scratch buffer at `out-addr` with capacity `max-ranges` entries.

Each written entry occupies 16 bytes:
  * `+0`: `gap :: U64` (`unacked_count - 1`)
  * `+8`: `ack_range_len :: U64` (`acked_count - 1`)

Returns the number of additional ACK ranges written (`ACK Range Count`).
Zero heap allocation (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-first-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">first-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-first-range" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

Compute the RFC 9000 Section 19.3.1 `First ACK Range` value: the number
of contiguous acknowledged packets strictly below `largest` (so `0` means
only `largest` itself, `k` means `[largest - k .. largest]`).

</div>
</article>

<article class="doc-entry" id="v-has-any">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">has-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-has-any" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L103" title="View source at line 103">Source</a></span></div>
</article>

<article class="doc-entry" id="v-has-pn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">has-pn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-has-pn" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

Return `True` iff packet `pn` is explicitly recorded in the current
256-packet window (`largest - 255 <= pn <= largest` and bit is set).

</div>
</article>

<article class="doc-entry" id="v-is-duplicate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-duplicate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-duplicate" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Return `True` if packet `pn` is already recorded in `m` OR is strictly
older than the 256-packet sliding window (`pn + 256 <= largest`), preventing
false replay acceptance.

</div>
</article>

<article class="doc-entry" id="v-largest">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">largest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-largest" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L108" title="View source at line 108">Source</a></span></div>
</article>

<article class="doc-entry" id="v-largest-recv-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">largest-recv-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-largest-recv-ns" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L113" title="View source at line 113">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mark-acked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mark-acked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code><span class="doc-sig-links"><a href="#v-mark-acked" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Clear `ack-eliciting-pending` after emitting an ACK frame.

</div>
</article>

<article class="doc-entry" id="v-needs-ack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">needs-ack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-needs-ack" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Return `True` when at least one ack-eliciting packet awaits acknowledgment
(or callers may check `ge-u32 (ack-map-ack-eliciting-pending m) 2` for RFC
9000 Section 13.2.2 immediate ACK on every 2nd ack-eliciting packet).

</div>
</article>

<article class="doc-entry" id="v-on-recv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-recv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code><span class="doc-sig-links"><a href="#v-on-recv" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Record receipt of packet `pn` at `recv-ns` (`ack-eliciting` non-zero if
ack-eliciting), returning the updated `AckMap` (unchanged if duplicate or
outside the 256-packet window). O(1), `#[no-alloc]`.

</div>
</article>

<article class="doc-entry" id="v-on-recv-checked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on-recv-checked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-RecvResult" title="net/quic/ack-map.RecvResult">RecvResult</a></code><span class="doc-sig-links"><a href="#v-on-recv-checked" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L230" title="View source at line 230">Source</a></span></div>
<div class="doc-body">

Record receipt of packet `pn` at timestamp `recv-ns` (`ack-eliciting`:
non-zero if the packet contains an ack-eliciting frame). Returns both the
updated `AckMap` and whether the packet was newly accepted (`1`) or
rejected as duplicate/too-old (`0`). O(1), `#[no-alloc]`.

</div>
</article>

<article class="doc-entry" id="v-recv-accepted">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recv-accepted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-RecvResult" title="net/quic/ack-map.RecvResult">RecvResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-recv-accepted" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L146" title="View source at line 146">Source</a></span></div>
</article>

<article class="doc-entry" id="v-recv-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recv-map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-RecvResult" title="net/quic/ack-map.RecvResult">RecvResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/ack-map/#t-AckMap" title="net/quic/ack-map.AckMap">AckMap</a></code><span class="doc-sig-links"><a href="#v-recv-map" title="Permalink">#</a><a href="/packages/stdlib/net/quic/ack-map/source/#L151" title="View source at line 151">Source</a></span></div>
</article>
