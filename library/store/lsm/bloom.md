# store/lsm/bloom

Zero-allocation (`#[no-alloc]`) 512-bit (64-byte) cache-line-aligned Blocked Bloom Filter (`store/lsm/bloom`) for the Cinch LSM storage engine.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/lsm/bloom</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/lsm/bloom/source/">View source</a><a href="/packages/search/?q=%2Bstore/lsm/bloom">Search module</a><a href="/reference-sources/store/lsm/bloom.cinch" download="bloom.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/wide](../../data/wide.md), [engine/simd/crc32c](../../engine/simd/crc32c.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) 512-bit (64-byte) cache-line-aligned
Blocked Bloom Filter (`Store.Lsm.Bloom`) for the Cinch LSM storage engine.

Every filter block is exactly **64 bytes** (`8 x U64` words aligned to a
64-byte CPU cache line), guaranteeing **at most 1 cache-line fetch per
negative probe**:
  * Keys are hashed with `#[no-alloc]` 64-bit mixing (`wyhash-raw` /
    `wyhash-u64`).
  * `block-idx = mulhi(h1, num-blocks)` (Lemire fast-range, single `umulh`)
    selects one 64-byte cache-line block with zero division.
  * A secondary multiplicative hash `h2 = h1 * 0x517CC1B727220A95` extracts
    8 independent 6-bit positions (`k = 8`, 1 bit per `U64` lane) from its
    upper 48 bits (`16..63`), tested branchlessly in parallel across 4x128-bit
    SIMD `<2 x i64>` vectors (`ldp q` + `ushl.2d` on ARM64 NEON, `vpsllvq`
    on x86_64 AVX2).
  * Guarantees **0% false negatives** and ~1% empirical false positive rate
    at 10 bits/key (`num-blocks = ceil(n * 10 / 512)`).
  * Supports direct zero-copy serialization (`bloom-serialize-raw`) and
    deserialization (`bloom-attach-raw`) to/from 4 KiB-aligned DMA buffers
    authenticated by a hardware-accelerated LRAT-verified Castagnoli
    `Engine.Simd.Crc32c` footer.

</details>

<details class="doc-synopsis"><summary>Synopsis (27 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BlockedBloom">BlockedBloom</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockedBloom</strong></code></li><li><a class="syn-name" href="#v-add-hash">add-hash</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-add-raw">add-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-attach-raw">attach-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attach-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code></li><li><a class="syn-name" href="#v-block-bits">block-bits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-block-bytes">block-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-blocks-for-keys">blocks-for-keys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">blocks-for-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-clear">clear</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clear</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-create">create</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code></li><li><a class="syn-name" href="#v-create-blocks">create-blocks</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">create-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-footer-bytes">footer-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">footer-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-footer-magic">footer-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">footer-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-format-version">format-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-header-bytes">header-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-header-magic">header-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-invalid">invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code></li><li><a class="syn-name" href="#v-is-cacheline-aligned">is-cacheline-aligned</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-cacheline-aligned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-valid">is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-k-lanes">k-lanes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">k-lanes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-may-contain-hash">may-contain-hash</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">may-contain-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-may-contain-raw">may-contain-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">may-contain-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-serialize-raw">serialize-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">serialize-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-serialized-size">serialized-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">serialized-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-wyhash-mix">wyhash-mix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wyhash-mix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wyhash-raw">wyhash-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wyhash-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wyhash-u64">wyhash-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wyhash-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BlockedBloom">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockedBloom</strong></code><span class="doc-sig-links"><a href="#t-BlockedBloom" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L305" title="View source at line 305">Source</a></span></div>
<div class="doc-body">

32-byte POD handle to a 512-bit (64-byte) cache-line-aligned Blocked
Bloom Filter. Either owns a 4 KiB-aligned `engine-dma-alloc` slab
(`bloom-owned == 1`) or attaches zero-copy to an externally owned DMA
buffer (`bloom-owned == 0`, created by `bloom-attach-raw`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BlockedBloom"><code><strong class="tok-constructor">BlockedBloom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">bloom-base-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">64-byte-aligned base address of the bloom-num-blocks 64 filter array (0 = invalid).</div></li><li><code><span class="tok-variable">bloom-slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the owned DMA slab (0 for zero-copy attached filters).</div></li><li><code><span class="tok-variable">bloom-slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Byte length of the owned DMA slab (0 for zero-copy attached filters).</div></li><li><code><span class="tok-variable">bloom-num-blocks</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of 64-byte (512-bit) cache-line blocks (&gt;= 1 when valid).</div></li><li><code><span class="tok-variable">bloom-owned</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Ownership flag (1 = owned DMA slab, 0 = attached zero-copy view).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-add-hash">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-add-hash" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L420" title="View source at line 420">Source</a></span></div>
<div class="doc-body">

Insert a pre-hashed 64-bit key `h1` into `bf`, setting `k = 8` bits
(1 bit in each of the 8 `U64` words) inside one 64-byte cache line (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-add-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-add-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L441" title="View source at line 441">Source</a></span></div>
<div class="doc-body">

Hash `key-len` raw DMA bytes at `key-addr` with `wyhash-raw` and insert
into `bf` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-attach-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attach-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code><span class="doc-sig-links"><a href="#v-attach-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L552" title="View source at line 552">Source</a></span></div>
<div class="doc-body">

Zero-copy attach a `BlockedBloom` directly onto a 64B/4KiB-aligned DMA
buffer at `src-addr` (`src-len` bytes), validating header magic, version,
geometry, footer magic, and full LRAT-verified Castagnoli CRC32C (`#[no-alloc]`).
Returns a valid non-owning `BlockedBloom` (`bloom-owned == 0`), or
`bloom-invalid ()` on any corruption, truncation, or alignment error.

</div>
</article>

<article class="doc-entry" id="v-block-bits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-block-bits" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

Number of bits per cache-line Bloom block (`512` bits).

</div>
</article>

<article class="doc-entry" id="v-block-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-block-bytes" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Size of one cache-line Bloom block in bytes (`64` bytes = 8 x `U64`).

</div>
</article>

<article class="doc-entry" id="v-blocks-for-keys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">blocks-for-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-blocks-for-keys" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Compute the number of 512-bit (64B) blocks needed for `num-keys` at
`bits-per-key`: `max(1, ceil(num-keys * bits-per-key / 512))`.

</div>
</article>

<article class="doc-entry" id="v-clear">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clear</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-clear" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L374" title="View source at line 374">Source</a></span></div>
<div class="doc-body">

Reset all bits in `bf` to zero without reallocating (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-create">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">create</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code><span class="doc-sig-links"><a href="#v-create" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L357" title="View source at line 357">Source</a></span></div>
<div class="doc-body">

Allocate a zeroed `BlockedBloom` sized for `num-keys` at `bits-per-key`
(`num-blocks = max(1, ceil(num-keys * bits-per-key / 512))`).

</div>
</article>

<article class="doc-entry" id="v-create-blocks">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">create-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code><span class="doc-sig-links"><a href="#v-create-blocks" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L342" title="View source at line 342">Source</a></span></div>
<div class="doc-body">

Allocate a zeroed, 4 KiB-aligned (and 64B cache-line-aligned)
`BlockedBloom` with an explicit `num-blocks` count (`>= 1`).
Returns `bloom-invalid ()` on invalid arguments or mapping failure.

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Release the DMA slab backing an owned `BlockedBloom`.
Safe no-op on zero-copy attached filters (`bloom-owned == 0`) or invalid handles.

</div>
</article>

<article class="doc-entry" id="v-footer-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">footer-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-footer-bytes" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

Serialized footer size in bytes (`16` bytes carrying magic, CRC32C, and total length).

</div>
</article>

<article class="doc-entry" id="v-footer-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">footer-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-footer-magic" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Little-endian footer magic `"CBLF"` (`0x464C4243`).

</div>
</article>

<article class="doc-entry" id="v-format-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-format-version" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Serialized Blocked Bloom filter format version (`1`).

</div>
</article>

<article class="doc-entry" id="v-header-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-header-bytes" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Serialized header size in bytes (`64` bytes, preserving 64B alignment of blocks).

</div>
</article>

<article class="doc-entry" id="v-header-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-header-magic" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Little-endian header magic `"CBLM"` (`0x4D4C4243`).

</div>
</article>

<article class="doc-entry" id="v-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">invalid</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a></code><span class="doc-sig-links"><a href="#v-invalid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L320" title="View source at line 320">Source</a></span></div>
<div class="doc-body">

Construct an invalid sentinel `BlockedBloom`.

</div>
</article>

<article class="doc-entry" id="v-is-cacheline-aligned">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-cacheline-aligned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-cacheline-aligned" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L335" title="View source at line 335">Source</a></span></div>
<div class="doc-body">

Return `True` iff `bf`'s filter block array starts on a 64-byte cache-line boundary.

</div>
</article>

<article class="doc-entry" id="v-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L326" title="View source at line 326">Source</a></span></div>
<div class="doc-body">

Return `True` iff `bf` points to a valid non-empty filter array.

</div>
</article>

<article class="doc-entry" id="v-k-lanes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">k-lanes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-k-lanes" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Number of hash probes per key (`k = 8`, 1 bit in each `U64` lane).

</div>
</article>

<article class="doc-entry" id="v-may-contain-hash">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">may-contain-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-may-contain-hash" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L464" title="View source at line 464">Source</a></span></div>
<div class="doc-body">

Probe a pre-hashed 64-bit key `h1` against `bf` within a single 64-byte
cache line (`#[no-alloc]`). Returns `False` iff the key is definitely absent.

</div>
</article>

<article class="doc-entry" id="v-may-contain-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">may-contain-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-may-contain-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L493" title="View source at line 493">Source</a></span></div>
<div class="doc-body">

Hash `key-len` raw DMA bytes at `key-addr` with `wyhash-raw` and probe
`bf` in at most 1 cache-line fetch (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-serialize-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">serialize-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/lsm/bloom/#t-BlockedBloom" title="store/lsm/bloom.BlockedBloom">BlockedBloom</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-serialize-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L521" title="View source at line 521">Source</a></span></div>
<div class="doc-body">

Serialize `bf` directly into a 64B/4KiB-aligned DMA buffer at `dst-addr`
(capacity `dst-cap` bytes) with a 64-byte header and LRAT-verified
Castagnoli CRC32C footer (`#[no-alloc]`).
Returns total bytes written (`bloom-serialized-size bf.bloom-num-blocks`),
or `0` if `bf` is invalid, `dst-addr` is null/unaligned, or `dst-cap` is too small.

</div>
</article>

<article class="doc-entry" id="v-serialized-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">serialized-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-serialized-size" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Compute total serialized byte size (`64 + num-blocks * 64 + 16`) for a
`BlockedBloom` with `num-blocks` cache-line blocks.

</div>
</article>

<article class="doc-entry" id="v-wyhash-mix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wyhash-mix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wyhash-mix" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L222" title="View source at line 222">Source</a></span></div>
<div class="doc-body">

Full 128-bit multiply-XOR avalanche primitive (`lo(a * b) ^ hi(a * b)`).

</div>
</article>

<article class="doc-entry" id="v-wyhash-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wyhash-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wyhash-raw" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L270" title="View source at line 270">Source</a></span></div>
<div class="doc-body">

Hash `len` raw DMA bytes starting at `addr` using 64-bit `wyhash` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-wyhash-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wyhash-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wyhash-u64" title="Permalink">#</a><a href="/packages/stdlib/store/lsm/bloom/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Hash a single 64-bit unsigned integer key with a bijective full-avalanche
64-bit mixer (`#[no-alloc]`, SAC ∈ [0.48, 0.52], zero collisions across U64).

</div>
</article>
