# data/non-empty

Lists refined by nonemptiness. The total constructor returns Option; transferred operations must preserve the predicate.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/non-empty</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/non-empty/source/">View source</a><a href="/packages/search/?q=%2Bdata/non-empty">Search module</a><a href="/reference-sources/data/non-empty.cinch" download="non-empty.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../algebra/semigroup.md), [category/applicative](../category/applicative.md), [category/foldable](../category/foldable.md), [category/traversable](../category/traversable.md), [data/list](list.md).

<details class="doc-notes"><summary>Module notes</summary>

data/non-empty: the non-empty list as a refinement of `List`, not a
wrapper.

`NonEmpty a` is the alias `{ xs: List a | NotNull xs }`, so a value
of it IS a `List a` at runtime and every list function and instance
applies to it directly. A list becomes a `NonEmpty` where the checker
can prove `NotNull` of it, for example under the `Yes` witness of a
`decide`; there is no constructor to call and no witness to carry.

`non-empty` is the total entry point: it decides the predicate at
runtime and returns `Option`. Forging is impossible: the refinement is
only accepted where it is proved.

</details>

<details class="doc-synopsis" open><summary>Synopsis (2 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-NonEmpty">NonEmpty</a><code class="syn-sig"><span class="tok-keyword">type</span> <strong class="doc-decl-name tok-constructor">NonEmpty</strong> <span class="tok-variable">a</span> = { <span class="tok-variable">xs</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> | <span class="tok-constructor">NotNull</span> <span class="tok-variable">xs</span> }</code></li><li><a class="syn-name" href="#v-non-empty">non-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">non-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/non-empty/#t-NonEmpty" title="data/non-empty.NonEmpty">NonEmpty</a> <span class="tok-variable">a</span>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-NonEmpty">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">type</span> <strong class="doc-decl-name tok-constructor">NonEmpty</strong> <span class="tok-variable">a</span> = { <span class="tok-variable">xs</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> | <span class="tok-constructor">NotNull</span> <span class="tok-variable">xs</span> }</code><span class="doc-sig-links"><a href="#t-NonEmpty" title="Permalink">#</a><a href="/packages/stdlib/data/non-empty/source/#L20" title="View source at line 20">Source</a></span></div>
</article>

# Values

<article class="doc-entry" id="v-non-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">non-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/non-empty/#t-NonEmpty" title="data/non-empty.NonEmpty">NonEmpty</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-non-empty" title="Permalink">#</a><a href="/packages/stdlib/data/non-empty/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

The total constructor (refinement types design: the total API):
the runtime decision lives in the `Dec`/`decide` world, and the
`Yes` witness in scope is what proves the refinement of `xs`.

</div>
</article>
