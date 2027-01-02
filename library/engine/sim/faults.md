# engine/sim/faults

Fault-injection configuration, presets, asymmetric network partition helpers, and seedable deterministic PRNG for the Cinch single-threaded Deterministic Simulation Testing (DST) engine (`engine/sim`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/sim/faults</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/sim/faults/source/">View source</a><a href="/packages/search/?q=%2Bengine/sim/faults">Search module</a><a href="/reference-sources/engine/sim/faults.cinch" download="faults.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/chacha8](../../data/chacha8.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/rand](../../data/rand.md), [data/result](../../data/result.md).

<details class="doc-notes"><summary>Module notes</summary>

Fault-injection configuration, presets, asymmetric network partition
helpers, and seedable deterministic PRNG for the Cinch single-threaded
Deterministic Simulation Testing (DST) engine (`Engine.Sim`).

All fault probabilities are expressed in parts per million (`0..1_000_000`)
so fault models compose deterministically with integer arithmetic and zero
floating-point drift across hosts and architectures.

</details>

<details class="doc-synopsis"><summary>Synopsis (22 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-FaultConfig">FaultConfig</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FaultConfig</strong></code></li><li><a class="syn-name" href="#t-Rng">Rng</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rng</strong></code></li><li><a class="syn-name" href="#v-chaos-disk">chaos-disk</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chaos-disk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code></li><li><a class="syn-name" href="#v-clean">clean</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code></li><li><a class="syn-name" href="#v-fault-with-partition">fault-with-partition</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fault-with-partition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code></li><li><a class="syn-name" href="#v-lossy-wan">lossy-wan</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lossy-wan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code></li><li><a class="syn-name" href="#v-mix-u64">mix-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mix-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-partition-bit">partition-bit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-partition-block-link">partition-block-link</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-block-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-partition-heal-all">partition-heal-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-heal-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-partition-heal-link">partition-heal-link</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-heal-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-partition-heal-pair">partition-heal-pair</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-heal-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-partition-is-blocked">partition-is-blocked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-partition-isolate-pair">partition-isolate-pair</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partition-isolate-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-rng-chacha8">rng-chacha8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rng-chacha8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a></code></li><li><a class="syn-name" href="#v-rng-chance-ppm">rng-chance-ppm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rng-chance-ppm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code></li><li><a class="syn-name" href="#v-rng-fork">rng-fork</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rng-fork</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a></code></li><li><a class="syn-name" href="#v-rng-new">rng-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rng-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a></code></li><li><a class="syn-name" href="#v-rng-range">rng-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rng-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code></li><li><a class="syn-name" href="#v-rng-u32">rng-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rng-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code></li><li><a class="syn-name" href="#v-rng-u64">rng-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rng-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code></li><li><a class="syn-name" href="#v-split-brain">split-brain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">split-brain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-FaultConfig">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FaultConfig</strong></code><span class="doc-sig-links"><a href="#t-FaultConfig" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Programmable fault-injection parameters for `Engine.Sim`.

Probabilities (`*-ppm`) are parts per million (`0` = never, `1000000` = always).
`partition-mask` encodes an asymmetric 8x8 reachability matrix across
simulated node IDs `0..7`: bit `(src * 8) + dst` set drops packets sent
from `src` to `dst`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FaultConfig"><code><strong class="tok-constructor">FaultConfig</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">udp-drop-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of dropping a UDP datagram, in parts per million.</div></li><li><code><span class="tok-variable">udp-dup-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of duplicating a UDP datagram, in parts per million.</div></li><li><code><span class="tok-variable">udp-reorder-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of adding extra reorder delay to a UDP datagram, in parts per million.</div></li><li><code><span class="tok-variable">udp-corrupt-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of corrupting one byte of a UDP datagram, in parts per million.</div></li><li><code><span class="tok-variable">udp-min-delay-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Minimum simulated network propagation delay in nanoseconds.</div></li><li><code><span class="tok-variable">udp-max-delay-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Maximum simulated network propagation delay in nanoseconds.</div></li><li><code><span class="tok-variable">tcp-partial-io-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of forcing a short TCP read or write (1..len-1 bytes), in parts per million.</div></li><li><code><span class="tok-variable">tcp-rst-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of injecting a TCP RST on send, in parts per million.</div></li><li><code><span class="tok-variable">disk-write-delay-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Simulated ODIRECT disk operation completion latency in nanoseconds.</div></li><li><code><span class="tok-variable">disk-torn-sector-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of materializing a half-sector torn write on power-loss crash, in parts per million.</div></li><li><code><span class="tok-variable">disk-bitflip-ppm</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Probability of flipping one bit in a written disk sector, in parts per million.</div></li><li><code><span class="tok-variable">partition-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Asymmetric 8x8 network partition matrix across simulated node IDs 0..7.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Rng">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rng</strong></code><span class="doc-sig-links"><a href="#t-Rng" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

Deterministic PRNG state backed by either `Data.Rand.Pcg` or
`Data.ChaCha8.ChaCha8`.

</div>
</article>

# Values

<article class="doc-entry" id="v-chaos-disk">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chaos-disk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code><span class="doc-sig-links"><a href="#v-chaos-disk" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

Heavy storage chaos preset: 500 us disk write latency, 50% torn-sector
probability on power-loss crashes, 5% silent sector bitflips, and 10%
TCP partial I/O splitting.

</div>
</article>

<article class="doc-entry" id="v-clean">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code><span class="doc-sig-links"><a href="#v-clean" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Zero-fault baseline preset: zero packet loss, zero jitter, zero disk
corruption, and full network connectivity.

</div>
</article>

<article class="doc-entry" id="v-fault-with-partition">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fault-with-partition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code><span class="doc-sig-links"><a href="#v-fault-with-partition" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Return a copy of `cfg` with its `partition-mask` replaced by `mask`.

</div>
</article>

<article class="doc-entry" id="v-lossy-wan">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lossy-wan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code><span class="doc-sig-links"><a href="#v-lossy-wan" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Adversarial WAN preset: 5% UDP drop, 2% duplication, 15% reordering,
0.5% corruption, 5-80 ms latency jitter, 25% TCP partial reads/writes,
0.5% TCP RST injection, and 100 us disk write latency.

</div>
</article>

<article class="doc-entry" id="v-mix-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mix-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-mix-u64" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

SplitMix64 avalanche mixer used for seed expansion and trace hashing.

</div>
</article>

<article class="doc-entry" id="v-partition-bit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-partition-bit" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Single-bit mask for the directed link `src -> dst` across node IDs `0..7`.
Returns `0` if either node ID is `>= 8`.

</div>
</article>

<article class="doc-entry" id="v-partition-block-link">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-block-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-partition-block-link" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Block the directed link `src -> dst` in `mask` (asymmetric partition).

</div>
</article>

<article class="doc-entry" id="v-partition-heal-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-heal-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-partition-heal-all" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L202" title="View source at line 202">Source</a></span></div>
<div class="doc-body">

Empty partition mask with full reachability across all nodes.

</div>
</article>

<article class="doc-entry" id="v-partition-heal-link">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-heal-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-partition-heal-link" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Heal the directed link `src -> dst` in `mask`.

</div>
</article>

<article class="doc-entry" id="v-partition-heal-pair">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-heal-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-partition-heal-pair" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Heal both directions `a -> b` and `b -> a` in `mask`.

</div>
</article>

<article class="doc-entry" id="v-partition-is-blocked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-partition-is-blocked" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Test whether traffic sent from `src` to `dst` is dropped by `mask`.

</div>
</article>

<article class="doc-entry" id="v-partition-isolate-pair">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partition-isolate-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-partition-isolate-pair" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L192" title="View source at line 192">Source</a></span></div>
<div class="doc-body">

Block both directions `a -> b` and `b -> a` in `mask`.

</div>
</article>

<article class="doc-entry" id="v-rng-chacha8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rng-chacha8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a></code><span class="doc-sig-links"><a href="#v-rng-chacha8" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Construct a deterministic ChaCha8-backed `SimRng` from a 64-bit seed.

</div>
</article>

<article class="doc-entry" id="v-rng-chance-ppm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rng-chance-ppm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code><span class="doc-sig-links"><a href="#v-rng-chance-ppm" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Bernoulli trial with probability `ppm / 1_000_000`.
Short-circuits at `0` (always `False`) and `>= 1_000_000` (always `True`).

</div>
</article>

<article class="doc-entry" id="v-rng-fork">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rng-fork</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a></code><span class="doc-sig-links"><a href="#v-rng-fork" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Derive an independent deterministic sub-stream from `rng` and `salt`.

</div>
</article>

<article class="doc-entry" id="v-rng-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rng-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a></code><span class="doc-sig-links"><a href="#v-rng-new" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L225" title="View source at line 225">Source</a></span></div>
<div class="doc-body">

Construct a deterministic PCG-backed `SimRng` from a 64-bit seed.

</div>
</article>

<article class="doc-entry" id="v-rng-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rng-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code><span class="doc-sig-links"><a href="#v-rng-range" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L272" title="View source at line 272">Source</a></span></div>
<div class="doc-body">

Draw a uniform 64-bit unsigned value in the half-open interval `[lo, hi)`
using `Data.Rand.rand-uint64-n` (unbiased Lemire reduction).
Returns `(lo, rng)` unchanged when `hi <= lo`.

</div>
</article>

<article class="doc-entry" id="v-rng-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rng-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code><span class="doc-sig-links"><a href="#v-rng-u32" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Draw the next uniform 32-bit unsigned value and updated generator state.

</div>
</article>

<article class="doc-entry" id="v-rng-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rng-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-Rng" title="engine/sim/faults.Rng">Rng</a>)</code><span class="doc-sig-links"><a href="#v-rng-u64" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Draw the next uniform 64-bit unsigned value and updated generator state.

</div>
</article>

<article class="doc-entry" id="v-split-brain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">split-brain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/sim/faults/#t-FaultConfig" title="engine/sim/faults.FaultConfig">FaultConfig</a></code><span class="doc-sig-links"><a href="#v-split-brain" title="Permalink">#</a><a href="/packages/stdlib/engine/sim/faults/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Split-brain cluster preset: isolates simulated nodes `0..3` from nodes
`4..7` bidirectionally via `partition-mask = 0x0F0F0F0FF0F0F0F0`, with
moderate WAN latency and TCP partial I/O.

</div>
</article>
