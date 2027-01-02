# data/trace

Typed access to structured exception traces.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/trace</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/trace/source/">View source</a><a href="/packages/search/?q=%2Bdata/trace">Search module</a><a href="/reference-sources/data/trace.cinch" download="trace.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/list](list.md), [data/option](option.md), [effect/throw](../effect/throw.md).

<details class="doc-notes"><summary>Module notes</summary>

Typed access to structured exception traces.

</details>

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#c-FromAttachment">FromAttachment</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">FromAttachment</strong> <span class="tok-variable">a</span></code></li><li class="syn-sub"><a class="syn-name" href="#m-FromAttachment-from-attachment">from-attachment</a><code class="syn-sig"><strong class="tok-variable">from-attachment</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">dict</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/trace/#c-FromAttachment" title="data/trace.FromAttachment">FromAttachment</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-AttachmentValue" title="effect/throw.AttachmentValue">AttachmentValue</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-metas">metas</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">metas</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/trace/#c-FromAttachment" title="data/trace.FromAttachment">FromAttachment</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Trace" title="effect/throw.Trace">Trace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-visit-witnesses">visit-witnesses</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">visit-witnesses</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">r</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Trace" title="effect/throw.Trace">Trace</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Witness" title="effect/throw.Witness">Witness</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">r</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">r</span></code></li></ul>
</details>

# Signatures

<article class="doc-entry" id="c-FromAttachment">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">FromAttachment</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#c-FromAttachment" title="Permalink">#</a><a href="/packages/stdlib/data/trace/source/#L13" title="View source at line 13">Source</a></span></div>
<div class="doc-body">

Match an extension constructor of AttachmentValue. A wire name alone
cannot establish the type of the enclosed value.

<div class="doc-children"><h4>Methods</h4><ul><li id="m-FromAttachment-from-attachment"><div class="doc-method-row"><code><strong class="tok-variable">from-attachment</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">dict</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/trace/#c-FromAttachment" title="data/trace.FromAttachment">FromAttachment</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-AttachmentValue" title="effect/throw.AttachmentValue">AttachmentValue</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#m-FromAttachment-from-attachment" title="Permalink">#</a><a href="/packages/stdlib/data/trace/source/#L14">Source</a></span></div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-metas">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">metas</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/trace/#c-FromAttachment" title="data/trace.FromAttachment">FromAttachment</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Trace" title="effect/throw.Trace">Trace</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-metas" title="Permalink">#</a><a href="/packages/stdlib/data/trace/source/#L19" title="View source at line 19">Source</a></span></div>
<div class="doc-body">

Metadata in unwind order for this segment of the causal chain.
Redacted, opaque and unrelated entries are skipped. Inspect the trace
inside a Cause separately to query the translated error.

</div>
</article>

<article class="doc-entry" id="v-visit-witnesses">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">visit-witnesses</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">r</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Trace" title="effect/throw.Trace">Trace</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/throw/#t-Witness" title="effect/throw.Witness">Witness</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">r</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-visit-witnesses" title="Permalink">#</a><a href="/packages/stdlib/data/trace/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

Visit live evidence in unwind order. The language expands
trace/with-witness @Trait tr visit to a constructor-specific projection.

</div>
</article>
