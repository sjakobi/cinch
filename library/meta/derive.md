# meta/derive

Queries a deriver asks about the fields and constructors of a type.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import meta/derive</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/meta/derive/source/">View source</a><a href="/packages/search/?q=%2Bmeta/derive">Search module</a><a href="/reference-sources/meta/derive.cinch" download="derive.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/char](../data/char.md), [data/core](../data/core.md), [data/list](../data/list.md), [data/reflect](../data/reflect.md), [data/string](../data/string.md), [data/symbol](../data/symbol.md), [meta/compiler](compiler.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Meta.Derive: the queries a deriver asks of the reflection tables
(design/relational-metaprogramming-proposal.md sections 2.6 and 6.3).

A deriver reads the fields and constructors of the type it derives for,
skips a type that already has a hand-written instance, and takes the
minimal instance context the compiler computed:

  import meta/derive (derived-constraints, source-instance, fields-of, ctors-of)

  meta rule derive-to-json = do
    req <- package/compiler/DeriveRequest
    guard (none? (source-instance req.signature req.target))
    fields <- sort-by (.index) (fields-of package req.target)
    ctx <- derived-constraints req.signature req.target
    ...

Every function here is an ordinary query function: a rule that calls
one plans its body in place, so its reads join the rule's own. A
function taking a `Scope` reads its table at the scope its caller names
(`local`, `package` or `world`); the caller passes one of those values
and the rule plans the matching arm.

</details>

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-DerivedConstraint">DerivedConstraint</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DerivedConstraint</strong></code></li><li><a class="syn-name" href="#v-derived-instance-name">derived-instance-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">derived-instance-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/symbol/" title="Symbol">Symbol</a></code></li><li><a class="syn-name" href="#v-erased-field-error">erased-field-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">erased-field-error</strong>: <span class="tok-constructor">CompilerDeriveRequest</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">MetaFields</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">CompilerDiagnostic</span></code></li><li><a class="syn-name" href="#v-unqualified-type-text">unqualified-type-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unqualified-type-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-TypeExpr" title="data/reflect.TypeExpr">TypeExpr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-DerivedConstraint">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DerivedConstraint</strong></code><span class="doc-sig-links"><a href="#t-DerivedConstraint" title="Permalink">#</a><a href="/packages/stdlib/meta/derive/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

One constraint of a derived instance's context: the signature, and
either a parameter of the derived type (its name and position, with no
subject) or a field type the parameters occur in that the instance
constrains whole (its `subject`: `Col ctx Required I32`, a type family
application), with the constraint as written (`ToJson a`,
`Eq (Col ctx Required I32)`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DerivedConstraint"><code><strong class="tok-constructor">DerivedConstraint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/symbol/" title="Symbol">Symbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-TypeExpr" title="data/reflect.TypeExpr">TypeExpr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/meta/derive/#t-DerivedConstraint" title="meta/derive.DerivedConstraint">DerivedConstraint</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">signature</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/symbol/" title="Symbol">Symbol</a></code></li><li><code><span class="tok-variable">param</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">param_index</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><code><span class="tok-variable">constraint</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">subject</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-TypeExpr" title="data/reflect.TypeExpr">TypeExpr</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-derived-instance-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">derived-instance-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/symbol/" title="Symbol">Symbol</a></code><span class="doc-sig-links"><a href="#v-derived-instance-name" title="Permalink">#</a><a href="/packages/stdlib/meta/derive/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

The name of the instance of `class` derived for the type named `ty`:
`Eq_Color`. A character an instance name cannot hold is spelled out
(`-` as `_d_`, `'` as `_p_`, `!` as `_b_`, `?` as `_q_`), any other
one written `_`.

</div>
</article>

<article class="doc-entry" id="v-erased-field-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">erased-field-error</strong>: <span class="tok-constructor">CompilerDeriveRequest</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">MetaFields</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">CompilerDiagnostic</span></code><span class="doc-sig-links"><a href="#v-erased-field-error" title="Permalink">#</a><a href="/packages/stdlib/meta/derive/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

The error refusing the deriving request `req` over the erased field
`f`, reported on the type.

</div>
</article>

<article class="doc-entry" id="v-unqualified-type-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unqualified-type-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/reflect/#t-TypeExpr" title="data/reflect.TypeExpr">TypeExpr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-unqualified-type-text" title="Permalink">#</a><a href="/packages/stdlib/meta/derive/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

The text of a type with every name unqualified, as a source module
writes it: `data/core.Option (Main.Tree a)` is `Option (Tree a)`.

</div>
</article>
