# text/lex/layout

The deterministic layout pass.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/lex/layout</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/lex/layout/source/">View source</a><a href="/packages/search/?q=%2Btext/lex/layout">Search module</a><a href="/reference-sources/text/lex/layout.cinch" download="layout.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/string](../../data/string.md), [text/lex/token](token.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Lex.Layout: the deterministic layout pass.

This module is the second half of the P30 tokenization toolkit: it
turns the located token stream `Text.Lex` scans into the explicit
`{`, `;` and `}` form the surface grammar's EBNF consumes. The
scanner owns lexical classes; this module owns only the indentation
discipline, so a change to one never rewrites the other.

</details>

<details class="doc-synopsis" open><summary>Synopsis (1 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-tokens">tokens</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tokens</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-tokens">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tokens</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code><span class="doc-sig-links"><a href="#v-tokens" title="Permalink">#</a><a href="/packages/stdlib/text/lex/layout/source/#L728" title="View source at line 728">Source</a></span></div>
<div class="doc-body">

The pass entry: the stream, and a state at the root with nothing
pending.

</div>
</article>
