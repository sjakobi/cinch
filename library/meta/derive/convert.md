# meta/derive/convert

The visibility- and refinement-aware deriver behind `#[derive(Convert)]` and `deriving (Convert)`.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import meta/derive/convert</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/meta/derive/convert/source/">View source</a><a href="/packages/search/?q=%2Bmeta/derive/convert">Search module</a><a href="/reference-sources/meta/derive/convert.cinch" download="convert.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [algebra/semigroup](../../algebra/semigroup.md), [data/bool](../../data/bool.md), [data/char](../../data/char.md), [data/convert](../../data/convert.md), [data/core](../../data/core.md), [data/list](../../data/list.md), [data/reflect](../../data/reflect.md), [data/string](../../data/string.md), [data/symbol](../../data/symbol.md), [meta/ast](../ast.md), [meta/compiler](../compiler.md), [meta/derive](../derive.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Meta.Derive.Convert: the deriver behind `deriving (Convert)` and
`#[derive(Convert)]`.

Inspects a single-constructor, single-field wrapper's module export list,
field refinement `{ x: Base | P x }`, and `#[repr(unboxed)]` layout to emit
the exact coherent subset of conversions:

  1. Public constructor, unrefined (`export UserId (..)`):
     `Convert T`, `From T Base`, `From Base T`, and `Iso T Base`.
  2. Public constructor, refined (`export Port (..)` over `{ p: U16 | p >= 1 }`):
     `Convert T`, `From T Base`, `From { p: U16 | p >= 1 } T`,
     `type instance TryError Base T = RefineError`, `TryFrom Base T`,
     and `Prism T Base`.
  3. Private constructor, public record projection (`export Email, raw`):
     `Convert T` and one-way `From T Base` (`Base -> T` stays private).
  4. Private constructor and private fields (`export SecretKey`):
     `Convert T` only (opaque outside its defining module).

</details>
