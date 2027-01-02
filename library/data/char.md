# data/char

Unicode scalar values and checked character/code conversions, with range information for safe use.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/char</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/char/source/">View source</a><a href="/packages/search/?q=%2Bdata/char">Search module</a><a href="/reference-sources/data/char.cinch" download="char.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/hash](hash.md), [data/nat](nat.md), [data/option](option.md), [prim/machine](../prim/machine.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Char: Unicode scalar values.

`Char` is a core runtime type (primitive types specification
section 1): one scalar value. `u32-to-char` rejects values outside
the scalar range (surrogates and above 0x10FFFF) as `None`.

Module scheme (design/base-library.md): the type's home carries its
instance family (the parked-instance deviation of D159 is over).

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-code">code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 1114111) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-digit-value">digit-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">digit-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-eq">eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-from-code">from-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-from-u32">from-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-ge">ge</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-gt">gt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-hex-digit-value">hex-digit-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hex-digit-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-is-ascii-alpha">is-ascii-alpha</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ascii-alpha</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-ascii-alpha-numeric">is-ascii-alpha-numeric</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ascii-alpha-numeric</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-ascii-digit">is-ascii-digit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ascii-digit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-ascii-hex-digit">is-ascii-hex-digit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ascii-hex-digit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-ascii-lower">is-ascii-lower</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ascii-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-ascii-space">is-ascii-space</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ascii-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-ascii-upper">is-ascii-upper</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ascii-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-le">le</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">le</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-lt">lt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ne">ne</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ne</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-to-lower-ascii">to-lower-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-lower-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-to-u32">to-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-u32</strong>: (<span class="tok-variable">c</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a>) <span class="tok-operator">-&gt;</span> { <span class="tok-variable">cinch-result</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> | (0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&lt;=</span> 1114111) <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">==</span> <span class="tok-variable">c</span> }</code></li><li><a class="syn-name" href="#v-to-upper-ascii">to-upper-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-upper-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 1114111) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-code" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

The scalar value as a `Nat`: the conversion the text and data
homes all spelled out by hand before this was its home. A scalar
value is at most 0x10FFFF, and the result says so.

</div>
</article>

<article class="doc-entry" id="v-digit-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">digit-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-digit-value" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

`Some 0..9` for the ASCII digits, `None` otherwise (the caller
has already decided what a non-digit means).

</div>
</article>

<article class="doc-entry" id="v-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-eq" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L42" title="View source at line 42">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-from-code" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

The inverse, partial exactly as `u32-to-char` is: a value outside
the scalar range (a surrogate, or above 0x10FFFF) is `None`. The
range test comes first, so a value past `U32` is `None` rather than
a wrapped scalar.

</div>
</article>

<article class="doc-entry" id="v-from-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-from-u32" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L38" title="View source at line 38">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ge">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ge" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L57" title="View source at line 57">Source</a></span></div>
</article>

<article class="doc-entry" id="v-gt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-gt" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L54" title="View source at line 54">Source</a></span></div>
</article>

<article class="doc-entry" id="v-hex-digit-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hex-digit-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-hex-digit-value" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

`Some 0..15` for `0`-`9`, `a`-`f` and `A`-`F`; `None` otherwise.

</div>
</article>

<article class="doc-entry" id="v-is-ascii-alpha">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ascii-alpha</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ascii-alpha" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L128" title="View source at line 128">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-ascii-alpha-numeric">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ascii-alpha-numeric</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ascii-alpha-numeric" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L131" title="View source at line 131">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-ascii-digit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ascii-digit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ascii-digit" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L81" title="View source at line 81">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-ascii-hex-digit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ascii-hex-digit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ascii-hex-digit" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L102" title="View source at line 102">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-ascii-lower">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ascii-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ascii-lower" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L123" title="View source at line 123">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-ascii-space">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ascii-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ascii-space" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

ASCII whitespace: space, tab, LF, VT, FF, CR (the ASCII subset of
base's `isSpace`; the other three controls are the whitespace
classes that exist outside ASCII).

</div>
</article>

<article class="doc-entry" id="v-is-ascii-upper">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ascii-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ascii-upper" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

A-Z is `65..90`, `a`-`z` is `97..122` in code point order.

</div>
</article>

<article class="doc-entry" id="v-le">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">le</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-le" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L51" title="View source at line 51">Source</a></span></div>
</article>

<article class="doc-entry" id="v-lt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-lt" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L48" title="View source at line 48">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ne">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ne</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ne" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L45" title="View source at line 45">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-lower-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-lower-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-to-lower-ascii" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L154" title="View source at line 154">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-u32</strong>: (<span class="tok-variable">c</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a>) <span class="tok-operator">-&gt;</span> { <span class="tok-variable">cinch-result</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> | (0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&lt;=</span> 1114111) <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">==</span> <span class="tok-variable">c</span> }</code><span class="doc-sig-links"><a href="#v-to-u32" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L28" title="View source at line 28">Source</a></span></div>
<div class="doc-body">

Primitive types specification, section 6: Char values are Unicode
scalar values, in code point order. `u32-to-char` rejects surrogates
and values above 0x10FFFF.

</div>
</article>

<article class="doc-entry" id="v-to-upper-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-upper-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-to-upper-ascii" title="Permalink">#</a><a href="/packages/stdlib/data/char/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

The ASCII case fold. A scalar outside the affected range is
returned unchanged, which is the documented behaviour for every
non-ASCII scalar and every non-letter. `u32-to-char` cannot
fail on a code an upper/lower test just admitted, so the `None`
arm returns the input unchanged (never a magic placeholder).

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Char"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code> <span class="doc-inst-meta">Implicit · <code>data/char.Eq_Char</code></span></li>
<li id="i-Hash_Char"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code> <span class="doc-inst-meta">Implicit · <code>data/char.Hash_Char</code></span><div class="doc-child-prose">The scalar value is the digest (instances live with their type).</div></li>
<li id="i-Ord_Char"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code> <span class="doc-inst-meta">Implicit · <code>data/char.Ord_Char</code></span></li>
</ul>
