# store/kv/server

Share-nothing multi-core RESP2/RESP3 KV Server (`store/kv/server`) combining `store/kv/engine` (`Shard`), `store/kv/resp` (SIMD zero-alloc pipelined RESP parser/encoder), `engine/ring/spsc` (`CoreMesh`), and `engine/reactor/darwin` (live macOS loopback TCP).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import store/kv/server</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/store/kv/server/source/">View source</a><a href="/packages/search/?q=%2Bstore/kv/server">Search module</a><a href="/reference-sources/store/kv/server.cinch" download="server.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [engine/reactor/darwin](../../engine/reactor/darwin.md), [engine/ring/spsc](../../engine/ring/spsc.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md), [store/kv/engine](engine.md), [store/kv/resp](resp.md).

<details class="doc-notes"><summary>Module notes</summary>

Share-nothing multi-core RESP2/RESP3 KV Server (`Store.Kv.Server`)
combining `Store.Kv.Engine` (`KvShard`), `Store.Kv.Resp` (SIMD zero-alloc
pipelined RESP parser/encoder), `Engine.Ring.Spsc` (`CoreMesh`), and
`Engine.Reactor.Darwin` (live macOS loopback TCP).

Share-nothing execution architecture:
  * **Local-key fast path**: when `kv-owner-core(key) == self-core`,
    commands execute directly on the core-local `KvShard` and write coalesced
    RESP2/RESP3 responses into the connection DMA TX buffer with zero locks
    and zero heap allocations.
  * **Remote-key SPSC forwarding path**: when `kv-owner-core(key) != self-core`,
    the origin core acquires a pre-allocated slot from its private slice of
    `KvXCorePool`, copies key/value bytes into the slot, packs a 64-byte
    `MsgEnvelope` referencing the slot, and pushes it over `CoreMesh` SPSC
    to `owner-core`. `owner-core` executes the operation exclusively on its
    own `KvShard`, writes the result into the slot, and pushes a reply
    `MsgEnvelope` back over `CoreMesh` SPSC to `origin-core`.
  * **Live macOS loopback RESP server helper (`kv-server-handle-conn-dma`)**:
    processes pipelined batches (`PING`, `GET`, `SET [EX|PX]`, `DEL`, `INCR`,
    `DECR`, `EXPIRE`, `TTL`, `EXISTS`, `MGET`, `MSET`, `HELLO`, `QUIT`) over
    DMA buffers with zero heap allocations.

</details>

<details class="doc-synopsis"><summary>Synopsis (33 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ConnResult">ConnResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConnResult</strong></code></li><li><a class="syn-name" href="#t-MeshServer">MeshServer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MeshServer</strong></code></li><li><a class="syn-name" href="#t-XCorePool">XCorePool</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XCorePool</strong></code></li><li><a class="syn-name" href="#v-conn-result-empty">conn-result-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">conn-result-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-ConnResult" title="store/kv/server.ConnResult">ConnResult</a></code></li><li><a class="syn-name" href="#v-darwin-serve-once">darwin-serve-once</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">darwin-serve-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-exec-cmd-local-dma">exec-cmd-local-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">exec-cmd-local-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/resp/#t-CmdView" title="store/kv/resp.CmdView">CmdView</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mesh-exec-envelope">mesh-exec-envelope</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-exec-envelope</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code></li><li><a class="syn-name" href="#v-mesh-handle-conn-dma">mesh-handle-conn-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-handle-conn-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-ConnResult" title="store/kv/server.ConnResult">ConnResult</a></code></li><li><a class="syn-name" href="#v-mesh-pack-req">mesh-pack-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-pack-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code></li><li><a class="syn-name" href="#v-mesh-poll-inbox">mesh-poll-inbox</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-poll-inbox</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mesh-remote-exec-sync">mesh-remote-exec-sync</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-remote-exec-sync</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-mesh-server-core">mesh-server-core</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-server-core</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a></code></li><li><a class="syn-name" href="#v-mesh-server-new">mesh-server-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-server-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spsc/#t-CoreMesh" title="engine/ring/spsc.CoreMesh">CoreMesh</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a></code></li><li><a class="syn-name" href="#v-mesh-server-shard">mesh-server-shard</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-server-shard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a></code></li><li><a class="syn-name" href="#v-mesh-submit-remote">mesh-submit-remote</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mesh-submit-remote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-msg-reply">msg-reply</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msg-reply</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-msg-req">msg-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msg-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rep-bulk">rep-bulk</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rep-bulk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rep-err">rep-err</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rep-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rep-int">rep-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rep-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rep-null">rep-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rep-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rep-ok">rep-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rep-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-server-handle-conn-dma">server-handle-conn-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-handle-conn-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-ConnResult" title="store/kv/server.ConnResult">ConnResult</a></code></li><li><a class="syn-name" href="#v-xcore-max-key">xcore-max-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-max-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xcore-max-val">xcore-max-val</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-max-val</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xcore-pool-destroy">xcore-pool-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-pool-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-xcore-pool-new">xcore-pool-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-pool-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a></code></li><li><a class="syn-name" href="#v-xcore-slot-addr">xcore-slot-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-slot-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-xcore-slot-alloc">xcore-slot-alloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-slot-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xcore-slot-bytes">xcore-slot-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-slot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-xcore-slot-free">xcore-slot-free</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-slot-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-xcore-slot-key-addr">xcore-slot-key-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-slot-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-xcore-slot-val-addr">xcore-slot-val-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xcore-slot-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ConnResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConnResult</strong></code><span class="doc-sig-links"><a href="#t-ConnResult" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L482" title="View source at line 482">Source</a></span></div>
<div class="doc-body">

24-byte POD summary returned by `kv-server-handle-conn-dma` and
`kv-mesh-handle-conn-dma` (`#[no-alloc]`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ConnResult"><code><strong class="tok-constructor">ConnResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-ConnResult" title="store/kv/server.ConnResult">ConnResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Terminal parser status (resp-ok, resp-need-more, or resp-err-).</div></li><li><code><span class="tok-variable">proto</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Updated connection RESP protocol version (2 or 3).</div></li><li><code><span class="tok-variable">should-close</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">1 if client issued QUIT, 0 otherwise.</div></li><li><code><span class="tok-variable">pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><div class="doc-child-prose">Alignment padding.</div></li><li><code><span class="tok-variable">rx-consumed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total RX bytes consumed from the connection buffer.</div></li><li><code><span class="tok-variable">tx-written</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total coalesced RESP response bytes written into the TX buffer.</div></li><li><code><span class="tok-variable">cmds-handled</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total RESP commands executed in this batch.</div></li><li><code><span class="tok-variable">local-ops</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of commands executed locally on this core's shard.</div></li><li><code><span class="tok-variable">remote-ops</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of commands forwarded cross-core via CoreMesh SPSC.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MeshServer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MeshServer</strong></code><span class="doc-sig-links"><a href="#t-MeshServer" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L447" title="View source at line 447">Source</a></span></div>
<div class="doc-body">

Per-core handle to a share-nothing multi-core RESP2/RESP3 KV server node
combining its exclusively owned `KvShard`, shared `CoreMesh` SPSC topology,
and pre-allocated `KvXCorePool`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MeshServer"><code><strong class="tok-constructor">MeshServer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spsc/#t-CoreMesh" title="engine/ring/spsc.CoreMesh">CoreMesh</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ks-core-raw</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Logical core ID raw value of this worker node.</div></li><li><code><span class="tok-variable">ks-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><div class="doc-child-prose">Alignment padding.</div></li><li><code><span class="tok-variable">ks-num-cores</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total number of shards/cores in the cluster (&gt;= 1).</div></li><li><code><span class="tok-variable">ks-shard</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a></code><div class="doc-child-prose">Core-local SwissTable + slab KV shard owned exclusively by ks-core-raw.</div></li><li><code><span class="tok-variable">ks-mesh</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spsc/#t-CoreMesh" title="engine/ring/spsc.CoreMesh">CoreMesh</a></code><div class="doc-child-prose">All-to-all lock-free SPSC CoreMesh for cross-core forwarding.</div></li><li><code><span class="tok-variable">ks-xpool</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a></code><div class="doc-child-prose">Pre-allocated DMA pool for cross-core request/reply payloads.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-XCorePool">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XCorePool</strong></code><span class="doc-sig-links"><a href="#t-XCorePool" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L298" title="View source at line 298">Source</a></span></div>
<div class="doc-body">

Pre-allocated DMA pool of fixed 1024-byte cross-core request/reply slots,
partitioned per origin core so each core allocates and frees its own slots
without locks or heap allocations.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XCorePool"><code><strong class="tok-constructor">XCorePool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">xp-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><div class="doc-child-prose">Base address of the 4 KiB-aligned DMA pool slab.</div></li><li><code><span class="tok-variable">xp-total-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Total mapped byte size of the pool slab.</div></li><li><code><span class="tok-variable">xp-next-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Byte offset where per-slot next-free U32 links begin.</div></li><li><code><span class="tok-variable">xp-slots-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><div class="doc-child-prose">Byte offset where 1024-byte payload slots begin.</div></li><li><code><span class="tok-variable">xp-cores</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Total number of cores sharing this pool.</div></li><li><code><span class="tok-variable">xp-slots-per-core</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><div class="doc-child-prose">Number of pre-allocated request/reply slots owned by each origin core.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-conn-result-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">conn-result-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-ConnResult" title="store/kv/server.ConnResult">ConnResult</a></code><span class="doc-sig-links"><a href="#v-conn-result-empty" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L505" title="View source at line 505">Source</a></span></div>
<div class="doc-body">

Construct an empty `KvConnResult` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-darwin-serve-once">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">darwin-serve-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-darwin-serve-once" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L1070" title="View source at line 1070">Source</a></span></div>
<div class="doc-body">

Perform one non-blocking macOS loopback RESP read -> pipelined mesh
execute -> coalesced write cycle on client descriptor `cfd`, updating the
unconsumed byte count stored at `rx-used-addr`.
Returns number of commands handled (`>= 0`), or `-1` on EOF/close.

</div>
</article>

<article class="doc-entry" id="v-exec-cmd-local-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">exec-cmd-local-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/resp/#t-CmdView" title="store/kv/resp.CmdView">CmdView</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-exec-cmd-local-dma" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L803" title="View source at line 803">Source</a></span></div>
<div class="doc-body">

Execute one parsed `RespCmdView` directly against local shard `sh` and
append its RESP2/RESP3 wire response into `tx-base[tx-pos..tx-cap)`.
Returns updated `tx-pos` (or `> tx-cap` on TX buffer overflow).

</div>
</article>

<article class="doc-entry" id="v-mesh-exec-envelope">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-exec-envelope</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code><span class="doc-sig-links"><a href="#v-mesh-exec-envelope" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L557" title="View source at line 557">Source</a></span></div>
<div class="doc-body">

Execute one inbound `kv-msg-req` `MsgEnvelope` exclusively on `srv`'s
local `KvShard` and return the corresponding `kv-msg-reply` `MsgEnvelope`.

</div>
</article>

<article class="doc-entry" id="v-mesh-handle-conn-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-handle-conn-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-ConnResult" title="store/kv/server.ConnResult">ConnResult</a></code><span class="doc-sig-links"><a href="#v-mesh-handle-conn-dma" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L1038" title="View source at line 1038">Source</a></span></div>
<div class="doc-body">

Share-nothing multi-core pipelined RESP2/RESP3 connection handler:
routes local keys straight to `srv.ks-shard` and remote keys over
`CoreMesh` SPSC to their owning core.

</div>
</article>

<article class="doc-entry" id="v-mesh-pack-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-pack-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-MsgEnvelope" title="engine/types.MsgEnvelope">MsgEnvelope</a></code><span class="doc-sig-links"><a href="#v-mesh-pack-req" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L516" title="View source at line 516">Source</a></span></div>
<div class="doc-body">

Pack a 64-byte `MsgEnvelope` referencing pre-allocated cross-core slot
`(origin-core, slot-id)` for command `op-cmd` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-mesh-poll-inbox">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-poll-inbox</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mesh-poll-inbox" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L660" title="View source at line 660">Source</a></span></div>
<div class="doc-body">

Drain inbound cross-core requests from all peer SPSC rings in `CoreMesh`,
executing each on `srv`'s owned `KvShard` and sending replies back.

</div>
</article>

<article class="doc-entry" id="v-mesh-remote-exec-sync">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-remote-exec-sync</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mesh-remote-exec-sync" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L692" title="View source at line 692">Source</a></span></div>
<div class="doc-body">

Synchronously forward one single-key operation to `owner-raw` over
`CoreMesh` SPSC, actively servicing any concurrent peer requests to stay
deadlock-free, and encode the returned reply directly into `tx-base`.
Frees the acquired `KvXCorePool` slot before returning updated `tx-pos`.

</div>
</article>

<article class="doc-entry" id="v-mesh-server-core">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-server-core</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a></code><span class="doc-sig-links"><a href="#v-mesh-server-core" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L470" title="View source at line 470">Source</a></span></div>
<div class="doc-body">

Return the owning `CoreId` of `srv` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-mesh-server-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-server-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-CoreId" title="engine/types.CoreId">CoreId</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/ring/spsc/#t-CoreMesh" title="engine/ring/spsc.CoreMesh">CoreMesh</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a></code><span class="doc-sig-links"><a href="#v-mesh-server-new" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L463" title="View source at line 463">Source</a></span></div>
<div class="doc-body">

Construct a per-core `KvMeshServer` handle (allocated once at worker startup).

</div>
</article>

<article class="doc-entry" id="v-mesh-server-shard">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-server-shard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a></code><span class="doc-sig-links"><a href="#v-mesh-server-shard" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Return the core-local `KvShard` of `srv` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-mesh-submit-remote">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mesh-submit-remote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-MeshServer" title="store/kv/server.MeshServer">MeshServer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-mesh-submit-remote" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L535" title="View source at line 535">Source</a></span></div>
<div class="doc-body">

Copy `(key, val)` into an acquired `KvXCorePool` slot and push a 64-byte
`MsgEnvelope` over `CoreMesh` SPSC from `srv.ks-core` to `owner-raw`.
Returns the acquired `slot-id` (`< slots-per-core`) on success, or
`4294967295` if the slot pool or SPSC ring is full or payload exceeds slot bounds.

</div>
</article>

<article class="doc-entry" id="v-msg-reply">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msg-reply</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-msg-reply" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

`MsgEnvelope.msg-kind` tag for a cross-core KV reply (`owner -> origin`).

</div>
</article>

<article class="doc-entry" id="v-msg-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msg-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-msg-req" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

`MsgEnvelope.msg-kind` tag for a cross-core KV request (`origin -> owner`).

</div>
</article>

<article class="doc-entry" id="v-rep-bulk">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rep-bulk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rep-bulk" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Reply payload kind: bulk string stored in slot value area.

</div>
</article>

<article class="doc-entry" id="v-rep-err">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rep-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rep-err" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Reply payload kind: RESP error code in `msg-w3`.

</div>
</article>

<article class="doc-entry" id="v-rep-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rep-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rep-int" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Reply payload kind: signed 64-bit integer in `msg-w3`.

</div>
</article>

<article class="doc-entry" id="v-rep-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rep-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rep-null" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Reply payload kind: null (`$-1\r\n` in RESP2, `_\r\n` in RESP3).

</div>
</article>

<article class="doc-entry" id="v-rep-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rep-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rep-ok" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Reply payload kind: `+OK\r\n`.

</div>
</article>

<article class="doc-entry" id="v-server-handle-conn-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-handle-conn-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/engine/#t-Shard" title="store/kv/engine.Shard">Shard</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-ConnResult" title="store/kv/server.ConnResult">ConnResult</a></code><span class="doc-sig-links"><a href="#v-server-handle-conn-dma" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L932" title="View source at line 932">Source</a></span></div>
<div class="doc-body">

Process a pipelined batch of RESP2/RESP3 commands directly out of DMA
buffer `rx-base[0..rx-len)` against `sh`, coalescing all RESP replies into
`tx-base[0..tx-cap)` with zero heap allocations.
`cmds-buf` holds up to 64 `RespCmdView` slots (`1536B`), `args-buf` holds
up to 256 `ByteSpan` slots (`4096B`).

</div>
</article>

<article class="doc-entry" id="v-xcore-max-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-max-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-xcore-max-key" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Maximum inline key bytes per cross-core slot (`256` bytes).

</div>
</article>

<article class="doc-entry" id="v-xcore-max-val">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-max-val</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-xcore-max-val" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Maximum inline value/reply bytes per cross-core slot (`768` bytes).

</div>
</article>

<article class="doc-entry" id="v-xcore-pool-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-pool-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-xcore-pool-destroy" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Release the DMA slab owned by `pool`.

</div>
</article>

<article class="doc-entry" id="v-xcore-pool-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-pool-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a></code><span class="doc-sig-links"><a href="#v-xcore-pool-new" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L344" title="View source at line 344">Source</a></span></div>
<div class="doc-body">

Allocate a `KvXCorePool` with `slots-per-core` 1024-byte slots for each
of `num-cores` share-nothing workers.

</div>
</article>

<article class="doc-entry" id="v-xcore-slot-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-slot-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-xcore-slot-addr" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L411" title="View source at line 411">Source</a></span></div>
<div class="doc-body">

Compute raw byte address of slot `(origin-core, slot-id)` (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-xcore-slot-alloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-slot-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-xcore-slot-alloc" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L377" title="View source at line 377">Source</a></span></div>
<div class="doc-body">

Acquire one pre-allocated slot index (`0..slots-per-core-1`) owned by
`origin-core`, or `4294967295` if exhausted (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-xcore-slot-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-slot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-xcore-slot-bytes" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

Fixed byte size of each cross-core DMA request/reply slot (`1024` bytes).

</div>
</article>

<article class="doc-entry" id="v-xcore-slot-free">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-slot-free</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-xcore-slot-free" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L395" title="View source at line 395">Source</a></span></div>
<div class="doc-body">

Release slot `slot-id` back to `origin-core`'s private freelist (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-xcore-slot-key-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-slot-key-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-xcore-slot-key-addr" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L419" title="View source at line 419">Source</a></span></div>
<div class="doc-body">

Raw DMA address of the 256-byte key area inside slot `(origin-core, slot-id)`.

</div>
</article>

<article class="doc-entry" id="v-xcore-slot-val-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xcore-slot-val-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/store/kv/server/#t-XCorePool" title="store/kv/server.XCorePool">XCorePool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-xcore-slot-val-addr" title="Permalink">#</a><a href="/packages/stdlib/store/kv/server/source/#L426" title="View source at line 426">Source</a></span></div>
<div class="doc-body">

Raw DMA address of the 768-byte value/reply area inside slot `(origin-core, slot-id)`.

</div>
</article>
