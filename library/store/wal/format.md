# store/wal/format

Zero-allocation (`#[no-alloc]`) 4 KiB-aligned on-disk Write-Ahead Log (WAL) format with hash-chained, hardware-accelerated LRAT-verified Castagnoli CRC32C integrity protection (`store/wal/format`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/wal/format</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/wal/format/source/">View source</a><a href="/packages/search/?q=%2Bstore/wal/format">Search module</a><a href="/reference-sources/store/wal/format.cinch" download="format.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/wide](../../data/wide.md), [engine/simd/crc32c](../../engine/simd/crc32c.md), [prim/atomic](../../prim/atomic.md), [prim/simd-ext](../../prim/simd-ext.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation (`#[no-alloc]`) 4 KiB-aligned on-disk Write-Ahead Log
(WAL) format with hash-chained, hardware-accelerated LRAT-verified Castagnoli
CRC32C integrity protection (`Store.Wal.Format`).

On-disk segment geometry (compatible with both Linux `O_DIRECT` and macOS
`F_NOCACHE` direct storage I/O):
  * **Block 0 (`0 .. 4096`)**: 4096-byte Segment Header carrying magic
    `"CNCHWAL1"`, format version, sector size (`4096`), `segment-id`,
    `first-lsn`, initial chain seed (`init-chain-crc`), writer `epoch`,
    and `header-crc32c` followed by zero padding through byte `4096`.
  * **Data Blocks (`4096, 8192, ...`)**: 4 KiB-aligned group-commit write
    units containing 8-byte-aligned variable-length records, each prefixed by
    an exact 32-byte `#[repr(C, value)]` `WalRecordHeader`.
  * **Hash-chained CRC32C**: Every record folds its header fields, the
    immediately preceding record's `prev-chain-crc`, and its raw payload
    through `Engine.Simd.Crc32c` / `Prim.SimdExt.hw-crc32c-*`, guaranteeing
    100% detection of 512B/4 KiB torn writes, reordered blocks, stale
    recycled-segment tails, and silent single-bit flips.

</details>

<details class="doc-synopsis"><summary>Synopsis (42 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BlockScan">BlockScan</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockScan</strong></code></li><li><a class="syn-name" href="#t-RecordHeader">RecordHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordHeader</strong></code></li><li><a class="syn-name" href="#t-SegmentHeader">SegmentHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SegmentHeader</strong></code></li><li><a class="syn-name" href="#v-align4k">align4k</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">align4k</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-align4k-u32">align4k-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">align4k-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-align8-u32">align8-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">align8-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-compute-record-crc-raw">compute-record-crc-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compute-record-crc-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-copy-dma">copy-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">copy-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-crc32c-raw">crc32c-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crc32c-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-flag-checkpoint">flag-checkpoint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-checkpoint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-flag-data">flag-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-flag-pad">flag-pad</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-pad</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-format-block-raw">format-block-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-block-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-format-version">format-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-initial-chain-seed">initial-chain-seed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">initial-chain-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-is-aligned4k">is-aligned4k</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-aligned4k</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-zero-dma">is-zero-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-read-record-header-raw">read-record-header-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-record-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-RecordHeader" title="store/wal/format.RecordHeader">RecordHeader</a></code></li><li><a class="syn-name" href="#v-read-segment-header-raw">read-segment-header-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-segment-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-SegmentHeader" title="store/wal/format.SegmentHeader">SegmentHeader</a></code></li><li><a class="syn-name" href="#v-record-header-size">record-header-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-record-magic">record-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-record-total-len">record-total-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-total-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-scan-block-raw">scan-block-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-block-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-BlockScan" title="store/wal/format.BlockScan">BlockScan</a></code></li><li><a class="syn-name" href="#v-sector-size">sector-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sector-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sector-size-u64">sector-size-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sector-size-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-segment-header-crc">segment-header-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">segment-header-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-segment-header-size">segment-header-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">segment-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-segment-magic-hi">segment-magic-hi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">segment-magic-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-segment-magic-lo">segment-magic-lo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">segment-magic-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-chain">status-bad-chain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-chain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-crc">status-bad-crc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-lsn">status-bad-lsn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-lsn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-magic">status-bad-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-bad-tail">status-bad-tail</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-bad-tail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-eof">status-eof</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-ok">status-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-status-truncated">status-truncated</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-validate-record-raw">validate-record-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-record-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-validate-segment-header-raw">validate-segment-header-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-segment-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-record-raw">write-record-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-record-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-write-segment-header-raw">write-segment-header-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-segment-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-zero-dma">zero-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BlockScan">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockScan</strong></code><span class="doc-sig-links"><a href="#t-BlockScan" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L269" title="View source at line 269">Source</a></span></div>
<div class="doc-body">

Zero-allocation result of validating an entire 4 KiB WAL data block.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BlockScan"><code><strong class="tok-constructor">BlockScan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-BlockScan" title="store/wal/format.BlockScan">BlockScan</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">scan-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Status code (wal-status-ok, wal-status-eof, or error code &gt;= 2).</div></li><li><code><span class="tok-variable">scan-records</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of valid records discovered in this block.</div></li><li><code><span class="tok-variable">scan-last-lsn</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Highest validated LSN at the end of this block (unchanged if 0 records).</div></li><li><code><span class="tok-variable">scan-last-crc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Final hash-chain CRC32C at the end of this block.</div></li><li><code><span class="tok-variable">scan-valid-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total validated record byte span inside this block (&lt;= block-len).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RecordHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordHeader</strong></code><span class="doc-sig-links"><a href="#t-RecordHeader" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Exact 32-byte `#[repr(C, value)]` WAL record frame header.

On-disk little-endian layout (32 bytes, naturally 8-byte aligned):
  * `+0 ` : `wal-magic`          (`U32` = `0x57414C52`)
  * `+4 ` : `wal-flags`          (`U16`)
  * `+6 ` : `wal-reserved`       (`U16`)
  * `+8 ` : `wal-lsn`            (`U64`)
  * `+16` : `wal-prev-chain-crc` (`U32`)
  * `+20` : `wal-payload-len`    (`U32`)
  * `+24` : `wal-record-crc32c`  (`U32`)
  * `+28` : `wal-epoch`          (`U32`)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RecordHeader"><code><strong class="tok-constructor">RecordHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-RecordHeader" title="store/wal/format.RecordHeader">RecordHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">wal-magic</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Record magic (0x57414C52).</div></li><li><code><span class="tok-variable">wal-flags</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Record type/modifier flags (wal-flag-data, wal-flag-pad, ...).</div></li><li><code><span class="tok-variable">wal-reserved</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Reserved zero bytes for 8-byte alignment.</div></li><li><code><span class="tok-variable">wal-lsn</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Monotonically increasing 64-bit Log Sequence Number (&gt;= 1).</div></li><li><code><span class="tok-variable">wal-prev-chain-crc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">wal-record-crc32c of the immediately preceding record (or segment seed).</div></li><li><code><span class="tok-variable">wal-payload-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Payload length in bytes immediately following this 32-byte header.</div></li><li><code><span class="tok-variable">wal-record-crc32c</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Hash-chained Castagnoli CRC32C over header fields + prev-chain-crc + payload.</div></li><li><code><span class="tok-variable">wal-epoch</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Writer epoch stamping this record.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SegmentHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SegmentHeader</strong></code><span class="doc-sig-links"><a href="#t-SegmentHeader" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">

Decoded 48-byte metadata prefix of a 4096-byte WAL Segment Header block.

On-disk little-endian layout (bytes `0..48`, followed by zeroes `48..4096`):
  * `+0 ` : `seg-magic-lo`   (`U32` = `0x48434E43`, `"CNCH"`)
  * `+4 ` : `seg-magic-hi`   (`U32` = `0x314C4157`, `"WAL1"`)
  * `+8 ` : `seg-version`    (`U32` = `1`)
  * `+12` : `seg-sector-size`(`U32` = `4096`)
  * `+16` : `seg-id`         (`U64`)
  * `+24` : `seg-first-lsn`  (`U64`)
  * `+32` : `seg-init-crc`   (`U32`)
  * `+36` : `seg-epoch`      (`U32`)
  * `+40` : `seg-header-crc` (`U32`, CRC32C over bytes `0..40`)
  * `+44` : `seg-reserved`   (`U32` = `0`)

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SegmentHeader"><code><strong class="tok-constructor">SegmentHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-SegmentHeader" title="store/wal/format.SegmentHeader">SegmentHeader</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">magic-lo</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Lower 32 bits of &quot;CNCHWAL1&quot; magic.</div></li><li><code><span class="tok-variable">magic-hi</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Upper 32 bits of &quot;CNCHWAL1&quot; magic.</div></li><li><code><span class="tok-variable">version</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Format version (1).</div></li><li><code><span class="tok-variable">sector-size</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Direct-I/O sector size in bytes (4096).</div></li><li><code><span class="tok-variable">id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Monotonic segment identifier (0, 1, 2, ...).</div></li><li><code><span class="tok-variable">first-lsn</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">First expected record LSN in this segment (&gt;= 1).</div></li><li><code><span class="tok-variable">init-crc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Initial hash-chain CRC32C seed for the first record in this segment.</div></li><li><code><span class="tok-variable">epoch</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Writer epoch associated with this segment.</div></li><li><code><span class="tok-variable">header-crc</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Finalized Castagnoli CRC32C over header bytes 0..40.</div></li><li><code><span class="tok-variable">reserved</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Reserved zero field for 8-byte alignment.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-align4k">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">align4k</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-align4k" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

Round `n` up to the next 4096-byte direct-I/O sector boundary (`0 -> 0`).

</div>
</article>

<article class="doc-entry" id="v-align4k-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">align4k-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-align4k-u32" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L295" title="View source at line 295">Source</a></span></div>
<div class="doc-body">

Round a 32-bit byte length up to the next 4096-byte boundary (`0 -> 0`).

</div>
</article>

<article class="doc-entry" id="v-align8-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">align8-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-align8-u32" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Round a 32-bit length up to an 8-byte alignment boundary so every record
header's `U64` LSN stays naturally 8-byte aligned.

</div>
</article>

<article class="doc-entry" id="v-compute-record-crc-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compute-record-crc-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compute-record-crc-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

Compute the hash-chained Castagnoli CRC32C over all authenticated header
fields (`magic`, `flags`, `reserved`, `lsn`, `prev-chain-crc`,
`payload-len`, `epoch`) plus `payload-len` raw DMA payload bytes at
`payload-addr`.

</div>
</article>

<article class="doc-entry" id="v-copy-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">copy-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-copy-dma" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L391" title="View source at line 391">Source</a></span></div>
<div class="doc-body">

Copy `len` raw bytes from `src` to `dst` using 64B SIMD loads/stores (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-crc32c-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crc32c-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-crc32c-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

Compute finalized Castagnoli CRC32C over `len` raw DMA bytes at `addr`
using `Engine.Simd.Crc32c.crc32c-update-dma` (backed by LRAT-verified
`Prim.SimdExt.hw-crc32c-*` hardware instructions).

</div>
</article>

<article class="doc-entry" id="v-flag-checkpoint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-checkpoint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-flag-checkpoint" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

Record flag for a checkpoint/rotation metadata marker (`2`).

</div>
</article>

<article class="doc-entry" id="v-flag-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-flag-data" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Record flag for a standard WAL data entry (`0`).

</div>
</article>

<article class="doc-entry" id="v-flag-pad">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-pad</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-flag-pad" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Record flag for a padding/alignment marker (`1`).

</div>
</article>

<article class="doc-entry" id="v-format-block-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-block-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-format-block-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L625" title="View source at line 625">Source</a></span></div>
<div class="doc-body">

Pad a staged DMA batch buffer (`used-bytes` written out of `buf-cap`) to
the next 4 KiB (`4096`-byte) direct-I/O boundary by zero-filling the tail
bytes `[used-bytes .. aligned-len)`.
Returns the 4 KiB-aligned write length (`0` if `used-bytes == 0` or if
`aligned-len > buf-cap`).

</div>
</article>

<article class="doc-entry" id="v-format-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-format-version" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

On-disk WAL format version (`1`).

</div>
</article>

<article class="doc-entry" id="v-initial-chain-seed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">initial-chain-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-initial-chain-seed" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Deterministic non-zero initial chain CRC seed for segment 0.

</div>
</article>

<article class="doc-entry" id="v-is-aligned4k">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-aligned4k</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-aligned4k" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

Return `True` iff `n` is a multiple of `4096` bytes.

</div>
</article>

<article class="doc-entry" id="v-is-zero-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-zero-dma" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

Return `True` iff all `len` raw DMA bytes starting at `addr` are `0x00`.

</div>
</article>

<article class="doc-entry" id="v-read-record-header-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-record-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-RecordHeader" title="store/wal/format.RecordHeader">RecordHeader</a></code><span class="doc-sig-links"><a href="#v-read-record-header-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L606" title="View source at line 606">Source</a></span></div>
<div class="doc-body">

Decode a 32-byte `WalRecordHeader` from raw DMA address `src-addr`.

</div>
</article>

<article class="doc-entry" id="v-read-segment-header-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-segment-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-SegmentHeader" title="store/wal/format.SegmentHeader">SegmentHeader</a></code><span class="doc-sig-links"><a href="#v-read-segment-header-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L518" title="View source at line 518">Source</a></span></div>
<div class="doc-body">

Decode a 48-byte `WalSegmentHeader` from raw DMA address `src-addr`.

</div>
</article>

<article class="doc-entry" id="v-record-header-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-record-header-size" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

Size of the fixed-width `WalRecordHeader` frame header (`32` bytes).

</div>
</article>

<article class="doc-entry" id="v-record-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-record-magic" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

32-bit record frame magic (`0x57414C52`, `"WALR"`).

</div>
</article>

<article class="doc-entry" id="v-record-total-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-total-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-record-total-len" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

Total framed size on disk (`32 + payload-len` rounded up to 8 bytes).

</div>
</article>

<article class="doc-entry" id="v-scan-block-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-block-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/wal/format/#t-BlockScan" title="store/wal/format.BlockScan">BlockScan</a></code><span class="doc-sig-links"><a href="#v-scan-block-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L721" title="View source at line 721">Source</a></span></div>
<div class="doc-body">

Atomically validate an entire 4 KiB WAL block (`block-len` bytes, multiple
of `4096`) against `(expected-lsn, expected-prev-crc)`.
Returns `WalBlockScan` with `scan-status == wal-status-ok` iff every record
in the block passes magic, contiguous LSN, hash-chain CRC, and payload
CRC32C checks AND every trailing padding byte in the block is `0x00`.

</div>
</article>

<article class="doc-entry" id="v-sector-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sector-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sector-size" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Mandatory 4 KiB direct-I/O sector/block alignment (`4096` bytes).

</div>
</article>

<article class="doc-entry" id="v-sector-size-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sector-size-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sector-size-u64" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Mandatory 4 KiB direct-I/O sector/block alignment as `U64`.

</div>
</article>

<article class="doc-entry" id="v-segment-header-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">segment-header-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-segment-header-crc" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L455" title="View source at line 455">Source</a></span></div>
<div class="doc-body">

Compute the finalized Castagnoli CRC32C checksum over a Segment Header's
immutable fields (`magic`, `version`, `sector-size`, `segment-id`,
`first-lsn`, `init-crc`, `epoch`).

</div>
</article>

<article class="doc-entry" id="v-segment-header-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">segment-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-segment-header-size" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

Size of the on-disk Segment Header block (`4096` bytes).

</div>
</article>

<article class="doc-entry" id="v-segment-magic-hi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">segment-magic-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-segment-magic-hi" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Upper 4 bytes of ASCII segment magic `"CNCHWAL1"` (`"WAL1"` LE = `0x314C4157`).

</div>
</article>

<article class="doc-entry" id="v-segment-magic-lo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">segment-magic-lo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-segment-magic-lo" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Lower 4 bytes of ASCII segment magic `"CNCHWAL1"` (`"CNCH"` LE = `0x48434E43`).

</div>
</article>

<article class="doc-entry" id="v-status-bad-chain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-chain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-chain" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Validation status: `prev-chain-crc` does not match previous record CRC.

</div>
</article>

<article class="doc-entry" id="v-status-bad-crc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-crc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-crc" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Validation status: Castagnoli CRC32C checksum mismatch (torn write or bit-flip).

</div>
</article>

<article class="doc-entry" id="v-status-bad-lsn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-lsn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-lsn" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Validation status: non-monotonic or gapped LSN detected.

</div>
</article>

<article class="doc-entry" id="v-status-bad-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-magic" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Validation status: frame or segment magic mismatch.

</div>
</article>

<article class="doc-entry" id="v-status-bad-tail">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-bad-tail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-bad-tail" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Validation status: non-zero garbage bytes found in 4 KiB block padding tail.

</div>
</article>

<article class="doc-entry" id="v-status-eof">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-eof" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Validation status: encountered clean zeroed end-of-block / end-of-log.

</div>
</article>

<article class="doc-entry" id="v-status-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-ok" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Validation status: record or header is completely valid.

</div>
</article>

<article class="doc-entry" id="v-status-truncated">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-status-truncated" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Validation status: payload length exceeds remaining block/buffer bounds.

</div>
</article>

<article class="doc-entry" id="v-validate-record-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-record-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-validate-record-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L648" title="View source at line 648">Source</a></span></div>
<div class="doc-body">

Validate one WAL record starting at `rec-addr` with `avail-bytes`
remaining in its block, verifying:
  1. Magic == `0x57414C52` (`0` returns `wal-status-eof`).
  2. `reserved == 0` and framed record length `<= avail-bytes`.
  3. Exact contiguous `lsn == expected-lsn`.
  4. Exact hash-chain linkage `prev-chain-crc == expected-prev-crc`.
  5. Recomputed Castagnoli CRC32C over header + `prev-chain-crc` + payload
     matches `record-crc32c`, and 8-byte alignment pad bytes are `0`.
Returns `wal-status-ok` (`0`) or a specific error code.

</div>
</article>

<article class="doc-entry" id="v-validate-segment-header-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-segment-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-validate-segment-header-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L538" title="View source at line 538">Source</a></span></div>
<div class="doc-body">

Validate a 4096-byte Segment Header block at `src-addr`.
Verifies magic `"CNCHWAL1"`, format version `1`, sector size `4096`,
non-zero `first-lsn`, reserved field `0`, Castagnoli `header-crc32c`,
and clean zero padding across bytes `48..4096`.
Returns `wal-status-ok` (`0`) or a non-zero error status.

</div>
</article>

<article class="doc-entry" id="v-write-record-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-record-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-record-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L565" title="View source at line 565">Source</a></span></div>
<div class="doc-body">

Encode a single WAL record (32B `WalRecordHeader` + `payload-len` bytes
copied from `payload-addr` + 8-byte alignment zero-padding) into `dst-addr`.
Returns the computed `record-crc32c` (to chain into the next record's
`prev-chain-crc`). Caller must ensure `dst-addr` has at least
`wal-record-total-len payload-len` bytes of space.

</div>
</article>

<article class="doc-entry" id="v-write-segment-header-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-segment-header-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-write-segment-header-raw" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L499" title="View source at line 499">Source</a></span></div>
<div class="doc-body">

Write a complete 4096-byte WAL Segment Header block at `dst-addr`
(including computed `header-crc32c` and zero padding through byte `4096`).
Returns the computed `header-crc32c`.

</div>
</article>

<article class="doc-entry" id="v-zero-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zero-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-zero-dma" title="Permalink">#</a><a href="/packages/stdlib/store/wal/format/source/#L349" title="View source at line 349">Source</a></span></div>
<div class="doc-body">

Zero-fill `len` bytes at raw DMA address `dst` using 64B SIMD stores (`#[no-alloc]`).

</div>
</article>
