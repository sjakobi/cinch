# effect/uuid

Secure UUID generation with explicit serialized version 7 ownership.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/uuid</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/uuid/source/">View source</a><a href="/packages/search/?q=%2Beffect/uuid">Search module</a><a href="/reference-sources/effect/uuid.cinch" download="uuid.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/core](../data/core.md), [data/uuid](../data/uuid.md), [data/wide](../data/wide.md), [effect/clock](clock.md), [effect/concurrent/mvar](concurrent/mvar.md), [effect/random](random.md).

<details class="doc-synopsis" open><summary>Synopsis (5 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-V7Generator">V7Generator</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">V7Generator</strong></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-new-v4">new-v4</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new-v4</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-new-v7">new-v7</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new-v7</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/uuid/#t-V7Generator" title="effect/uuid.V7Generator">V7Generator</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-v7-generator">v7-generator</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">v7-generator</strong>: [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/uuid/#t-V7Generator" title="effect/uuid.V7Generator">V7Generator</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-V7Generator">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">V7Generator</strong></code><span class="doc-sig-links"><a href="#t-V7Generator" title="Permalink">#</a><a href="/packages/stdlib/effect/uuid/source/#L18" title="View source at line 18">Source</a></span></div>
<div class="doc-body">

One explicitly shared serialized timestamp sequence with no public access to its state cell.

</div>
</article>

# Values

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/effect/uuid/source/#L23" title="View source at line 23">Source</a></span></div>
<div class="doc-body">

Generate the current default version 4 value using 16 fresh secure random bytes.

</div>
</article>

<article class="doc-entry" id="v-new-v4">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new-v4</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-new-v4" title="Permalink">#</a><a href="/packages/stdlib/effect/uuid/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

Acquire real secure entropy and preserve 122 random bits after version/variant masking.

</div>
</article>

<article class="doc-entry" id="v-new-v7">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new-v7</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/uuid/#t-V7Generator" title="effect/uuid.V7Generator">V7Generator</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-new-v7" title="Permalink">#</a><a href="/packages/stdlib/effect/uuid/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

Sample real wall time under the state lock, commit its transition, then acquire eight secure random bytes.
A whole-second clock rollback resets the ordering constraint. Same-second
rollback and equal timestamps advance the logical fraction monotonically.
Checked clock refusals restore the old state before returning an error.

</div>
</article>

<article class="doc-entry" id="v-v7-generator">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">v7-generator</strong>: [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/uuid/#t-V7Generator" title="effect/uuid.V7Generator">V7Generator</a></code><span class="doc-sig-links"><a href="#v-v7-generator" title="Permalink">#</a><a href="/packages/stdlib/effect/uuid/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

Allocate one serialized version 7 sequence; retain and share this handle for shared ordering.

</div>
</article>
