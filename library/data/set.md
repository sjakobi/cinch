# data/set

Ordered sets and their membership, combination, difference, and conversion operations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/set</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/set/source/">View source</a><a href="/packages/search/?q=%2Bdata/set">Search module</a><a href="/reference-sources/data/set.cinch" download="set.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/list](list.md), [data/machine](machine.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Set: the ordered set.

A height-augmented AVL tree over `Ord a`: `set-insert` keeps the
left subtree strictly smaller and the right strictly greater (so a
repeated element keeps one copy) and rebalances on the way out, so
the operations are O(log n) and the tree is never deeper than
~1.44 log2(n). The earlier family was the documented UNBALANCED
bootstrap BST (decision D105's shape, "a balanced tree is a later
family, same surface"): this is that later family, and the
observable semantics are exactly as before (a repeated element
keeps one copy, insert/lookup round trip, `set-to-list` lists the
tree's elements in ascending order, each exactly once).

The node carries its cached height (`Bin h x l r`): the balanced
family needs O(1) balance metadata, so the bootstrap's three-field
node grows its height field (an observable shape change, reported
with P34; the operations' semantics are unchanged and no test
constructs a node by hand). A hand-built `Bin` tree is still a
correct search tree for every operation (`set-member`,
`set-to-list`, `set-size` never read heights). Wrong heights in it
can only leave it unbalanced.

Named refusals (boundaries this module deliberately does not
cross):
  an arbitrary-height join: `balance` fixes subtrees that differ by
    at most two levels, so the ordered operations that drop a node
    rejoin through the right subtree's minimum (`set-glue`), and
    `set-filter`/`set-map` rebuild through `set-from-list` rather
    than a structural rejoin. That rebuild is why `set-filter`
    states `Ord a` where Data.Set's `filter` needs nothing;
  a size-augmented node: the node carries the height (AVL), so
    `set-size` stays the O(n) walk it has always been.

The bootstrap's deletion and union refusals are over: the family now
ships `set-delete`, `set-union`, `set-intersection`,
`set-difference`, `set-subset`, `set-map`, `set-filter` and
`set-fold` (the union behavior the bootstrap asserted test-locally
in seed/tests/prelude_split.rs is now the family's own).

Module scheme (design/base-library.md): the type's home carries its
`FromList` instance (`[a, b, c]` at `Set a` folds `set-insert`).

</details>

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Set">Set</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Set</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-delete">delete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">delete</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-difference">difference</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">difference</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-empty">empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-filter">filter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">filter</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-fold">fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-from-list">from-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-insert">insert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">insert</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-intersection">intersection</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">intersection</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-is-empty">is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-map">map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">b</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-member">member</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">member</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-subset">subset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">subset</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-to-list">to-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-union">union</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">union</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Set">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Set</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Set" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

The ordered set: a height-augmented AVL tree over `Ord a`.
Constructors `Tip` and `Bin` stay private so callers cannot forge unsorted
trees, and `#[role(nominal)]` pins the element role in interface metadata.

<details class="doc-instances"><summary>Instances (5)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/convert/#c-FromK" title="data/convert.FromK">FromK</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/query/#t-Query" title="prim/rel.Query">Query</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/query/#instances">data/query</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/query/#c-IntoQuery" title="data/query.IntoQuery">IntoQuery</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/query/#instances">data/query</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/from-list/#c-FromList" title="data/from-list.FromList">FromList</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span>) <span class="tok-variable">a</span></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/set/#instances">data/set</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-FromJSON" title="text/json/types.FromJSON">FromJSON</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/types/#c-ToJSON" title="text/json/types.ToJSON">ToJSON</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span>)</code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/json/types/#instances">text/json/types</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-delete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">delete</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-delete" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Removal: the search descends as `set-member` does, and a found
node's subtrees rejoin through the right subtree's smallest element
(the AVL delete), so the height invariant survives. An absent
element rebuilds the same tree.

</div>
</article>

<article class="doc-entry" id="v-difference">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">difference</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-difference" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L219" title="View source at line 219">Source</a></span></div>
<div class="doc-body">

The elements of the left set that the right set does NOT hold.

</div>
</article>

<article class="doc-entry" id="v-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-empty" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L58" title="View source at line 58">Source</a></span></div>
</article>

<article class="doc-entry" id="v-filter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">filter</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-filter" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

The elements the predicate accepts, rebuilt from the surviving
ascending listing. The rebuild is why this states `Ord a` where
Data.Set's `filter` needs nothing: `balance` only fixes subtrees
that differ by at most two levels, so a structural filter (which
can empty one whole side) has no join to use and reinserts
instead. The rebuild also means duplicates cannot appear and the
ascending order is re-derived.

</div>
</article>

<article class="doc-entry" id="v-fold">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fold</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-fold" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

A RIGHT fold in ascending order (Data.Set's `foldr`): folding with
`Cons` rebuilds `set-to-list`, and the empty set is the identity.

</div>
</article>

<article class="doc-entry" id="v-from-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-from-list" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L143" title="View source at line 143">Source</a></span></div>
</article>

<article class="doc-entry" id="v-insert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">insert</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-insert" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L113" title="View source at line 113">Source</a></span></div>
</article>

<article class="doc-entry" id="v-intersection">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">intersection</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-intersection" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

The elements of the left set that the right set also holds.

</div>
</article>

<article class="doc-entry" id="v-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-empty" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

Named `set-is-empty` because the bare `is-empty` is the list's
(`List a -> Bool`) and there is no overloading to share one
spelling; the module prefix is how the family disambiguates.

</div>
</article>

<article class="doc-entry" id="v-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">b</span>) <span class="tok-operator">=&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-map" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

The image of a set under a function (Data.Set's `map`): every
element is rewritten and reinserted, so two elements that collide
keep one copy and the result is ordered by the NEW values, hence
`Ord b` and never `Ord a`.

</div>
</article>

<article class="doc-entry" id="v-member">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">member</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-member" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L121" title="View source at line 121">Source</a></span></div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L138" title="View source at line 138">Source</a></span></div>
</article>

<article class="doc-entry" id="v-subset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">subset</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-subset" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Whether every element of the first set is in the second (Data.Set's
`isSubsetOf`, kept under the module prefix, which is how every
other ordered operation here names itself).

</div>
</article>

<article class="doc-entry" id="v-to-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-to-list" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L135" title="View source at line 135">Source</a></span></div>
</article>

<article class="doc-entry" id="v-union">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">union</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">ord</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-union" title="Permalink">#</a><a href="/packages/stdlib/data/set/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

The union inserts the left set's ascending listing into the right;
`set-insert` keeps one copy per element and rebalances, so the
result is a proper AVL tree. The result is symmetric in its
elements but the cost is not: O(m log n) for m and n elements.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-FromList_Set"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/from-list/#c-FromList" title="data/from-list.FromList">FromList</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/set/#t-Set" title="data/set.Set">Set</a> <span class="tok-variable">a</span>) <span class="tok-variable">a</span></code> <span class="doc-inst-meta">Implicit · <code>data/set.FromList_Set</code></span><div class="doc-child-prose">Collection literals at Set (surface grammar local amendments section 10).</div></li>
</ul>
