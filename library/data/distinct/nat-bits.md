# data/distinct/nat-bits

Data.Distinct.NatBits: internal dense bitset + sparse bignum seen-set for Nat keys, isolating data/mutable/bit-set (BitSet r) from data/distinct's zero-argument BitSet strategy type.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/distinct/nat-bits</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/distinct/nat-bits/source/">View source</a><a href="/packages/search/?q=%2Bdata/distinct/nat-bits">Search module</a><a href="/reference-sources/data/distinct/nat-bits.cinch" download="nat-bits.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/machine](../machine.md), [data/mutable/bit-set](../mutable/bit-set.md), [data/mutable/hash-set](../mutable/hash-set.md), [data/nat](../nat.md), [data/option](../option.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Distinct.NatBits: internal dense bitset + sparse bignum seen-set for
`Nat` keys, isolating `data/mutable/bit-set` (`BitSet r`) from
`data/distinct`'s zero-argument `BitSet` strategy type.

</details>

<details class="doc-synopsis" open><summary>Synopsis (3 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-NatSeen">NatSeen</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NatSeen</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code></li><li><a class="syn-name" href="#v-nat-seen-insert">nat-seen-insert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nat-seen-insert</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/distinct/nat-bits/#t-NatSeen" title="data/distinct/nat-bits.NatSeen">NatSeen</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-nat-seen-new">nat-seen-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nat-seen-new</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/distinct/nat-bits/#t-NatSeen" title="data/distinct/nat-bits.NatSeen">NatSeen</a> <span class="tok-variable">r</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-NatSeen">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">NatSeen</strong> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>)</code><span class="doc-sig-links"><a href="#t-NatSeen" title="Permalink">#</a><a href="/packages/stdlib/data/distinct/nat-bits/source/#L20" title="View source at line 20">Source</a></span></div>
</article>

# Values

<article class="doc-entry" id="v-nat-seen-insert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nat-seen-insert</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/distinct/nat-bits/#t-NatSeen" title="data/distinct/nat-bits.NatSeen">NatSeen</a> <span class="tok-variable">r</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-nat-seen-insert" title="Permalink">#</a><a href="/packages/stdlib/data/distinct/nat-bits/source/#L29" title="View source at line 29">Source</a></span></div>
</article>

<article class="doc-entry" id="v-nat-seen-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nat-seen-new</strong>: <span class="tok-keyword">forall</span> (<span class="tok-variable">r</span>: <span class="tok-constructor">Region</span>). <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/10-ownership-and-memory/" title="Mut">Mut</a> <span class="tok-variable">r</span>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/distinct/nat-bits/#t-NatSeen" title="data/distinct/nat-bits.NatSeen">NatSeen</a> <span class="tok-variable">r</span></code><span class="doc-sig-links"><a href="#v-nat-seen-new" title="Permalink">#</a><a href="/packages/stdlib/data/distinct/nat-bits/source/#L23" title="View source at line 23">Source</a></span></div>
</article>
