# meta/derive/finite

The deriver behind `deriving (Finite)`.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import meta/derive/finite</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/meta/derive/finite/source/">View source</a><a href="/packages/search/?q=%2Bmeta/derive/finite">Search module</a><a href="/reference-sources/meta/derive/finite.cinch" download="finite.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/core](../../data/core.md), [data/finite](../../data/finite.md), [data/list](../../data/list.md), [data/reflect](../../data/reflect.md), [data/symbol](../../data/symbol.md), [meta/ast](../ast.md), [meta/compiler](../compiler.md), [meta/derive](../derive.md), [relation/eq](../../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Meta.Derive.Finite: the deriver behind `deriving (Finite)`.

Enumerates every inhabitant of an enum, finite sum ADT, or finite record in
constructor declaration order by taking the Cartesian product of each
constructor's field domains.

</details>
