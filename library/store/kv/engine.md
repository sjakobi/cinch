# store/kv/engine

Zero-allocation (`#[no-alloc]` hot-path) Core-Sharded SwissTable + Slab Key-Value Engine (`store/kv/engine`) with integrated hierarchical `engine/timer/timer-wheel` TTL expiration and optional `store/wal/engine` binary AOF durability & crash recovery.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/kv/engine</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/kv/engine/source/">View source</a><a href="/packages/search/?q=%2Bstore/kv/engine">Search module</a><a href="/reference-sources/store/kv/engine.cinch" download="engine.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/wide](../../data/wide.md), [engine/simd/scan](../../engine/simd/scan.md), [engine/timer](../../engine/timer.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md), [store/wal/engine](../wal/engine.md), [store/wal/format](../wal/format.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]` hot-path) Core-Sharded SwissTable + Slab
Key-Value Engine (`Store.Kv.Engine`) with integrated hierarchical
`Engine.Timer.TimerWheel` TTL expiration and optional `Store.Wal.Engine`
binary AOF durability & crash recovery.

Architecture:
  * **Deterministic shard routing (`kv-owner-core`)**: 128-bit wyhash-style
    64-bit hash over raw DMA key bytes modulo `num-cores`, guaranteeing every
    key maps deterministically to exactly one owning CPU core.
  * **4 KiB-aligned DMA SwissTable index**: power-of-two slot capacity
    grouped into 16-byte SIMD control groups (`0x80` Empty, `0xFE` Deleted
    tombstone, `0x00..0x7F` 7-bit H2 fingerprint) searched via 128-bit SIMD
    `Engine.Simd.Scan.simd-mask-eq-byte` and triangular group probing.
  * **Flat DMA value/key slab arena**: 8 power-of-two size-class intrusive
    freelists (`32B .. 4096B`) plus in-place value overwrite when
    `new-len <= val-cap`, delivering zero heap allocations and zero atomic RC
    traffic across steady-state `GET`/`SET`/`DEL`/`INCR`/`DECR`/`EXISTS`/
    `EXPIRE`/`TTL` hot loops.
  * **Active + passive TTL expiration**: `kv-shard-set-px`/`kv-shard-expire`
    schedule O(1) `TimerWheel` entries keyed by generation-checked `IoToken`s;
    `kv-shard-tick` expires due keys automatically, and every read/update
    enforces passive expiration so expired keys are never observed.
  * **Optional `Store.Wal` AOF durability**: mutating helpers append compact
    binary records (`SET`/`DEL`/`EXPIRE`) into a per-shard `WalEngine` and
    replay cleanly on `kv-shard-recover-wal`.

</details>

<details class="doc-synopsis"><summary>Synopsis (63 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-GetResult">GetResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GetResult</strong></code></li><li><a class="syn-name" href="#t-IntResult">IntResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IntResult</strong></code></li><li><a class="syn-name" href="#t-Shard">Shard</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Shard</strong></code></li><li><a class="syn-name" href="#v-ctrl-deleted">ctrl-deleted</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctrl-deleted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-ctrl-empty">ctrl-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctrl-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-err-full">err-full</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-err-missing">err-missing</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-missing</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-err-not-int">err-not-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-not-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-err-oob">err-oob</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-oob</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-err-overflow">err-overflow</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-overflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-format-i64-dma">format-i64-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-i64-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-get-miss">get-miss</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">get-miss</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-GetResult" title="store/kv/engine.GetResult">GetResult</a></code></li><li><a class="syn-name" href="#v-hash-dma">hash-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hash-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-int-err">int-err</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li><li><a class="syn-name" href="#v-int-ok">int-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li><li><a class="syn-name" href="#v-invalid-off">invalid-off</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">invalid-off</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-ok">ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-owner-core">owner-core</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">owner-core</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-owner-core-hash">owner-core-hash</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">owner-core-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-parse-i64-dma">parse-i64-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-i64-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li><li><a class="syn-name" href="#v-shard-arena-cap">shard-arena-cap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-arena-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shard-arena-used">shard-arena-used</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-arena-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shard-capacity">shard-capacity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shard-core-id">shard-core-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-core-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a></code></li><li><a class="syn-name" href="#v-shard-decr">shard-decr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-decr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li><li><a class="syn-name" href="#v-shard-decr-wal">shard-decr-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-decr-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li><li><a class="syn-name" href="#v-shard-del">shard-del</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-del</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-del-raw">shard-del-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-del-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-del-wal">shard-del-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-del-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-destroy">shard-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-shard-exists">shard-exists</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-exists</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-expire">shard-expire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-expire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-expire-wal">shard-expire-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-expire-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-expired-count">shard-expired-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-expired-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shard-get">shard-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-GetResult" title="store/kv/engine.GetResult">GetResult</a></code></li><li><a class="syn-name" href="#v-shard-incr">shard-incr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-incr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li><li><a class="syn-name" href="#v-shard-incr-wal">shard-incr-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-incr-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li><li><a class="syn-name" href="#v-shard-is-valid">shard-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-shard-live-count">shard-live-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-live-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shard-new">shard-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a></code></li><li><a class="syn-name" href="#v-shard-now-ms">shard-now-ms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-now-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shard-ops-count">shard-ops-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-ops-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shard-pexpire">shard-pexpire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-pexpire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-pttl">shard-pttl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-pttl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-shard-recover-wal">shard-recover-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-recover-wal</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code></li><li><a class="syn-name" href="#v-shard-replay-wal-record">shard-replay-wal-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-replay-wal-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-shard-set">shard-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-set-ex">shard-set-ex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-set-ex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-set-now-ms">shard-set-now-ms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-set-now-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-shard-set-px">shard-set-px</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-set-px</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-set-px-wal">shard-set-px-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-set-px-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shard-set-raw">shard-set-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-set-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-shard-set-wal">shard-set-wal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-set-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shard-tick">shard-tick</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shard-timers">shard-timers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-timers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a></code></li><li><a class="syn-name" href="#v-shard-tombstone-count">shard-tombstone-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-tombstone-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shard-ttl">shard-ttl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shard-ttl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-wal-log-del">wal-log-del</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wal-log-del</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wal-log-expire">wal-log-expire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wal-log-expire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wal-log-set">wal-log-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wal-log-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wal-op-del">wal-op-del</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wal-op-del</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-wal-op-expire">wal-op-expire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wal-op-expire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-wal-op-set">wal-op-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wal-op-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-GetResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GetResult</strong></code><span class="doc-sig-links"><a href="#t-GetResult" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L334" title="View source at line 334">Source</a></span></div>
<div class="doc-body">

16-byte register-fit POD result of `kv-shard-get` (`#[no-alloc]`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GetResult"><code><strong class="tok-constructor">GetResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-GetResult" title="store/kv/engine.GetResult">GetResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">kv-found</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if the key exists and has not expired, 0 otherwise.</div></li><li><code><span class="tok-variable">kv-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Status code (kv-ok on hit/miss, error code otherwise).</div></li><li><code><span class="tok-variable">kv-pad-get</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Alignment padding.</div></li><li><code><span class="tok-variable">kv-val-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Value payload length in bytes (0 on miss).</div></li><li><code><span class="tok-variable">kv-val-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Direct raw DMA address of the value bytes inside the shard arena.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-IntResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IntResult</strong></code><span class="doc-sig-links"><a href="#t-IntResult" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L348" title="View source at line 348">Source</a></span></div>
<div class="doc-body">

16-byte register-fit POD result for integer operations (`INCR`/`DECR`/`TTL`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IntResult"><code><strong class="tok-constructor">IntResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">kv-int-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Status code (kv-ok or kv-err-).</div></li><li><code><span class="tok-variable">kv-int-pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Alignment padding byte.</div></li><li><code><span class="tok-variable">kv-int-pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Alignment padding halfword.</div></li><li><code><span class="tok-variable">kv-int-pad2</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Alignment padding word.</div></li><li><code><span class="tok-variable">kv-int-val</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Resulting signed 64-bit integer value.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Shard">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Shard</strong></code><span class="doc-sig-links"><a href="#t-Shard" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L306" title="View source at line 306">Source</a></span></div>
<div class="doc-body">

Share-nothing core-local SwissTable + flat DMA arena KV shard with
integrated `Engine.Timer.TimerWheel` TTL engine.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Shard"><code><strong class="tok-constructor">Shard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">kv-slab-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">4 KiB-aligned base address of the contiguous shard DMA slab.</div></li><li><code><span class="tok-variable">kv-slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total mapped byte length of the shard DMA slab.</div></li><li><code><span class="tok-variable">kv-ctrl-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 16-byte-aligned SwissTable control byte array.</div></li><li><code><span class="tok-variable">kv-slots-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 64-byte-strided slot metadata table.</div></li><li><code><span class="tok-variable">kv-arena-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the flat DMA key/value arena.</div></li><li><code><span class="tok-variable">kv-wal-scratch</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 8 KiB DMA scratch buffer for WAL AOF encoding.</div></li><li><code><span class="tok-variable">kv-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Power-of-two SwissTable slot capacity (&gt;= 16).</div></li><li><code><span class="tok-variable">kv-group-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Bitmask (kv-cap / 16) - 1 for 16-slot SIMD control groups.</div></li><li><code><span class="tok-variable">kv-arena-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Capacity in bytes of the flat DMA key/value arena.</div></li><li><code><span class="tok-variable">kv-core-raw</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Logical CPU core ID owning this shard.</div></li><li><code><span class="tok-variable">kv-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Alignment padding.</div></li><li><code><span class="tok-variable">kv-timers</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a></code><div class="doc-child-prose">Integrated 4-level hierarchical TimerWheel for O(1) TTL scheduling.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-ctrl-deleted">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctrl-deleted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-ctrl-deleted" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

SwissTable control byte indicating a deleted tombstone (reusable on insert).

</div>
</article>

<article class="doc-entry" id="v-ctrl-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctrl-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-ctrl-empty" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L82" title="View source at line 82">Source</a></span></div>
<div class="doc-body">

SwissTable control byte indicating an empty slot (stops probe chains).

</div>
</article>

<article class="doc-entry" id="v-err-full">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-full</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-err-full" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Operation status: hash table or DMA value arena is full.

</div>
</article>

<article class="doc-entry" id="v-err-missing">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-missing</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-err-missing" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Operation status: target key does not exist or has expired.

</div>
</article>

<article class="doc-entry" id="v-err-not-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-not-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-err-not-int" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Operation status: value is not a valid base-10 signed 64-bit integer.

</div>
</article>

<article class="doc-entry" id="v-err-oob">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-oob</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-err-oob" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Operation status: key/value exceeds scratch or WAL framing bounds.

</div>
</article>

<article class="doc-entry" id="v-err-overflow">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-overflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-err-overflow" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Operation status: signed 64-bit integer arithmetic overflow or underflow.

</div>
</article>

<article class="doc-entry" id="v-format-i64-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-i64-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-format-i64-dma" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L582" title="View source at line 582">Source</a></span></div>
<div class="doc-body">

Format signed 64-bit integer `val` as ASCII decimal bytes at `dst`
(requires >= 20 bytes), returning byte length (`1..20`, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-get-miss">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">get-miss</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-GetResult" title="store/kv/engine.GetResult">GetResult</a></code><span class="doc-sig-links"><a href="#v-get-miss" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L375" title="View source at line 375">Source</a></span></div>
<div class="doc-body">

Construct a cache-miss `KvGetResult`.

</div>
</article>

<article class="doc-entry" id="v-hash-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hash-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-hash-dma" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

Fast 64-bit wyhash over `key-len` raw DMA bytes at `key-addr` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-int-err">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code><span class="doc-sig-links"><a href="#v-int-err" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L387" title="View source at line 387">Source</a></span></div>
<div class="doc-body">

Construct a failed `KvIntResult` with status code `code`.

</div>
</article>

<article class="doc-entry" id="v-int-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code><span class="doc-sig-links"><a href="#v-int-ok" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L381" title="View source at line 381">Source</a></span></div>
<div class="doc-body">

Construct a successful `KvIntResult`.

</div>
</article>

<article class="doc-entry" id="v-invalid-off">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">invalid-off</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-invalid-off" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Sentinel `U32` index/offset representing "not found" or exhausted arena.

</div>
</article>

<article class="doc-entry" id="v-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-ok" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Operation status: success.

</div>
</article>

<article class="doc-entry" id="v-owner-core">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">owner-core</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-owner-core" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L450" title="View source at line 450">Source</a></span></div>
<div class="doc-body">

Deterministic shard routing (`wyhash(key) mod num-cores`) over raw key
DMA bytes at `(key-addr, key-len)` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-owner-core-hash">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">owner-core-hash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-owner-core-hash" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L433" title="View source at line 433">Source</a></span></div>
<div class="doc-body">

Pure deterministic shard routing from a 64-bit key hash to `[0, num-cores)`.

</div>
</article>

<article class="doc-entry" id="v-parse-i64-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-i64-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code><span class="doc-sig-links"><a href="#v-parse-i64-dma" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L524" title="View source at line 524">Source</a></span></div>
<div class="doc-body">

Parse a strict base-10 signed 64-bit integer from raw DMA bytes (`#[no-alloc]`).
Accepts optional leading `'-'` followed by 1+ ASCII digits; rejects spaces,
trailing characters, and out-of-range values.

</div>
</article>

<article class="doc-entry" id="v-shard-arena-cap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-arena-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shard-arena-cap" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1020" title="View source at line 1020">Source</a></span></div>
<div class="doc-body">

Return the total capacity in bytes of the flat DMA arena (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-arena-used">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-arena-used</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shard-arena-used" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1014" title="View source at line 1014">Source</a></span></div>
<div class="doc-body">

Return the high-water bump offset in bytes inside the flat DMA arena (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-capacity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-capacity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shard-capacity" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L984" title="View source at line 984">Source</a></span></div>
<div class="doc-body">

Return the SwissTable slot capacity of `sh` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-core-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-core-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a></code><span class="doc-sig-links"><a href="#v-shard-core-id" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1039" title="View source at line 1039">Source</a></span></div>
<div class="doc-body">

Return the owning `CoreId` of `sh` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-decr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-decr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code><span class="doc-sig-links"><a href="#v-shard-decr" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1289" title="View source at line 1289">Source</a></span></div>
<div class="doc-body">

Decrement integer value at `(key-addr, key-len)` by `1` (`#[no-alloc]`).
Missing or expired keys start at `0` and become `"-1"`.

</div>
</article>

<article class="doc-entry" id="v-shard-decr-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-decr-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code><span class="doc-sig-links"><a href="#v-shard-decr-wal" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1551" title="View source at line 1551">Source</a></span></div>
<div class="doc-body">

Execute `DECR` on `sh` and log the resulting canonical value + TTL to `wal`.

</div>
</article>

<article class="doc-entry" id="v-shard-del">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-del</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-del" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1376" title="View source at line 1376">Source</a></span></div>
<div class="doc-body">

Delete key `(key-addr, key-len)` and cancel its active `TimerWheel` handle
if any. Returns `1` if a live key was deleted, `0` if missing or expired.

</div>
</article>

<article class="doc-entry" id="v-shard-del-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-del-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-del-raw" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1215" title="View source at line 1215">Source</a></span></div>
<div class="doc-body">

Compile-time `#[no-alloc]` delete of `(key-addr, key-len)` (returns `1`
if a live key was deleted, `0` if missing or already expired).

</div>
</article>

<article class="doc-entry" id="v-shard-del-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-del-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-del-wal" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1532" title="View source at line 1532">Source</a></span></div>
<div class="doc-body">

Execute `DEL` on `sh` and append a binary AOF `DEL` record to `wal` if
a key was deleted.

</div>
</article>

<article class="doc-entry" id="v-shard-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-shard-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L960" title="View source at line 960">Source</a></span></div>
<div class="doc-body">

Destroy `sh`, releasing its `TimerWheel` and unmapping its 4 KiB-aligned
DMA slab. Idempotent.

</div>
</article>

<article class="doc-entry" id="v-shard-exists">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-exists</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-exists" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1149" title="View source at line 1149">Source</a></span></div>
<div class="doc-body">

Check whether key `(key-addr, key-len)` exists and has not expired
(`1` = exists, `0` = missing/expired, `#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-expire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-expire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-expire" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1421" title="View source at line 1421">Source</a></span></div>
<div class="doc-body">

Set/update second TTL `ttl-sec` on an existing live key (`EXPIRE`).
Returns `1` if timeout was set, `0` if key does not exist or already expired.

</div>
</article>

<article class="doc-entry" id="v-shard-expire-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-expire-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-expire-wal" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1563" title="View source at line 1563">Source</a></span></div>
<div class="doc-body">

Execute `EXPIRE` (seconds) on `sh` and append a binary AOF `EXPIRE` record to `wal`.

</div>
</article>

<article class="doc-entry" id="v-shard-expired-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-expired-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shard-expired-count" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1002" title="View source at line 1002">Source</a></span></div>
<div class="doc-body">

Return the cumulative number of keys expired actively or passively (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-GetResult" title="store/kv/engine.GetResult">GetResult</a></code><span class="doc-sig-links"><a href="#v-shard-get" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1127" title="View source at line 1127">Source</a></span></div>
<div class="doc-body">

Look up key `(key-addr, key-len)` on `sh` with passive TTL expiration
enforcement (`#[no-alloc]`). Expired keys are evicted immediately and
never observed.

</div>
</article>

<article class="doc-entry" id="v-shard-incr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-incr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code><span class="doc-sig-links"><a href="#v-shard-incr" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1283" title="View source at line 1283">Source</a></span></div>
<div class="doc-body">

Increment integer value at `(key-addr, key-len)` by `1` (`#[no-alloc]`).
Missing or expired keys start at `0` and become `"1"`.

</div>
</article>

<article class="doc-entry" id="v-shard-incr-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-incr-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-IntResult" title="store/kv/engine.IntResult">IntResult</a></code><span class="doc-sig-links"><a href="#v-shard-incr-wal" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1539" title="View source at line 1539">Source</a></span></div>
<div class="doc-body">

Execute `INCR` on `sh` and log the resulting canonical value + TTL to `wal`.

</div>
</article>

<article class="doc-entry" id="v-shard-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-shard-is-valid" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L976" title="View source at line 976">Source</a></span></div>
<div class="doc-body">

Return `True` iff `sh` holds a live mapped DMA slab (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-live-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-live-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shard-live-count" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L990" title="View source at line 990">Source</a></span></div>
<div class="doc-body">

Return the current number of live keys in `sh` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a></code><span class="doc-sig-links"><a href="#v-shard-new" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L954" title="View source at line 954">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a core-sharded `KvShard` owned by `cid` with
power-of-two `slot-cap` (`>= 16`), flat DMA `arena-bytes` (`>= 4096`),
`TimerWheel` capacity `timer-cap` (`>= 1`), and starting clock `start-now-ms`.

</div>
</article>

<article class="doc-entry" id="v-shard-now-ms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-now-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shard-now-ms" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1026" title="View source at line 1026">Source</a></span></div>
<div class="doc-body">

Return the shard's current monotonic clock in milliseconds (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-ops-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-ops-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shard-ops-count" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1008" title="View source at line 1008">Source</a></span></div>
<div class="doc-body">

Return the cumulative number of KV operations executed on `sh` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-pexpire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-pexpire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-pexpire" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1395" title="View source at line 1395">Source</a></span></div>
<div class="doc-body">

Set/update millisecond TTL `ttl-ms` on an existing live key (`PEXPIRE`).
Returns `1` if timeout was set (or key immediately deleted for `ttl-ms == 0`),
`0` if key does not exist or already expired.

</div>
</article>

<article class="doc-entry" id="v-shard-pttl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-pttl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-shard-pttl" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1157" title="View source at line 1157">Source</a></span></div>
<div class="doc-body">

Return remaining millisecond TTL (`>= 0`), `-1` if persistent, or `-2`
if missing/expired (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-recover-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-recover-wal</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-DiskOps" title="store/wal/engine.DiskOps">DiskOps</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>, <a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-RecoveryReport" title="store/wal/engine.RecoveryReport">RecoveryReport</a></code><span class="doc-sig-links"><a href="#v-shard-recover-wal" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1627" title="View source at line 1627">Source</a></span></div>
<div class="doc-body">

Recover a `KvShard` from a `Store.Wal.Engine` AOF segment `fd` via
two-pass CRC32C-verified `wal-recover-with`, replaying every valid `SET`,
`DEL`, and `EXPIRE` mutation at recovery timestamp `now-ms`.

</div>
</article>

<article class="doc-entry" id="v-shard-replay-wal-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-replay-wal-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-shard-replay-wal-record" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1577" title="View source at line 1577">Source</a></span></div>
<div class="doc-body">

Decode and replay a single validated binary AOF record from `(payload-addr, payload-len)`
into `sh` at recovery timestamp `now-ms`.

</div>
</article>

<article class="doc-entry" id="v-shard-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-set" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1323" title="View source at line 1323">Source</a></span></div>
<div class="doc-body">

Set persistent key `(key-addr, key-len) -> (val-addr, val-len)`,
cancelling any previously scheduled `TimerWheel` TTL timer.

</div>
</article>

<article class="doc-entry" id="v-shard-set-ex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-set-ex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-set-ex" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1370" title="View source at line 1370">Source</a></span></div>
<div class="doc-body">

Set key with second TTL `ttl-sec` (`SET key val EX ttl-sec`).

</div>
</article>

<article class="doc-entry" id="v-shard-set-now-ms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-set-now-ms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-shard-set-now-ms" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1032" title="View source at line 1032">Source</a></span></div>
<div class="doc-body">

Update the shard's cached monotonic clock in milliseconds (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-set-px">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-set-px</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-set-px" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1347" title="View source at line 1347">Source</a></span></div>
<div class="doc-body">

Set key with millisecond TTL `ttl-ms` (`SET key val PX ttl-ms`).
If `ttl-ms == 0`, key expires immediately (deleted if present).

</div>
</article>

<article class="doc-entry" id="v-shard-set-px-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-set-px-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shard-set-px-wal" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1518" title="View source at line 1518">Source</a></span></div>
<div class="doc-body">

Execute `SET ... PX ttl-ms` on `sh` and append a binary AOF record to `wal`.

</div>
</article>

<article class="doc-entry" id="v-shard-set-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-set-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-shard-set-raw" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1192" title="View source at line 1192">Source</a></span></div>
<div class="doc-body">

Compile-time `#[no-alloc]` upsert of `(key-addr, key-len) -> (val-addr, val-len)`
clearing any TTL metadata (bumps `slot-gen` so stale wheel timers become no-ops).
Returns `kv-ok` or `kv-err-full`.

</div>
</article>

<article class="doc-entry" id="v-shard-set-wal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-set-wal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shard-set-wal" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1511" title="View source at line 1511">Source</a></span></div>
<div class="doc-body">

Execute `SET` on `sh` and append a binary AOF record to `wal`.
Returns pending WAL LSN (`0` on shard error or full WAL batch).

</div>
</article>

<article class="doc-entry" id="v-shard-tick">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shard-tick" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1454" title="View source at line 1454">Source</a></span></div>
<div class="doc-body">

Advance `sh`'s clock and integrated `TimerWheel` to `now-ms`, actively
expiring every due key in O(1) amortized time. Returns count of keys evicted.

</div>
</article>

<article class="doc-entry" id="v-shard-timers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-timers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-Wheel" title="engine/timer.Wheel">Wheel</a></code><span class="doc-sig-links"><a href="#v-shard-timers" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1045" title="View source at line 1045">Source</a></span></div>
<div class="doc-body">

Return the integrated `TimerWheel` handle owned by `sh` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-tombstone-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-tombstone-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shard-tombstone-count" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L996" title="View source at line 996">Source</a></span></div>
<div class="doc-body">

Return the current number of SwissTable tombstones (`0xFE`) in `sh` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-shard-ttl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shard-ttl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-shard-ttl" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1180" title="View source at line 1180">Source</a></span></div>
<div class="doc-body">

Return remaining TTL in seconds (`>= 0`), `-1` if persistent, or `-2`
if missing/expired (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-wal-log-del">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wal-log-del</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wal-log-del" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1485" title="View source at line 1485">Source</a></span></div>
<div class="doc-body">

Encode a binary AOF `DEL` record (`[op:1][pad:3][klen:4][key]`) and stage
it into `wal` via `wal-append-dma` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-wal-log-expire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wal-log-expire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wal-log-expire" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1498" title="View source at line 1498">Source</a></span></div>
<div class="doc-body">

Encode a binary AOF `EXPIRE` record (`[op:1][pad:3][klen:4][exp:8][key]`)
and stage it into `wal` via `wal-append-dma` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-wal-log-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wal-log-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/engine/#t-Engine" title="store/wal/engine.Engine">Engine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wal-log-set" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L1469" title="View source at line 1469">Source</a></span></div>
<div class="doc-body">

Encode a binary AOF `SET` record (`[op:1][pad:3][klen:4][vlen:4][exp:8][key][val]`)
into `scratch` (`scratch-cap` bytes) and stage it into `wal` via `wal-append-dma` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-wal-op-del">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wal-op-del</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-wal-op-del" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Binary WAL AOF opcode for `DEL` key deletion.

</div>
</article>

<article class="doc-entry" id="v-wal-op-expire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wal-op-expire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-wal-op-expire" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Binary WAL AOF opcode for `EXPIRE` / `PEXPIRE` deadline update.

</div>
</article>

<article class="doc-entry" id="v-wal-op-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wal-op-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-wal-op-set" title="Permalink">#</a><a href="/packages/stdlib/store/kv/engine/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Binary WAL AOF opcode for `SET` / `INCR` / `DECR` state mutation.

</div>
</article>
