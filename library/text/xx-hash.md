# text/xx-hash

XXH32, XXH64, XXH3-64, and XXH3-128.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xx-hash</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xx-hash/source/">View source</a><a href="/packages/search/?q=%2Btext/xx-hash">Search module</a><a href="/reference-sources/text/xx-hash.cinch" download="xx-hash.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

High-speed non-cryptographic xxHash family: XXH32, XXH64, XXH3-64, and
XXH3-128 (xxHash v0.8.2 specification).

Performance architecture:
  * XXH32 processes 16-byte stripes in a single 128-bit SIMD register
    (`simd-u32x4-mul`, `simd-u32x4-add`, `simd-u32x4-rotl`) over unboxed `I64`
    cursors with pre-hoisted loop bounds.
  * XXH64 processes 32-byte stripes across four independent `U64` accumulators
    with `bytes-load-le64-at` and zero heap allocation.
  * XXH3-64 and XXH3-128 implement the complete official algorithm (0, 1..3,
    4..8, 9..16, 17..128, 129..240, and >240 byte paths) with eight parallel
    64-bit accumulators and 64x64->128 widening multiplies (`U128`).
  * Streaming `Xxh32State` and `Xxh64State` agree identically with one-shot
    digests across arbitrary chunk boundaries.

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Xxh32State">Xxh32State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Xxh32State</strong></code></li><li><a class="syn-name" href="#t-Xxh64State">Xxh64State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Xxh64State</strong></code></li><li><a class="syn-name" href="#v-xxh3-u128">xxh3-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh3-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-xxh3-u128-pair">xxh3-u128-pair</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh3-u128-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-xxh3-u128-seeded">xxh3-u128-seeded</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh3-u128-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-xxh3-u64">xxh3-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh3-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-xxh3-u64-seeded">xxh3-u64-seeded</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh3-u64-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-xxh32">xxh32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xxh32-seeded">xxh32-seeded</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh32-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xxh32-state-digest">xxh32-state-digest</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh32-state-digest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xxh32-state-new">xxh32-state-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh32-state-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a></code></li><li><a class="syn-name" href="#v-xxh32-state-reset">xxh32-state-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh32-state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a></code></li><li><a class="syn-name" href="#v-xxh32-state-update">xxh32-state-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh32-state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a></code></li><li><a class="syn-name" href="#v-xxh64">xxh64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-xxh64-seeded">xxh64-seeded</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh64-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-xxh64-state-digest">xxh64-state-digest</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh64-state-digest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-xxh64-state-new">xxh64-state-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh64-state-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a></code></li><li><a class="syn-name" href="#v-xxh64-state-reset">xxh64-state-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh64-state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a></code></li><li><a class="syn-name" href="#v-xxh64-state-update">xxh64-state-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xxh64-state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Xxh32State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Xxh32State</strong></code><span class="doc-sig-links"><a href="#t-Xxh32State" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Immutable streaming XXH32 state.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Xxh32State"><code><strong class="tok-constructor">Xxh32State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">seed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">total-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">acc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><code><span class="tok-variable">buf</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><code><span class="tok-variable">buf-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Xxh64State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Xxh64State</strong></code><span class="doc-sig-links"><a href="#t-Xxh64State" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

Immutable streaming XXH64 state.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Xxh64State"><code><strong class="tok-constructor">Xxh64State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">seed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">total-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">v1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">v2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">v3</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">v4</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">buf</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><code><span class="tok-variable">buf-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-xxh3-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh3-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-xxh3-u128" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L1025" title="View source at line 1025">Source</a></span></div>
<div class="doc-body">

Compute XXH3-128 with seed 0 (`low64 | (high64 << 64)`).

</div>
</article>

<article class="doc-entry" id="v-xxh3-u128-pair">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh3-u128-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-xxh3-u128-pair" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L963" title="View source at line 963">Source</a></span></div>
<div class="doc-body">

Compute XXH3-128 returning `(low64, high64)`.

</div>
</article>

<article class="doc-entry" id="v-xxh3-u128-seeded">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh3-u128-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-xxh3-u128-seeded" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L1029" title="View source at line 1029">Source</a></span></div>
<div class="doc-body">

Compute XXH3-128 with an explicit 64-bit seed (`low64 | (high64 << 64)`).

</div>
</article>

<article class="doc-entry" id="v-xxh3-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh3-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-xxh3-u64" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L847" title="View source at line 847">Source</a></span></div>
<div class="doc-body">

Compute XXH3-64 with seed 0.

</div>
</article>

<article class="doc-entry" id="v-xxh3-u64-seeded">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh3-u64-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-xxh3-u64-seeded" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L851" title="View source at line 851">Source</a></span></div>
<div class="doc-body">

Compute XXH3-64 with an explicit 64-bit seed.

</div>
</article>

<article class="doc-entry" id="v-xxh32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-xxh32" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Compute XXH32 with seed 0.

</div>
</article>

<article class="doc-entry" id="v-xxh32-seeded">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh32-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-xxh32-seeded" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Compute XXH32 with an explicit 32-bit seed.

</div>
</article>

<article class="doc-entry" id="v-xxh32-state-digest">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh32-state-digest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-xxh32-state-digest" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Finalize a streaming `Xxh32State` without mutating it.

</div>
</article>

<article class="doc-entry" id="v-xxh32-state-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh32-state-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a></code><span class="doc-sig-links"><a href="#v-xxh32-state-new" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Create a new streaming XXH32 state with `seed`.

</div>
</article>

<article class="doc-entry" id="v-xxh32-state-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh32-state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a></code><span class="doc-sig-links"><a href="#v-xxh32-state-reset" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Reset a streaming XXH32 state with a new seed.

</div>
</article>

<article class="doc-entry" id="v-xxh32-state-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh32-state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh32State" title="text/xx-hash.Xxh32State">Xxh32State</a></code><span class="doc-sig-links"><a href="#v-xxh32-state-update" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

Feed a chunk of bytes into an `Xxh32State`.

</div>
</article>

<article class="doc-entry" id="v-xxh64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-xxh64" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L338" title="View source at line 338">Source</a></span></div>
<div class="doc-body">

Compute XXH64 with seed 0.

</div>
</article>

<article class="doc-entry" id="v-xxh64-seeded">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh64-seeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-xxh64-seeded" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L342" title="View source at line 342">Source</a></span></div>
<div class="doc-body">

Compute XXH64 with an explicit 64-bit seed.

</div>
</article>

<article class="doc-entry" id="v-xxh64-state-digest">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh64-state-digest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-xxh64-state-digest" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Finalize a streaming `Xxh64State` without mutating it.

</div>
</article>

<article class="doc-entry" id="v-xxh64-state-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh64-state-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a></code><span class="doc-sig-links"><a href="#v-xxh64-state-new" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L373" title="View source at line 373">Source</a></span></div>
<div class="doc-body">

Create a new streaming XXH64 state with `seed`.

</div>
</article>

<article class="doc-entry" id="v-xxh64-state-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh64-state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a></code><span class="doc-sig-links"><a href="#v-xxh64-state-reset" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L387" title="View source at line 387">Source</a></span></div>
<div class="doc-body">

Reset a streaming XXH64 state with a new seed.

</div>
</article>

<article class="doc-entry" id="v-xxh64-state-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xxh64-state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xx-hash/#t-Xxh64State" title="text/xx-hash.Xxh64State">Xxh64State</a></code><span class="doc-sig-links"><a href="#v-xxh64-state-update" title="Permalink">#</a><a href="/packages/stdlib/text/xx-hash/source/#L391" title="View source at line 391">Source</a></span></div>
<div class="doc-body">

Feed a chunk of bytes into an `Xxh64State`.

</div>
</article>
