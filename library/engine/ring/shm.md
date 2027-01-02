# engine/ring/shm

Shared-memory (`mmap`) zero-copy IPC SPSC ring buffer with a versioned, magic-tagged, cache-line-isolated header (`SHM_MAGIC = 0x43494E434852494E` `"CINCHRIN"`, `version = 1`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/ring/shm</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/ring/shm/source/">View source</a><a href="/packages/search/?q=%2Bengine/ring/shm">Search module</a><a href="/reference-sources/engine/ring/shm.cinch" download="shm.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [engine/ring/spsc](spsc.md), [engine/types](../types.md), [prim/atomic](../../prim/atomic.md), [prim/sys/io](../../prim/sys/io.md).

<details class="doc-notes"><summary>Module notes</summary>

Shared-memory (`mmap`) zero-copy IPC SPSC ring buffer with a versioned,
magic-tagged, cache-line-isolated header (`SHM_MAGIC = 0x43494E434852494E`
`"CINCHRIN"`, `version = 1`).

Shared-memory region layout (128-byte cache-line isolation):
  * Offset   0..128: versioned header (`magic`, `version`, `cap`, `mask`,
                     `slot-bytes = 64`, `total-bytes`)
  * Offset 128..256: producer `head` (`I64` atomic) + `cached-tail` shadow
  * Offset 256..384: consumer `tail` (`I64` atomic) + `cached-head` shadow
  * Offset 384..   : contiguous array of `cap` 64-byte `MsgEnvelope` slots

`shm-ring-init` writes metadata first and publishes `SHM_MAGIC` with a
`release` store; `shm-ring-attach` validates `SHM_MAGIC` with an `acquire`
load and checks version, power-of-two capacity, slot stride, and region size.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Ring">Ring</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ring</strong></code></li><li><a class="syn-name" href="#v-attach">attach</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attach</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a></code></li><li><a class="syn-name" href="#v-capacity">capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-detach">detach</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">detach</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-header-bytes">header-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-init">init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a></code></li><li><a class="syn-name" href="#v-len">len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-magic">magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-map-fd">map-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a></code></li><li><a class="syn-name" href="#v-required-bytes">required-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">required-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-slot-bytes">slot-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-try-pop">try-pop</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-pop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code></li><li><a class="syn-name" href="#v-try-pop-unboxed">try-pop-unboxed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-pop-unboxed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spsc/#t-PopEnvelope" title="engine/ring/spsc.PopEnvelope">PopEnvelope</a></code></li><li><a class="syn-name" href="#v-try-push">try-push</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">try-push</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-version">version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Ring">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ring</strong></code><span class="doc-sig-links"><a href="#t-Ring" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Handle to a mapped shared-memory IPC ring.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Ring"><code><strong class="tok-constructor">Ring</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">shm-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">shm-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">shm-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">shm-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-attach">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attach</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a></code><span class="doc-sig-links"><a href="#v-attach" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Attach to an already-initialized shared-memory ring mapped at `base`
(`region-bytes` mapped). Validates `SHM_MAGIC` (acquire load), `version == 1`,
`slot-bytes == 64`, power-of-two `cap`, `mask == cap - 1`, and bounds.

</div>
</article>

<article class="doc-entry" id="v-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-capacity" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

Capacity of the shared-memory ring in `MsgEnvelope` slots.

</div>
</article>

<article class="doc-entry" id="v-detach">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">detach</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-detach" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Unmap the shared-memory region mapped for `ring`.

</div>
</article>

<article class="doc-entry" id="v-header-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-header-bytes" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

384-byte (3 x 128B cache lines) header preceding the slot array.

</div>
</article>

<article class="doc-entry" id="v-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">init</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a></code><span class="doc-sig-links"><a href="#v-init" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Initialize a mapped shared-memory region at `base` (of length
`region-bytes`) as a fresh version-1 SHM ring with power-of-two capacity
`cap >= 2`. Publishes `SHM_MAGIC` last with `release` ordering.

</div>
</article>

<article class="doc-entry" id="v-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-len" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Current unread envelope count in the shared-memory ring.

</div>
</article>

<article class="doc-entry" id="v-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-magic" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

ASCII `"CINCHRIN"` (`0x43494E434852494E`).

</div>
</article>

<article class="doc-entry" id="v-map-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a></code><span class="doc-sig-links"><a href="#v-map-fd" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L178" title="View source at line 178">Source</a></span></div>
<div class="doc-body">

Map an open shared-memory file descriptor `fd` with `MAP_SHARED` and
either initialize (`create = True`) or attach (`create = False`) an SHM
ring of capacity `cap` (ignored when `create = False`). On validation
failure, unmaps the region cleanly before returning `None`.

</div>
</article>

<article class="doc-entry" id="v-required-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">required-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-required-bytes" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Minimum byte length required for an SHM ring of `cap` 64-byte slots,
rounded up to a 4 KiB page boundary for `ftruncate` / `mmap`.

</div>
</article>

<article class="doc-entry" id="v-slot-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-slot-bytes" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Fixed 64-byte `MsgEnvelope` slot size.

</div>
</article>

<article class="doc-entry" id="v-try-pop">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-pop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code><span class="doc-sig-links"><a href="#v-try-pop" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Pop one 64-byte `MsgEnvelope` from the shared-memory ring.

</div>
</article>

<article class="doc-entry" id="v-try-pop-unboxed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-pop-unboxed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spsc/#t-PopEnvelope" title="engine/ring/spsc.PopEnvelope">PopEnvelope</a></code><span class="doc-sig-links"><a href="#v-try-pop-unboxed" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L229" title="View source at line 229">Source</a></span></div>
<div class="doc-body">

Pop one 64-byte `MsgEnvelope` from the shared-memory ring (unboxed, zero alloc).

</div>
</article>

<article class="doc-entry" id="v-try-push">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">try-push</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/shm/#t-Ring" title="engine/ring/shm.Ring">Ring</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-try-push" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

Push one 64-byte `MsgEnvelope` into the shared-memory ring (zero alloc).

</div>
</article>

<article class="doc-entry" id="v-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-version" title="Permalink">#</a><a href="/packages/stdlib/engine/ring/shm/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Current SHM ring wire format version (`1`).

</div>
</article>
