# effect/test/explore

Check a state machine by trying every event in every state it can reach.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/test/explore</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/test/explore/source/">View source</a><a href="/packages/search/?q=%2Beffect/test/explore">Search module</a><a href="/reference-sources/effect/test/explore.cinch" download="explore.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../../algebra/semigroup.md), [data/bool](../../data/bool.md), [data/hash](../../data/hash.md), [data/hash-map](../../data/hash-map.md), [data/list](../../data/list.md), [data/option](../../data/option.md), [data/string](../../data/string.md), [effect/test](../test.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md), [text/show](../../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

Tests that try every event in every state.

Many programs decide what happens next with a pure function from a state and an event to the
next state. `explore` starts in one state, tries every event there and in every state that
follows, and checks claims about all of it. If a state or a step breaks a claim, the report shows
the shortest list of events that leads there.

Give it the function that the program itself runs, and every event that can arrive from
outside, including the unwelcome ones. If there are too many states to visit, `effect/test/property`
has random runs.

</details>

<details class="doc-synopsis" open><summary>Synopsis (11 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Claim">Claim</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Claim</strong> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code></li><li><a class="syn-name" href="#t-StateMachine">StateMachine</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateMachine</strong> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code></li><li><a class="syn-name" href="#v-any-step">any-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">any-step</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-anywhere">anywhere</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">anywhere</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span>. <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-can-reach">can-reach</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">can-reach</strong>: forall state event. String -&gt; { from: state -&gt; Bool, to: state -&gt; Bool } -&gt; Claim state event</code></li><li><a class="syn-name" href="#v-every-state">every-state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">every-state</strong>: forall state event. String -&gt; { when: state -&gt; Bool, holds: state -&gt; Bool } -&gt; Claim state event</code></li><li><a class="syn-name" href="#v-every-step">every-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">every-step</strong>: forall state event. String -&gt; { when: state -&gt; event -&gt; state -&gt; Bool, holds: state -&gt; event -&gt; state -&gt; Bool } -&gt; Claim state event</code></li><li><a class="syn-name" href="#v-explore">explore</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">explore</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">state</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <span class="tok-variable">state</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <span class="tok-variable">event</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-StateMachine" title="effect/test/explore.StateMachine">StateMachine</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-Claim" title="effect/test/explore.Claim">Claim</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Case" title="effect/test.Case">Case</a></code></li><li><a class="syn-name" href="#v-must-accept">must-accept</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">must-accept</strong>: forall state event. String -&gt; { when: state -&gt; Bool, events: List event } -&gt; Claim state event</code></li><li><a class="syn-name" href="#v-must-refuse">must-refuse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">must-refuse</strong>: forall state event. String -&gt; { when: state -&gt; Bool, events: List event } -&gt; Claim state event</code></li><li><a class="syn-name" href="#v-some-state">some-state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">some-state</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-Claim" title="effect/test/explore.Claim">Claim</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Claim">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Claim</strong> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code><span class="doc-sig-links"><a href="#t-Claim" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Something that `explore` checks. The string names the test case. If the condition of a claim
(`when` or `from`) is never true, the claim fails.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Claim"><code><strong class="tok-constructor">Claim</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-constructor">Found</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<span class="tok-constructor">Problem</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>)) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-Claim" title="effect/test/explore.Claim">Claim</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StateMachine">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateMachine</strong> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code><span class="doc-sig-links"><a href="#t-StateMachine" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

A step function, with the state to start in and the events to try.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StateMachine"><code><strong class="tok-constructor">StateMachine</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">state</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-StateMachine" title="effect/test/explore.StateMachine">StateMachine</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">start</span>: <span class="tok-variable">state</span></code></li><li><code><span class="tok-variable">step</span>: <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">state</span></code><div class="doc-child-prose">The function that the program runs.</div></li><li><code><span class="tok-variable">events</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">event</span></code><div class="doc-child-prose">Each of these is tried in every state.</div></li><li><code><span class="tok-variable">within</span>: <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Where the search goes.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-any-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">any-step</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-any-step" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

True for every step.

</div>
</article>

<article class="doc-entry" id="v-anywhere">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">anywhere</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span>. <span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-anywhere" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

True in every state.

</div>
</article>

<article class="doc-entry" id="v-can-reach">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">can-reach</strong>: forall state event. String -&gt; { from: state -&gt; Bool, to: state -&gt; Bool } -&gt; Claim state event</code><span class="doc-sig-links"><a href="#v-can-reach" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

From every state where `from` holds, some events lead to a state where `to` holds, without
leaving `within`. That says nothing about whether they will happen.

</div>
</article>

<article class="doc-entry" id="v-every-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">every-state</strong>: forall state event. String -&gt; { when: state -&gt; Bool, holds: state -&gt; Bool } -&gt; Claim state event</code><span class="doc-sig-links"><a href="#v-every-state" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L80" title="View source at line 80">Source</a></span></div>
<div class="doc-body">

In every state where `when` is true, `holds` is true.

</div>
</article>

<article class="doc-entry" id="v-every-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">every-step</strong>: forall state event. String -&gt; { when: state -&gt; event -&gt; state -&gt; Bool, holds: state -&gt; event -&gt; state -&gt; Bool } -&gt; Claim state event</code><span class="doc-sig-links"><a href="#v-every-step" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

For every accepted event where `when` is true, `holds` is true. Both get the state before, the
event and the state after.

</div>
</article>

<article class="doc-entry" id="v-explore">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">explore</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. (<a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <span class="tok-variable">state</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <span class="tok-variable">state</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/show/#c-Show" title="text/show.Show">Show</a> <span class="tok-variable">event</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-StateMachine" title="effect/test/explore.StateMachine">StateMachine</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-Claim" title="effect/test/explore.Claim">Claim</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Case" title="effect/test.Case">Case</a></code><span class="doc-sig-links"><a href="#v-explore" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

The test cases for `run-suite`: one for the search, and one for each claim.

The name of the first one tells how much was searched: how many states and steps there are, how
many states are dead ends (no event changes them), how many steps were not followed because of
`within`, and which events are never accepted. If there are more than 100000 states, it fails
and no claim is checked.

States are looked up by the text that `show` gives, so equal states must print the same.

</div>
</article>

<article class="doc-entry" id="v-must-accept">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">must-accept</strong>: forall state event. String -&gt; { when: state -&gt; Bool, events: List event } -&gt; Claim state event</code><span class="doc-sig-links"><a href="#v-must-accept" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

In every state where `when` is true, each of `events` is accepted.

</div>
</article>

<article class="doc-entry" id="v-must-refuse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">must-refuse</strong>: forall state event. String -&gt; { when: state -&gt; Bool, events: List event } -&gt; Claim state event</code><span class="doc-sig-links"><a href="#v-must-refuse" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

In every state where `when` is true, each of `events` is refused.

</div>
</article>

<article class="doc-entry" id="v-some-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">some-state</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">state</span> <span class="tok-variable">event</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">state</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/explore/#t-Claim" title="effect/test/explore.Claim">Claim</a> <span class="tok-variable">state</span> <span class="tok-variable">event</span></code><span class="doc-sig-links"><a href="#v-some-state" title="Permalink">#</a><a href="/packages/stdlib/effect/test/explore/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

True in at least one state.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Key"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> (<span class="tok-constructor">Key</span> <span class="tok-variable">state</span>)</code> <span class="doc-inst-meta">Implicit · <code>effect/test/explore.Eq_Key</code></span></li>
<li id="i-Hash_Key"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> (<span class="tok-constructor">Key</span> <span class="tok-variable">state</span>)</code> <span class="doc-inst-meta">Implicit · <code>effect/test/explore.Hash_Key</code></span></li>
</ul>
