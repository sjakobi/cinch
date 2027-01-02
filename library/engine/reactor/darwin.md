# engine/reactor/darwin

Live macOS `kqueue`, `writev`, `sendfile`, and `F_NOCACHE` reactor backend for the Cinch high-performance engine.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/reactor/darwin</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/reactor/darwin/source/">View source</a><a href="/packages/search/?q=%2Bengine/reactor/darwin">Search module</a><a href="/reference-sources/engine/reactor/darwin.cinch" download="darwin.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/mutable/deque](../../data/mutable/deque.md), [data/mutable/var](../../data/mutable/var.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [engine/mem/dma-pool](../mem/dma-pool.md), [engine/types](../types.md), [prim/atomic](../../prim/atomic.md), [prim/sys/io/darwin](../../prim/sys/io/darwin.md).

<details class="doc-notes"><summary>Module notes</summary>

Live macOS `kqueue`, `writev`, `sendfile`, and `F_NOCACHE` reactor backend
for the Cinch high-performance engine.

Built directly over `Prim.Sys.Io.Darwin`, `Engine.Types`, `Engine.Mem.DmaPool`,
and `Prim.Atomic`, with a single contiguous 4 KiB-aligned DMA slab backing
the `DarwinKevent` changelist, event output buffer, cached tick timestamp,
and syscall scratch slots so steady-state arm/poll/recv/writev ticks perform
zero heap allocations and zero atomic reference-counting traffic.

</details>

<details class="doc-synopsis"><summary>Synopsis (61 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Reactor">Reactor</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reactor</strong></code></li><li><a class="syn-name" href="#v-arm-read">arm-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">arm-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-arm-write">arm-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">arm-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-changelist-cap">changelist-cap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">changelist-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-changelist-len">changelist-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">changelist-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-clock-monotonic-ns">clock-monotonic-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clock-monotonic-ns</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-clock-ops">clock-ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clock-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ClockOps" title="engine/types.ClockOps">ClockOps</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-clock-wall-ns">clock-wall-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clock-wall-ns</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-close-fd">close-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">close-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-cqe-filter">cqe-filter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cqe-filter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code></li><li><a class="syn-name" href="#v-cqe-flags">cqe-flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cqe-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-cqe-is-eof">cqe-is-eof</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cqe-is-eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cqe-is-error">cqe-is-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cqe-is-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cqe-is-read">cqe-is-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cqe-is-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cqe-is-write">cqe-is-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cqe-is-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-disarm">disarm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">disarm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-disarm-read">disarm-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">disarm-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-disarm-write">disarm-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">disarm-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-errno-to-io-error">errno-to-io-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">errno-to-io-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-ev-error">ev-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ev-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-events-cap">events-cap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">events-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-fsync-fd">fsync-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fsync-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-ftruncate-fd">ftruncate-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ftruncate-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code></li><li><a class="syn-name" href="#v-iovec-write">iovec-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">iovec-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-iovec-write-slice">iovec-write-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">iovec-write-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-ipv4-any">ipv4-any</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ipv4-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-ipv4-loopback">ipv4-loopback</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ipv4-loopback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-ipv4-pack">ipv4-pack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ipv4-pack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-kq-fd">kq-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kq-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-load-completion">load-completion</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">load-completion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a></code></li><li><a class="syn-name" href="#v-now-ns">now-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">now-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-open-direct">open-direct</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-direct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-ops">ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ReactorOps" title="engine/types.ReactorOps">ReactorOps</a> <span class="tok-variable">r</span></code></li><li><a class="syn-name" href="#v-poll">poll</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">poll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-pread-dma">pread-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pread-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-pread-slice">pread-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pread-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-pwrite-dma">pwrite-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pwrite-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-pwrite-slice">pwrite-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pwrite-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-readv-dma">readv-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">readv-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-recv-dma">recv-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recv-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-recv-slice">recv-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">recv-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-send-dma">send-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">send-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-send-slice">send-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">send-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-sendfile-dma">sendfile-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sendfile-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sendfile-fd">sendfile-fd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sendfile-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-so-nosigpipe">so-nosigpipe</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">so-nosigpipe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-sockaddr-read-ip-dma">sockaddr-read-ip-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sockaddr-read-ip-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sockaddr-read-port-dma">sockaddr-read-port-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sockaddr-read-port-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-sockaddr-write-dma">sockaddr-write-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sockaddr-write-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-store-completion">store-completion</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">store-completion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-tcp-accept-nonblock">tcp-accept-nonblock</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tcp-accept-nonblock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-tcp-connect-nonblock">tcp-connect-nonblock</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tcp-connect-nonblock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-tcp-connect-nonblock-v6">tcp-connect-nonblock-v6</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tcp-connect-nonblock-v6</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li><li><a class="syn-name" href="#v-tcp-listen-reuseport">tcp-listen-reuseport</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tcp-listen-reuseport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code></li><li><a class="syn-name" href="#v-tcp-listen-reuseport-v6">tcp-listen-reuseport-v6</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tcp-listen-reuseport-v6</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code></li><li><a class="syn-name" href="#v-udp-bind-reuseport">udp-bind-reuseport</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">udp-bind-reuseport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code></li><li><a class="syn-name" href="#v-udp-recvfrom-dma">udp-recvfrom-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">udp-recvfrom-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-udp-sendto-dma">udp-sendto-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">udp-sendto-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-writev-dma">writev-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writev-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Reactor">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reactor</strong></code><span class="doc-sig-links"><a href="#t-Reactor" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L338" title="View source at line 338">Source</a></span></div>
<div class="doc-body">

Live macOS `kqueue` reactor handle backed by a single 4 KiB-aligned DMA
slab holding the header, pending `DarwinKevent` changelist, reaped
`DarwinKevent` event array, and `Timespec` scratch slots.

Allocated once in `darwin-reactor-new`; all steady-state arm/disarm/poll
operations mutate the DMA slab in place with zero heap allocations and
zero atomic RC traffic.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Reactor"><code><strong class="tok-constructor">Reactor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">kq-fd</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><div class="doc-child-prose">Underlying kqueue(2) file descriptor.</div></li><li><code><span class="tok-variable">reactor-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Alignment padding word.</div></li><li><code><span class="tok-variable">reactor-hdr-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the reactor's 4 KiB-aligned DMA header slab.</div></li><li><code><span class="tok-variable">changelist-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 32B DarwinKevent changelist array inside the DMA slab.</div></li><li><code><span class="tok-variable">changelist-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Maximum pending changelist entries before polling.</div></li><li><code><span class="tok-variable">events-cap</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Maximum DarwinKevent entries reaped per kevent(2) call.</div></li><li><code><span class="tok-variable">events-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 32B DarwinKevent output array inside the DMA slab.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-arm-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">arm-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-arm-read" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L529" title="View source at line 529">Source</a></span></div>
<div class="doc-body">

Queue an edge-triggered (`EV_ADD | EV_ENABLE | EV_CLEAR`) `EVFILT_READ`
registration for `fd` correlated with `tok`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-arm-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">arm-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoToken" title="engine/types.IoToken">IoToken</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-arm-write" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L537" title="View source at line 537">Source</a></span></div>
<div class="doc-body">

Queue an edge-triggered (`EV_ADD | EV_ENABLE | EV_CLEAR`) `EVFILT_WRITE`
registration for `fd` correlated with `tok`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-changelist-cap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">changelist-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-changelist-cap" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L370" title="View source at line 370">Source</a></span></div>
<div class="doc-body">

Return the changelist capacity in `DarwinKevent` entries.

</div>
</article>

<article class="doc-entry" id="v-changelist-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">changelist-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-changelist-len" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

Return the current number of queued changelist entries awaiting submission.

</div>
</article>

<article class="doc-entry" id="v-clock-monotonic-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clock-monotonic-ns</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-clock-monotonic-ns" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1153" title="View source at line 1153">Source</a></span></div>
<div class="doc-body">

Read the monotonic clock in nanoseconds. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-clock-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clock-ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ClockOps" title="engine/types.ClockOps">ClockOps</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-clock-ops" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1405" title="View source at line 1405">Source</a></span></div>
<div class="doc-body">

Build an `Engine.Types.ClockOps r` capability dictionary backed by live
macOS monotonic and wall-clock timestamps.

</div>
</article>

<article class="doc-entry" id="v-clock-wall-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clock-wall-ns</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-clock-wall-ns" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1160" title="View source at line 1160">Source</a></span></div>
<div class="doc-body">

Read the wall-clock Unix epoch timestamp in nanoseconds. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-close-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">close-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-close-fd" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L982" title="View source at line 982">Source</a></span></div>
<div class="doc-body">

Close an OS file or socket descriptor.

</div>
</article>

<article class="doc-entry" id="v-cqe-filter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cqe-filter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code><span class="doc-sig-links"><a href="#v-cqe-filter" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L390" title="View source at line 390">Source</a></span></div>
<div class="doc-body">

Extract the Darwin kqueue filter (`EVFILT_READ = -1`, `EVFILT_WRITE = -2`)
from a `Completion.cqe-flags` word produced by `darwin-reactor-poll`.

</div>
</article>

<article class="doc-entry" id="v-cqe-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cqe-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-cqe-flags" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Extract the Darwin kqueue flags (`EV_EOF`, `EV_ERROR`, `EV_CLEAR`, ...)
from a `Completion.cqe-flags` word produced by `darwin-reactor-poll`.

</div>
</article>

<article class="doc-entry" id="v-cqe-is-eof">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cqe-is-eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cqe-is-eof" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

True when `cqe` carries Darwin's `EV_EOF` (`0x8000`) flag.

</div>
</article>

<article class="doc-entry" id="v-cqe-is-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cqe-is-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cqe-is-error" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L421" title="View source at line 421">Source</a></span></div>
<div class="doc-body">

True when `cqe` carries Darwin's `EV_ERROR` (`0x4000`) flag.

</div>
</article>

<article class="doc-entry" id="v-cqe-is-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cqe-is-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cqe-is-read" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L403" title="View source at line 403">Source</a></span></div>
<div class="doc-body">

True when `cqe` reports an `EVFILT_READ` readiness completion.

</div>
</article>

<article class="doc-entry" id="v-cqe-is-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cqe-is-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cqe-is-write" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

True when `cqe` reports an `EVFILT_WRITE` readiness completion.

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Close the reactor's `kqueue(2)` descriptor and unmap its DMA slab.
Idempotent on already-destroyed handles.

</div>
</article>

<article class="doc-entry" id="v-disarm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">disarm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-disarm" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L560" title="View source at line 560">Source</a></span></div>
<div class="doc-body">

Queue `EV_DELETE` for both `EVFILT_READ` and `EVFILT_WRITE` on `fd`.
Harmless `ENOENT` replies for filters that were not armed are suppressed
during `darwin-reactor-poll`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-disarm-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">disarm-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-disarm-read" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L544" title="View source at line 544">Source</a></span></div>
<div class="doc-body">

Queue `EV_DELETE` for `EVFILT_READ` on `fd`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-disarm-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">disarm-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-disarm-write" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Queue `EV_DELETE` for `EVFILT_WRITE` on `fd`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-errno-to-io-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">errno-to-io-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-errno-to-io-error" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L269" title="View source at line 269">Source</a></span></div>
<div class="doc-body">

Convert a positive Darwin `errno` into `Engine.Types.IoError`.

</div>
</article>

<article class="doc-entry" id="v-ev-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ev-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-ev-error" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Darwin `EV_ERROR` (`0x4000`) kevent flag bit.

</div>
</article>

<article class="doc-entry" id="v-events-cap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">events-cap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-events-cap" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L376" title="View source at line 376">Source</a></span></div>
<div class="doc-body">

Return the event output buffer capacity in `DarwinKevent` entries.

</div>
</article>

<article class="doc-entry" id="v-fsync-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fsync-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-fsync-fd" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1134" title="View source at line 1134">Source</a></span></div>
<div class="doc-body">

Flush file data and metadata to durable storage via `fsync(2)`.

</div>
</article>

<article class="doc-entry" id="v-ftruncate-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ftruncate-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a></code><span class="doc-sig-links"><a href="#v-ftruncate-fd" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1143" title="View source at line 1143">Source</a></span></div>
<div class="doc-body">

Resize an open file descriptor to `len` bytes via `ftruncate(2)`.

</div>
</article>

<article class="doc-entry" id="v-iovec-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">iovec-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-iovec-write" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L678" title="View source at line 678">Source</a></span></div>
<div class="doc-body">

Write one 16-byte POSIX `struct iovec` at slot `idx` of a DMA array at `iov-addr`.

</div>
</article>

<article class="doc-entry" id="v-iovec-write-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">iovec-write-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-iovec-write-slice" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L686" title="View source at line 686">Source</a></span></div>
<div class="doc-body">

Write one 16-byte `struct iovec` from an `Engine.Mem.DmaPool.DmaSlice`.

</div>
</article>

<article class="doc-entry" id="v-ipv4-any">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ipv4-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ipv4-any" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Host-order IPv4 wildcard address `0.0.0.0`.

</div>
</article>

<article class="doc-entry" id="v-ipv4-loopback">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ipv4-loopback</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ipv4-loopback" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Host-order IPv4 loopback address `127.0.0.1` (`0x7F000001`).

</div>
</article>

<article class="doc-entry" id="v-ipv4-pack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ipv4-pack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ipv4-pack" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Pack four IPv4 octets `a.b.c.d` into a host-order `U32`.

</div>
</article>

<article class="doc-entry" id="v-kq-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kq-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-kq-fd" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L357" title="View source at line 357">Source</a></span></div>
<div class="doc-body">

Return the underlying `kqueue(2)` file descriptor wrapped as `Fd`.

</div>
</article>

<article class="doc-entry" id="v-load-completion">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">load-completion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a></code><span class="doc-sig-links"><a href="#v-load-completion" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L586" title="View source at line 586">Source</a></span></div>
<div class="doc-body">

Load the `idx`-th 16-byte `Completion` from a DMA buffer at `base-addr`.
Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Allocate and initialize a new `DarwinReactor` with a `kqueue(2)` descriptor
and DMA-backed changelist and event arrays (minimum 256 event slots).

</div>
</article>

<article class="doc-entry" id="v-now-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">now-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-now-ns" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L381" title="View source at line 381">Source</a></span></div>
<div class="doc-body">

Return the cached monotonic timestamp (nanoseconds) refreshed on each poll.

</div>
</article>

<article class="doc-entry" id="v-open-direct">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-direct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-open-direct" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1093" title="View source at line 1093">Source</a></span></div>
<div class="doc-body">

Open a file at `path` with POSIX `flags` (e.g. `o-rdwr | o-creat | o-trunc`)
and enable macOS `F_NOCACHE` via `fcntl(fd, F_NOCACHE, 1)` to bypass the OS
page cache for direct storage I/O.

</div>
</article>

<article class="doc-entry" id="v-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ops</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-ReactorOps" title="engine/types.ReactorOps">ReactorOps</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-ops" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1369" title="View source at line 1369">Source</a></span></div>
<div class="doc-body">

Build an `Engine.Types.ReactorOps r` capability dictionary backed by a
live `DarwinReactor`'s `kqueue` descriptor, allowing zero-drift execution
of generic protocol code across live macOS I/O and `Engine.Sim`.

</div>
</article>

<article class="doc-entry" id="v-poll">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">poll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/darwin/#t-Reactor" title="engine/reactor/darwin.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-poll" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L639" title="View source at line 639">Source</a></span></div>
<div class="doc-body">

Submit all pending changelist entries AND reap up to `max-cqes` ready
completions in a SINGLE `kevent(2)` syscall, writing 16-byte `Completion`
records into `cqe-out-addr` (`cqe-token = udata`, `cqe-res = data`,
`cqe-flags = (flags << 16) | (filter & 0xFFFF)`).

`timeout-ns == 0` performs an immediate non-blocking poll;
`timeout-ns == 0xFFFFFFFFFFFFFFFF` blocks indefinitely; any other value
waits up to `timeout-ns` nanoseconds. Refreshes `darwin-reactor-now-ns`.
Returns the number of `Completion` records written (`>= 0`) or `-errno`.
Zero heap allocations and zero atomic RC traffic.

</div>
</article>

<article class="doc-entry" id="v-pread-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pread-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-pread-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1112" title="View source at line 1112">Source</a></span></div>
<div class="doc-body">

Positioned `pread(2)` directly into DMA address `buf-addr` at file byte `offset`.
Returns bytes read (`>= 0`) or `-errno`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-pread-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pread-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-pread-slice" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1125" title="View source at line 1125">Source</a></span></div>
<div class="doc-body">

Positioned `pread(2)` into an `Engine.Mem.DmaPool.DmaSlice`.

</div>
</article>

<article class="doc-entry" id="v-pwrite-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pwrite-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-pwrite-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1119" title="View source at line 1119">Source</a></span></div>
<div class="doc-body">

Positioned `pwrite(2)` directly from DMA address `buf-addr` at file byte `offset`.
Returns bytes written (`>= 0`) or `-errno`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-pwrite-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pwrite-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-pwrite-slice" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1130" title="View source at line 1130">Source</a></span></div>
<div class="doc-body">

Positioned `pwrite(2)` from an `Engine.Mem.DmaPool.DmaSlice`.

</div>
</article>

<article class="doc-entry" id="v-readv-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">readv-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-readv-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1017" title="View source at line 1017">Source</a></span></div>
<div class="doc-body">

Scatter-gather `readv(2)` into `iovcnt` 16-byte `Iovec` entries stored in
DMA memory at `iov-addr`. Returns total bytes read (`>= 0`) or `-errno`.
Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-recv-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recv-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-recv-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L994" title="View source at line 994">Source</a></span></div>
<div class="doc-body">

Non-blocking read directly into a DMA buffer address `buf-addr`.
Returns bytes read (`> 0`), `0` on EOF, or `-errno` (e.g. `-35` for `EAGAIN`).
Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-recv-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">recv-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-recv-slice" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1023" title="View source at line 1023">Source</a></span></div>
<div class="doc-body">

Non-blocking receive directly into an `Engine.Mem.DmaPool.DmaSlice`.

</div>
</article>

<article class="doc-entry" id="v-send-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">send-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-send-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1001" title="View source at line 1001">Source</a></span></div>
<div class="doc-body">

Non-blocking write directly from a DMA buffer address `buf-addr`.
Returns bytes written (`>= 0`) or `-errno`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-send-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">send-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-Slice" title="engine/mem/dma-pool.Slice">Slice</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-send-slice" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1028" title="View source at line 1028">Source</a></span></div>
<div class="doc-body">

Non-blocking send directly from an `Engine.Mem.DmaPool.DmaSlice`.

</div>
</article>

<article class="doc-entry" id="v-sendfile-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sendfile-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sendfile-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1036" title="View source at line 1036">Source</a></span></div>
<div class="doc-body">

Zero-copy Darwin `sendfile(2)` from regular file `file-fd` at `offset`
(up to `len` bytes, or until EOF when `len == 0`) to TCP stream socket
`sock-fd`, using caller's 8-byte DMA scratch address `len-scratch-addr` for
the in/out `off_t *len` parameter. Zero heap allocations.
Returns bytes transferred (`>= 0`) or `-errno`.

</div>
</article>

<article class="doc-entry" id="v-sendfile-fd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sendfile-fd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-sendfile-fd" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1051" title="View source at line 1051">Source</a></span></div>
<div class="doc-body">

Zero-copy Darwin `sendfile(2)` transferring up to `len` bytes (`0` = until
EOF) from `file-fd` at byte `offset` directly into TCP socket `sock-fd`.
Returns bytes transferred (`>= 0`) or `-errno`.

</div>
</article>

<article class="doc-entry" id="v-so-nosigpipe">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">so-nosigpipe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-so-nosigpipe" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

Darwin `SO_NOSIGPIPE` (`0x1022`) socket option constant.

</div>
</article>

<article class="doc-entry" id="v-sockaddr-read-ip-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sockaddr-read-ip-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sockaddr-read-ip-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L712" title="View source at line 712">Source</a></span></div>
<div class="doc-body">

Decode the host-order IPv4 address from a 16-byte `sockaddr_in` at `addr`.

</div>
</article>

<article class="doc-entry" id="v-sockaddr-read-port-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sockaddr-read-port-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-sockaddr-read-port-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L704" title="View source at line 704">Source</a></span></div>
<div class="doc-body">

Decode the host-order TCP/UDP port from a 16-byte `sockaddr_in` at `addr`.

</div>
</article>

<article class="doc-entry" id="v-sockaddr-write-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sockaddr-write-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-sockaddr-write-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L693" title="View source at line 693">Source</a></span></div>
<div class="doc-body">

Write a 16-byte Darwin `struct sockaddr_in` for `(ipv4-host-order, port)`
directly into DMA memory at `addr`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-store-completion">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">store-completion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Completion" title="engine/types.Completion">Completion</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-store-completion" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L597" title="View source at line 597">Source</a></span></div>
<div class="doc-body">

Store one 16-byte `Completion` at slot `idx` of a DMA buffer at `base-addr`.
Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-tcp-accept-nonblock">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tcp-accept-nonblock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-tcp-accept-nonblock" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L825" title="View source at line 825">Source</a></span></div>
<div class="doc-body">

Accept one pending TCP connection on a non-blocking listener `fd`,
configuring `O_NONBLOCK`, `TCP_NODELAY`, and `SO_NOSIGPIPE` on the accepted
socket. Returns `Err IoAgain` when no pending connection is ready.

</div>
</article>

<article class="doc-entry" id="v-tcp-connect-nonblock">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tcp-connect-nonblock</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-tcp-connect-nonblock" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L854" title="View source at line 854">Source</a></span></div>
<div class="doc-body">

Initiate a non-blocking IPv4 TCP connection to `(ipv4-host-order, port)`
with `O_NONBLOCK`, `TCP_NODELAY`, and `SO_NOSIGPIPE`. Treats Darwin's
`EINPROGRESS` as a successful non-blocking handshake start.

</div>
</article>

<article class="doc-entry" id="v-tcp-connect-nonblock-v6">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tcp-connect-nonblock-v6</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code><span class="doc-sig-links"><a href="#v-tcp-connect-nonblock-v6" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L924" title="View source at line 924">Source</a></span></div>
<div class="doc-body">

Initiate a non-blocking IPv6 TCP connection to `(hi, lo, port)`
(`AF_INET6`) with `O_NONBLOCK`, `TCP_NODELAY`, and `SO_NOSIGPIPE`.
Treats Darwin's `EINPROGRESS` as a successful non-blocking handshake start.

</div>
</article>

<article class="doc-entry" id="v-tcp-listen-reuseport">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tcp-listen-reuseport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code><span class="doc-sig-links"><a href="#v-tcp-listen-reuseport" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L783" title="View source at line 783">Source</a></span></div>
<div class="doc-body">

Create a non-blocking IPv4 TCP listener bound to `127.0.0.1:port`
(`port == 0` selects an ephemeral port), configured with `SO_REUSEADDR`,
`SO_REUSEPORT`, `TCP_NODELAY`, `SO_NOSIGPIPE`, and `O_NONBLOCK`.
Returns `Ok (listener-fd, bound-port)`.

</div>
</article>

<article class="doc-entry" id="v-tcp-listen-reuseport-v6">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tcp-listen-reuseport-v6</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code><span class="doc-sig-links"><a href="#v-tcp-listen-reuseport-v6" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L882" title="View source at line 882">Source</a></span></div>
<div class="doc-body">

Create a non-blocking IPv6 TCP listener bound to `[::1]:port`
(`port == 0` selects an ephemeral port), configured with `SO_REUSEADDR`,
`SO_REUSEPORT`, `TCP_NODELAY`, `SO_NOSIGPIPE`, and `O_NONBLOCK`.
Returns `Ok (listener-fd, bound-port)`.

</div>
</article>

<article class="doc-entry" id="v-udp-bind-reuseport">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">udp-bind-reuseport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a>)</code><span class="doc-sig-links"><a href="#v-udp-bind-reuseport" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L951" title="View source at line 951">Source</a></span></div>
<div class="doc-body">

Bind a non-blocking IPv4 UDP socket on `127.0.0.1:port` (`port == 0`
selects an ephemeral port) with `SO_REUSEADDR`, `SO_REUSEPORT`, and
`O_NONBLOCK`. Returns `Ok (udp-fd, bound-port)`.

</div>
</article>

<article class="doc-entry" id="v-udp-recvfrom-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">udp-recvfrom-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-udp-recvfrom-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1072" title="View source at line 1072">Source</a></span></div>
<div class="doc-body">

Non-blocking UDP `recvfrom(2)` directly into DMA address `buf-addr`,
writing the sender's 16-byte `sockaddr_in` into `src-addr` and length into
`src-len-addr` (if non-zero). Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-udp-sendto-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">udp-sendto-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-udp-sendto-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1064" title="View source at line 1064">Source</a></span></div>
<div class="doc-body">

Non-blocking UDP `sendto(2)` directly from DMA address `buf-addr` to a
16-byte Darwin `struct sockaddr_in` at `dest-addr`. Zero heap allocations.

</div>
</article>

<article class="doc-entry" id="v-writev-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writev-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-writev-dma" title="Permalink">#</a><a href="/packages/stdlib/engine/reactor/darwin/source/#L1009" title="View source at line 1009">Source</a></span></div>
<div class="doc-body">

Scatter-gather `writev(2)` of `iovcnt` 16-byte `Iovec` entries stored in
DMA memory at `iov-addr`. Returns total bytes written (`>= 0`) or `-errno`.
Zero heap allocations.

</div>
</article>
