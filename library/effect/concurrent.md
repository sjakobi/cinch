# effect/concurrent

Shipped task/worker vocabulary supplementing the compiler-installed structured scope and join operations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/concurrent</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/concurrent/source/">View source</a><a href="/packages/search/?q=%2Beffect/concurrent">Search module</a><a href="/reference-sources/effect/concurrent.cinch" download="concurrent.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [relation/eq](../relation/eq.md), [relation/ord](../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Concurrent: the structured concurrency worked vocabulary.

The worked vocabulary of the concurrency specification's `loadPair`
sketch (section 2). A `Request` names bytes to read from the
runtime's input source; `fetch` performs the read under `[IO]`
capability and reports a short read as a `LoadError`. `withScope`,
`spawn`, `joinAllOrCancel` and the `IO` operations (`ioWrite`,
`ioRead`, `ioSleep`, `pollCancel`) are builtin values with
compiler-known schemes, never foreign imports.

</details>

<details class="doc-synopsis" open><summary>Synopsis (6 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-LoadError">LoadError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LoadError</strong></code></li><li><a class="syn-name" href="#t-Request">Request</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Request</strong></code></li><li><a class="syn-name" href="#v-fetch">fetch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fetch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-Request" title="effect/concurrent.Request">Request</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-LoadError" title="effect/concurrent.LoadError">LoadError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-par-both-scope">par-both-scope</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">par-both-scope</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">err</span> (<span class="tok-variable">e</span>: <span class="tok-constructor">Row</span>). (<span class="tok-constructor">Concurrent</span> <span class="tok-variable">e</span>) <span class="tok-operator">=&gt;</span> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">a</span>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">b</span>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Async">Async</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Cancel">Cancel</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, ..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>)</code></li><li><a class="syn-name" href="#v-par-for-each">par-for-each</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">par-for-each</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">err</span> (<span class="tok-variable">e</span>: <span class="tok-constructor">Row</span>). (<span class="tok-constructor">Concurrent</span> <span class="tok-variable">e</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Async">Async</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Cancel">Cancel</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, ..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-par-map-scope">par-map-scope</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">par-map-scope</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span> <span class="tok-variable">err</span> (<span class="tok-variable">e</span>: <span class="tok-constructor">Row</span>). (<span class="tok-constructor">Concurrent</span> <span class="tok-variable">e</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">a</span>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Async">Async</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Cancel">Cancel</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, ..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-LoadError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LoadError</strong></code><span class="doc-sig-links"><a href="#t-LoadError" title="Permalink">#</a><a href="/packages/stdlib/effect/concurrent/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LoadError"><code><strong class="tok-constructor">LoadError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-LoadError" title="effect/concurrent.LoadError">LoadError</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-LoadError" title="effect/concurrent.LoadError">LoadError</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/effect/concurrent/#instances">effect/concurrent</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Request">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Request</strong></code><span class="doc-sig-links"><a href="#t-Request" title="Permalink">#</a><a href="/packages/stdlib/effect/concurrent/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

Structured concurrency (concurrency specification, section 2): the
worked vocabulary of the spec's `loadPair` sketch. A `Request` names
bytes to read from the runtime's input source; `fetch` performs the
read under `[IO]` and reports a short read as a
`LoadError`. `withScope`, `spawn`, `joinAllOrCancel` and the `IO`
operations (`ioWrite`, `ioRead`, `ioSleep`, `pollCancel`) are builtin
values with compiler-known schemes, never foreign
imports.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Request"><code><strong class="tok-constructor">Request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-Request" title="effect/concurrent.Request">Request</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-fetch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fetch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-Request" title="effect/concurrent.Request">Request</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-LoadError" title="effect/concurrent.LoadError">LoadError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-fetch" title="Permalink">#</a><a href="/packages/stdlib/effect/concurrent/source/#L48" title="View source at line 48">Source</a></span></div>
</article>

<article class="doc-entry" id="v-par-both-scope">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">par-both-scope</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">err</span> (<span class="tok-variable">e</span>: <span class="tok-constructor">Row</span>). (<span class="tok-constructor">Concurrent</span> <span class="tok-variable">e</span>) <span class="tok-operator">=&gt;</span> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">a</span>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">b</span>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Async">Async</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Cancel">Cancel</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, ..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>)</code><span class="doc-sig-links"><a href="#v-par-both-scope" title="Permalink">#</a><a href="/packages/stdlib/effect/concurrent/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Run two effectful computations concurrently inside a structured scope,
cancelling the sibling on `Err` and returning both results on `Ok`.
Unlike pure `parBoth`, `par-both-scope` admits `{MVar}`, `{STM}`, and
`{IO}` and runs on the Tokio/Go work-stealing fiber scheduler.

</div>
</article>

<article class="doc-entry" id="v-par-for-each">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">par-for-each</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">err</span> (<span class="tok-variable">e</span>: <span class="tok-constructor">Row</span>). (<span class="tok-constructor">Concurrent</span> <span class="tok-variable">e</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Async">Async</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Cancel">Cancel</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, ..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-par-for-each" title="Permalink">#</a><a href="/packages/stdlib/effect/concurrent/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Execute a list of effectful actions in parallel under structured
concurrency, cancelling siblings on first `Err`.

</div>
</article>

<article class="doc-entry" id="v-par-map-scope">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">par-map-scope</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>) <span class="tok-variable">a</span> <span class="tok-variable">err</span> (<span class="tok-variable">e</span>: <span class="tok-constructor">Row</span>). (<span class="tok-constructor">Concurrent</span> <span class="tok-variable">e</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> ([..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> <span class="tok-variable">a</span>) <span class="tok-keyword">%1</span> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Async">Async</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/13-concurrency-and-runtime/" title="Cancel">Cancel</a> <span class="tok-variable">r</span>, <a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, ..<span class="tok-variable">e</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <span class="tok-variable">err</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-par-map-scope" title="Permalink">#</a><a href="/packages/stdlib/effect/concurrent/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Run a list of effectful tasks in parallel under structured concurrency.
Each step spawns the head task beside the walk over the rest, so every
task runs concurrently, results keep the input order, and the first
`Err` cancels the remaining siblings. The walk is structural on `tasks`.
Admits `{MVar}`, `{STM}`, and `{IO}`.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-_inst_45_1"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/#t-LoadError" title="effect/concurrent.LoadError">LoadError</a></code> <span class="doc-inst-meta">Implicit · <code>effect/concurrent._inst_45_1</code></span></li>
</ul>
