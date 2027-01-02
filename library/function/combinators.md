# function/combinators

Small reusable function operations such as identity, composition, argument manipulation, and application.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import function/combinators</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/function/combinators/source/">View source</a><a href="/packages/search/?q=%2Bfunction/combinators">Search module</a><a href="/reference-sources/function/combinators.cinch" download="combinators.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Function.Combinators: combinators over plain functions.

Module scheme (design/base-library.md): `Function.*` is the kind of
combinators over plain functions. The pair projections (`fst`,
`snd`, `swap`, `curry`, `uncurry`) live here too: a tuple is a
language-level type with no home module of its own, and these are
function-level projections over a pair, the same kind of value as
the combinators around them, not list operations.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-op-24">$</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">($)</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> (<span class="tok-variable">ef</span>: <span class="tok-constructor">Row</span>). (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [..<span class="tok-variable">ef</span>] <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [..<span class="tok-variable">ef</span>] <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-apply-n-times">apply-n-times</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">apply-n-times</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-apply-to">apply-to</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">apply-to</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-both">both</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">both</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span>, <span class="tok-variable">c</span>)</code></li><li><a class="syn-name" href="#v-compose">compose</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compose</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code></li><li><a class="syn-name" href="#v-const">const</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">const</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-curry">curry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">curry</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. ((<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code></li><li><a class="syn-name" href="#v-flip">flip</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flip</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code></li><li><a class="syn-name" href="#v-fst">fst</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fst</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-identity">identity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">identity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-on">on</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">on</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code></li><li><a class="syn-name" href="#v-snd">snd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">snd</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-swap">swap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">swap</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span>, <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-uncurry">uncurry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uncurry</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code></li><li><a class="syn-name" href="#v-op-7c3e">|&gt;</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">(|&gt;)</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-op-24">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">($)</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> (<span class="tok-variable">ef</span>: <span class="tok-constructor">Row</span>). (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [..<span class="tok-variable">ef</span>] <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> [..<span class="tok-variable">ef</span>] <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-op-24" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Right-associative low-precedence application operator: `($) f x` is `f x`.

</div>
</article>

<article class="doc-entry" id="v-apply-n-times">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">apply-n-times</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-apply-n-times" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

`apply-n-times n f x` applies `f` to `x` `n` times: `f (f x)` at
`n` = 2 and `x` at `n` = 0. The count is a `Nat`, so the base case
is the zero test and the step decrements (the same `Nat` walk as
`Data.List`'s `take`).

</div>
</article>

<article class="doc-entry" id="v-apply-to">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">apply-to</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-apply-to" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Reverse application: `apply-to x f` is `f x` (the `Data.Function.(&)`
pipe), also exported as the left-associative pipeline operator `(|>)`.

</div>
</article>

<article class="doc-entry" id="v-both">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">both</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span>, <span class="tok-variable">c</span>)</code><span class="doc-sig-links"><a href="#v-both" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

`both f g x` is the pair of both projections of `x` (the fan-out
combinator, the `(&&&)` shape without the arrow machinery).

</div>
</article>

<article class="doc-entry" id="v-compose">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compose</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code><span class="doc-sig-links"><a href="#v-compose" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

`compose h g` applies `g` then `h` (the functor composition law's
named composition: a law equation states total function
applications, never a lambda; primitive operations and inline
target IR specification section 5).

</div>
</article>

<article class="doc-entry" id="v-const">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">const</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-const" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L22" title="View source at line 22">Source</a></span></div>
</article>

<article class="doc-entry" id="v-curry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">curry</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. ((<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code><span class="doc-sig-links"><a href="#v-curry" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L83" title="View source at line 83">Source</a></span></div>
</article>

<article class="doc-entry" id="v-flip">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flip</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code><span class="doc-sig-links"><a href="#v-flip" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

`flip f` swaps `f`'s two arguments, so `flip (-) x y` is `y - x`
and `flip const x y` is `y` (`Data.Function.flip`).

</div>
</article>

<article class="doc-entry" id="v-fst">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fst</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-fst" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L71" title="View source at line 71">Source</a></span></div>
</article>

<article class="doc-entry" id="v-identity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">identity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-identity" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L19" title="View source at line 19">Source</a></span></div>
</article>

<article class="doc-entry" id="v-on">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">on</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code><span class="doc-sig-links"><a href="#v-on" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

`on g k` compares two values through `k`'s projections: `on (<)
fst` is the comparator on first components (the `Data.Function.on`
combinator, prefix here since the surface declares no `on`
fixity).

</div>
</article>

<article class="doc-entry" id="v-snd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">snd</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-snd" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L75" title="View source at line 75">Source</a></span></div>
</article>

<article class="doc-entry" id="v-swap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">swap</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span>, <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-swap" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L79" title="View source at line 79">Source</a></span></div>
</article>

<article class="doc-entry" id="v-uncurry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uncurry</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span> <span class="tok-variable">c</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">c</span></code><span class="doc-sig-links"><a href="#v-uncurry" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L86" title="View source at line 86">Source</a></span></div>
</article>

<article class="doc-entry" id="v-op-7c3e">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">(|&gt;)</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-op-7c3e" title="Permalink">#</a><a href="/packages/stdlib/function/combinators/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Forward pipeline operator: `x |> f` applies `f` to `x`.

</div>
</article>

# Operator fixities

| Operator | Associativity | Precedence |
| --- | --- | --- |
| `$` | `infixr` | `0` |
| `\|>` | `infixl` | `1` |
