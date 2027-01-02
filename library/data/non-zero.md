# data/non-zero

Total nonzero-number constructors. The NonZero type is also available through the arithmetic vocabulary for safe divisors.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/non-zero</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/non-zero/source/">View source</a><a href="/packages/search/?q=%2Bdata/non-zero">Search module</a><a href="/reference-sources/data/non-zero.cinch" download="non-zero.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/monoid](../algebra/monoid.md), [algebra/semigroup](../algebra/semigroup.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.NonZero: the non-zero number as a refinement (refinement types
design; decision D151).

`type NonZero a = refine (n :: a) with NonZero n` (declared in
Algebra.Arithmetic, whose `Div`/`Rem` classes name it, and in the
implicit surface from there; this is its public home): a `NonZero
Nat` IS its `Nat` at runtime, a `NonZero Int` its `Int` (the witness
is `Prop`-erased, decision D31). The carrier is any type the
predicate `NonZero` decides (`Nat`, `Int`, machine integers); any
other carrier is refused naming the predicate.

A numeral is a `NonZero` with nothing written: `10` at `NonZero Nat`
decides its predicate at compile time (and `0` is a compile error).
The total constructors `non-zero`/`non-zero-nat` discharge at
runtime through the `Dec`/`decide` world and return `Option`; the
transparent constructor `NonZero n w` takes the number and its
witness.

The instances below are the multiplicative ones on `NonZero Int`,
written at the container's types (the transfer rule): the product of
non-zeros is non-zero (preserved) and 1 is non-zero, so unlike
`Monoid (NonEmpty a)` (whose identity is empty) `Monoid (NonZero
Int)` exists. The unit laws state over `Semigroup.<>`, which a class
constraint does not entail; the law's own context supplies the
`Semigroup (NonZero Int)` dictionary, so the check reads this
module's product and identity and decides both laws at samples
(asserted in seed/tests/refinements.rs).

</details>

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-mul">mul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-nat">nat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-non-zero">non-zero</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">non-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>)</code></li><li><a class="syn-name" href="#v-one">one</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">one</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-mul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-mul" title="Permalink">#</a><a href="/packages/stdlib/data/non-zero/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

The product of non-zero integers is non-zero. `NonZero Int` is a
refinement of `Int`, so it shares `Int`'s instances; the multiplicative
structure is these functions rather than a competing `Semigroup`.

</div>
</article>

<article class="doc-entry" id="v-nat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-nat" title="Permalink">#</a><a href="/packages/stdlib/data/non-zero/source/#L40" title="View source at line 40">Source</a></span></div>
</article>

<article class="doc-entry" id="v-non-zero">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">non-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a>)</code><span class="doc-sig-links"><a href="#v-non-zero" title="Permalink">#</a><a href="/packages/stdlib/data/non-zero/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

The total constructors (refinement types design: the total API).

</div>
</article>

<article class="doc-entry" id="v-one">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">one</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-one" title="Permalink">#</a><a href="/packages/stdlib/data/non-zero/source/#L51" title="View source at line 51">Source</a></span></div>
</article>
