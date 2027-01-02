# net/http/router

Startup-frozen flat static-hash + cache-line-packed SIMD radix HTTP router.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/router</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/router/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/router">Search module</a><a href="/reference-sources/net/http/router.cinch" download="router.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/core](../../data/core.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md), [engine/types](../../engine/types.md), [prim/atomic](../../prim/atomic.md), [prim/simd-ext](../../prim/simd-ext.md).

<details class="doc-notes"><summary>Module notes</summary>

Startup-frozen flat static-hash + cache-line-packed SIMD radix HTTP router.

Architecture & allocation contract:
  * Startup (`RouterBuilder`): collects `(method :: U8, pattern :: String,
    handler-id :: U32)` routes across HTTP methods `0..8`, validates patterns
    (must begin with `'/'`, rejects query/fragment characters, rejects empty
    `:param` / `*wildcard` names, rejects non-terminal `*wildcard`, enforces
    `<= 8` parameters per route, and detects duplicate or conflicting static,
    parameter, and wildcard routes), builds per-method compressed radix tries
    splitting common static prefixes cleanly, and freezes the entire router
    into one contiguous 4 KiB-aligned DMA slab (`RouterFrozen`).
  * Dual-path frozen layout inside a single DMA slab:
      1. Flat power-of-2 open-addressed static hash table (32B aligned slots,
         <= 25% load factor) with inline 16B prefix words (`w0`, `w1`) so
         exact static routes `<= 16` bytes resolve in 1 cache-line load with
         zero byte-pool dereferences and zero trie traversal.
      2. Per-method pruned & compressed dynamic radix trie (64B cache-line-
         aligned nodes) holding only dynamic (`:param` / `*wildcard`) routes,
         with up to 16B inline prefix bytes and up to 16 packed child
         first-bytes for single-instruction NEON/SIMD child dispatch.
  * Hot path (`router-match-dma`, `router-param-get`): 100% `#[no-alloc]`
    with zero heap allocations and zero atomic reference-counting traffic.
    Leaf fast paths avoid stack frame setup on both static hits and
    deterministic dynamic traversals, with full backtracking fallback for
    overlapping static/`:param`/`*wildcard` subtrees and exact `405 Method
    Not Allowed` `Allow` bitmask computation.
  * Zero-copy parameter capture: caller supplies a pre-allocated 64-byte
    DMA/scratch address (`params-out-addr :: I64`) holding up to 8 unboxed
    8-byte `ParamSpan { param-off :: U32; param-len :: U32 }` spans pointing
    directly into the caller's request path buffer.
  * Non-empty parameter & wildcard semantics: both `:param` and `*wildcard`
    capture at least 1 byte (`param-len >= 1`).

</details>

<details class="doc-synopsis"><summary>Synopsis (35 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Builder">Builder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Builder</strong></code></li><li><a class="syn-name" href="#t-Frozen">Frozen</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Frozen</strong></code></li><li><a class="syn-name" href="#t-ParamSpan">ParamSpan</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParamSpan</strong></code></li><li><a class="syn-name" href="#t-RouteMatch">RouteMatch</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RouteMatch</strong></code></li><li><a class="syn-name" href="#v-add">add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-allow-has">allow-has</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">allow-has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-builder-new">builder-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">builder-new</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a></code></li><li><a class="syn-name" href="#v-destroy">destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-freeze">freeze</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">freeze</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a></code></li><li><a class="syn-name" href="#v-is-valid">is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-match-bytes">match-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-RouteMatch" title="net/http/router.RouteMatch">RouteMatch</a></code></li><li><a class="syn-name" href="#v-match-dma">match-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-RouteMatch" title="net/http/router.RouteMatch">RouteMatch</a></code></li><li><a class="syn-name" href="#v-max-methods">max-methods</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-methods</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-max-params">max-params</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-method-bit">method-bit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-node-count">node-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">node-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-node-kind-param">node-kind-param</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">node-kind-param</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-node-kind-static">node-kind-static</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">node-kind-static</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-node-kind-wildcard">node-kind-wildcard</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">node-kind-wildcard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-param-get">param-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">param-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-ParamSpan" title="net/http/router.ParamSpan">ParamSpan</a></code></li><li><a class="syn-name" href="#v-param-span-make">param-span-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">param-span-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-ParamSpan" title="net/http/router.ParamSpan">ParamSpan</a></code></li><li><a class="syn-name" href="#v-pool-len">pool-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pool-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-route-match-none">route-match-none</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-match-none</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-RouteMatch" title="net/http/router.RouteMatch">RouteMatch</a></code></li><li><a class="syn-name" href="#v-route-matched">route-matched</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-matched</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-connect">route-method-connect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-connect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-delete">route-method-delete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-get">route-method-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-head">route-method-head</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-not-allowed">route-method-not-allowed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-not-allowed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-options">route-method-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-patch">route-method-patch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-patch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-post">route-method-post</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-post</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-put">route-method-put</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-put</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-method-trace">route-method-trace</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-method-trace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-route-not-found">route-not-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">route-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Builder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Builder</strong></code><span class="doc-sig-links"><a href="#t-Builder" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L1354" title="View source at line 1354">Source</a></span></div>
<div class="doc-body">

Startup route builder holding per-method (`0..8`) compressed radix tries.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Builder"><code><strong class="tok-constructor">Builder</strong>: <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BuildNode</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">m0</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m1</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m2</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m3</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m4</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m5</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m6</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m7</span>: <span class="tok-constructor">BuildNode</span></code></li><li><code><span class="tok-variable">m8</span>: <span class="tok-constructor">BuildNode</span></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Frozen">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Frozen</strong></code><span class="doc-sig-links"><a href="#t-Frozen" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Handle to the single contiguous frozen DMA router slab.
Allocated once at startup in `router-freeze`; all hot-path lookups read
`router-base` and `router-pool-addr` with zero heap allocation and zero
atomic reference-counting traffic.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Frozen"><code><strong class="tok-constructor">Frozen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">router-base</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">router-pool-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ParamSpan">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParamSpan</strong></code><span class="doc-sig-links"><a href="#t-ParamSpan" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

8-byte POD parameter capture span (byte offset and length into input path).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ParamSpan"><code><strong class="tok-constructor">ParamSpan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-ParamSpan" title="net/http/router.ParamSpan">ParamSpan</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">param-off</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">param-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RouteMatch">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RouteMatch</strong></code><span class="doc-sig-links"><a href="#t-RouteMatch" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

8-byte POD route match result (`match-kind`: 0=NotFound, 1=Matched, 2=MethodNotAllowed).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RouteMatch"><code><strong class="tok-constructor">RouteMatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-RouteMatch" title="net/http/router.RouteMatch">RouteMatch</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">match-kind</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">match-param-count</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">match-allow-mask</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">match-handler-id</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-add" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L1672" title="View source at line 1672">Source</a></span></div>
<div class="doc-body">

Register `(method, pattern, handler-id)` into `builder`.
Validates `method <= 8`, pattern syntax, and detects duplicate/conflicting
static, `:param`, and `*wildcard` routes immediately.

</div>
</article>

<article class="doc-entry" id="v-allow-has">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">allow-has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-allow-has" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L305" title="View source at line 305">Source</a></span></div>
</article>

<article class="doc-entry" id="v-builder-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">builder-new</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a></code><span class="doc-sig-links"><a href="#v-builder-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L1366" title="View source at line 1366">Source</a></span></div>
<div class="doc-body">

Create an empty startup `RouterBuilder`.

</div>
</article>

<article class="doc-entry" id="v-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L2039" title="View source at line 2039">Source</a></span></div>
<div class="doc-body">

Unmap the DMA slab backing `router`.

</div>
</article>

<article class="doc-entry" id="v-freeze">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">freeze</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Builder" title="net/http/router.Builder">Builder</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a></code><span class="doc-sig-links"><a href="#v-freeze" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L1983" title="View source at line 1983">Source</a></span></div>
<div class="doc-body">

Freeze `builder` into a single contiguous 4 KiB-aligned DMA slab (`RouterFrozen`).
Header (128B) + flat 64B dynamic radix nodes + 32B flat static hash table +
contiguous byte pool live in one mapping.

</div>
</article>

<article class="doc-entry" id="v-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-valid" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L313" title="View source at line 313">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-RouteMatch" title="net/http/router.RouteMatch">RouteMatch</a></code><span class="doc-sig-links"><a href="#v-match-bytes" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L1301" title="View source at line 1301">Source</a></span></div>
<div class="doc-body">

Convenience wrapper matching a `Bytes` path buffer with zero heap allocation.
Keeps `path` alive across `router-match-dma` so Perceus RC cannot free its
backing buffer before raw DMA reads complete.

</div>
</article>

<article class="doc-entry" id="v-match-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-RouteMatch" title="net/http/router.RouteMatch">RouteMatch</a></code><span class="doc-sig-links"><a href="#v-match-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L1287" title="View source at line 1287">Source</a></span></div>
<div class="doc-body">

Match an HTTP request path stored at raw DMA/memory address `path-addr`
of byte length `path-len` for `method` (`0..8`), writing up to 8 captured
`ParamSpan`s into `params-out-addr` (64-byte scratch buffer, or `0` to ignore).
100% `#[no-alloc]` with zero heap allocations and zero atomic RC ops.

</div>
</article>

<article class="doc-entry" id="v-max-methods">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-methods</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-max-methods" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L122" title="View source at line 122">Source</a></span></div>
</article>

<article class="doc-entry" id="v-max-params">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-params" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L127" title="View source at line 127">Source</a></span></div>
</article>

<article class="doc-entry" id="v-method-bit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-bit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-method-bit" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L298" title="View source at line 298">Source</a></span></div>
</article>

<article class="doc-entry" id="v-node-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">node-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-node-count" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L318" title="View source at line 318">Source</a></span></div>
</article>

<article class="doc-entry" id="v-node-kind-param">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">node-kind-param</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-node-kind-param" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L152" title="View source at line 152">Source</a></span></div>
</article>

<article class="doc-entry" id="v-node-kind-static">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">node-kind-static</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-node-kind-static" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L147" title="View source at line 147">Source</a></span></div>
</article>

<article class="doc-entry" id="v-node-kind-wildcard">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">node-kind-wildcard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-node-kind-wildcard" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L157" title="View source at line 157">Source</a></span></div>
</article>

<article class="doc-entry" id="v-param-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">param-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-ParamSpan" title="net/http/router.ParamSpan">ParamSpan</a></code><span class="doc-sig-links"><a href="#v-param-get" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L1314" title="View source at line 1314">Source</a></span></div>
<div class="doc-body">

Read the `idx`-th captured `ParamSpan` (`0..7`) from `params-out-addr`.
Returns `ParamSpan 0 0` if `params-out-addr == 0` or `idx >= 8`.

</div>
</article>

<article class="doc-entry" id="v-param-span-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">param-span-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-ParamSpan" title="net/http/router.ParamSpan">ParamSpan</a></code><span class="doc-sig-links"><a href="#v-param-span-make" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L288" title="View source at line 288">Source</a></span></div>
</article>

<article class="doc-entry" id="v-pool-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pool-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pool-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L325" title="View source at line 325">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-match-none">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-match-none</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-RouteMatch" title="net/http/router.RouteMatch">RouteMatch</a></code><span class="doc-sig-links"><a href="#v-route-match-none" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L293" title="View source at line 293">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-matched">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-matched</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-matched" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L137" title="View source at line 137">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-connect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-connect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-connect" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L112" title="View source at line 112">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-delete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-delete" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L97" title="View source at line 97">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-get" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L77" title="View source at line 77">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-head">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-head" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L82" title="View source at line 82">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-not-allowed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-not-allowed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-not-allowed" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L142" title="View source at line 142">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-options" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L107" title="View source at line 107">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-patch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-patch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-patch" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L102" title="View source at line 102">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-post">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-post</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-post" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L87" title="View source at line 87">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-put">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-put</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-put" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L92" title="View source at line 92">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-method-trace">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-method-trace</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-method-trace" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L117" title="View source at line 117">Source</a></span></div>
</article>

<article class="doc-entry" id="v-route-not-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">route-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-route-not-found" title="Permalink">#</a><a href="/packages/stdlib/net/http/router/source/#L132" title="View source at line 132">Source</a></span></div>
</article>
