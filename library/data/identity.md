# data/identity

The identity container and its generic abstraction instances.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/identity</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/identity/source/">View source</a><a href="/packages/search/?q=%2Bdata/identity">Search module</a><a href="/reference-sources/data/identity.cinch" download="identity.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [category/applicative](../category/applicative.md), [category/functor](../category/functor.md), [category/monad](../category/monad.md).

<details class="doc-notes"><summary>Module notes</summary>

The identity type: the universal visitor that changes nothing. It is
the unit of the category family (the identity functor and the trivial
monad), so its operations below are the instance method bodies the
Category.* classes carry as this type's instances.

Module name: `Data.Identity` (the module scheme's name,
design/base-library.md; the temporary single-segment header is gone
now that dotted module names resolve).

`do` notation and these classes (decision D22): `do` picks its
provider lexically per definition, through a `using` binder with a
DirectSequencing/ResultSequencing/OptionSequencing head (default:
DirectSequencing). A do-provider is a fixed instance choice: exactly
one container per definition, no polymorphism. The Category.*
classes (Functor/Applicative/Monad) abstract over containers for
polymorphic code; their `map`/`pure`/`>>=` are ordinary class
methods resolved per use site. The two mechanisms do not interact
and neither is changing: `do` never consults the classes, and a class
constraint never selects a do provider.

The functions and the instances: the functions below are the
instance method bodies (Functor `map`, Applicative `pure`/`<*>`/
`lift-a2`, Monad `>>=`/`join`; there is no `return`, decision D152).
The classes have landed (higher-kinded parameters), so the instances
at the bottom are defined through these bodies: the plain functions
stay as the type's direct API and the class methods resolve to them.
The operators `<$>`, `<*>` and `>>=` are class methods per decision
D2 (operators are class methods with per-module fixity
declarations), so no per-type operator stand-ins are defined here.

</details>

<details class="doc-synopsis" open><summary>Synopsis (8 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Identity">Identity</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Identity</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-ap">ap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ap</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-bind">bind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-join">join</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-lift-a2">lift-a2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lift-a2</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">c</span></code></li><li><a class="syn-name" href="#v-map">map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-pure">pure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pure</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-run">run</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">run</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Identity">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Identity</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Identity" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Identity"><code><strong class="tok-constructor">Identity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span></code></li></ul></div>
<details class="doc-instances"><summary>Instances (5)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/applicative/#c-Applicative" title="category/applicative.Applicative">Applicative</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/identity/#instances">data/identity</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/functor/#c-Functor" title="category/functor.Functor">Functor</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/identity/#instances">data/identity</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/monad/#c-Monad" title="category/monad.Monad">Monad</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/identity/#instances">data/identity</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-FromJSON" title="text/json/types.FromJSON">FromJSON</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-ToJSON" title="text/json/types.ToJSON">ToJSON</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-ap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ap</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-ap" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Applicative body: apply a wrapped function to a wrapped value.

</div>
</article>

<article class="doc-entry" id="v-bind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-bind" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

Monad body: sequence a dependent computation.

</div>
</article>

<article class="doc-entry" id="v-join">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-join" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Monad body: collapse one layer.

</div>
</article>

<article class="doc-entry" id="v-lift-a2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lift-a2</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">c</span></code><span class="doc-sig-links"><a href="#v-lift-a2" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Applicative body: lift a two-argument function.

</div>
</article>

<article class="doc-entry" id="v-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-map" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Functor body: map over the wrapped value.

</div>
</article>

<article class="doc-entry" id="v-pure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pure</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-pure" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Applicative body.

</div>
</article>

<article class="doc-entry" id="v-run">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">run</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-run" title="Permalink">#</a><a href="/packages/stdlib/data/identity/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Elimination: the wrapped value.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Applicative_Identity"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/applicative/#c-Applicative" title="category/applicative.Applicative">Applicative</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a></code> <span class="doc-inst-meta">Implicit · <code>data/identity.Applicative_Identity</code></span></li>
<li id="i-Functor_Identity"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/functor/#c-Functor" title="category/functor.Functor">Functor</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a></code> <span class="doc-inst-meta">Implicit · <code>data/identity.Functor_Identity</code></span></li>
<li id="i-Monad_Identity"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/category/monad/#c-Monad" title="category/monad.Monad">Monad</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/identity/#t-Identity" title="data/identity.Identity">Identity</a></code> <span class="doc-inst-meta">Implicit · <code>data/identity.Monad_Identity</code></span></li>
</ul>
