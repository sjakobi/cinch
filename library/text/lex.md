# text/lex

Lexer toolkit: tokens, spans, and lexical errors for grammar and parser clients.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/lex</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/lex/source/">View source</a><a href="/packages/search/?q=%2Btext/lex">Search module</a><a href="/reference-sources/text/lex.cinch" download="lex.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/string](../data/string.md), [prim/machine](../prim/machine.md), [text/lex/layout](lex/layout.md), [text/lex/token](lex/token.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Lex: token-level lexing and the layout pass.

Module scheme (design/base-library.md): `Text.*` is text processing
over String/Bytes. This module is the tokenization half of the P30
parsing toolkit (`Text.Parse` is the combinator half): it turns
UTF-8 source bytes into the located token stream the surface
grammar's EBNF consumes, WITH the deterministic layout pass already
applied ("the EBNF consumes explicit `{`, `;` and `}` tokens after a
deterministic layout pass", surface syntax and grammar, Layout and
lexing).

No drift from the layout spec is the design rule here. Every rule
this scanner implements cites the sentence it follows, and the
behavior is pinned token for token against the bootstrap compiler's
own lexer and layout pass (`seed/src/lexer.rs`,
`seed/src/layout.rs`) in `seed/tests/parsers.rs`: the
toolkit's token stream must agree with the compiler's on the shared
corpus (kind, spelling, line, column, virtual flag), so a spec
change that reaches the compiler cannot silently leave this module
behind. Where the two could disagree, this module follows the
compiler.

The lexical classes follow "Layout and lexing" and the local
amendments: identifiers with dash glue where a `-` is tight on both
sides between identifier characters, digits not continuing a name
(amendment section 8); a `-` tight only to what follows signing a
negative literal unless the previous character ends an expression
(amendment section 8); reserved punctuation matched longest first
(`::`, `->`, `<-`, `=>`, `[|`, `|]`, `$(`, the multiplicities, and
the bare reserved symbols `!`, `@`, `.`, `..`, `=`, `|`, `$`, `\`,
`~`); comment recognition taking priority over symbol identifiers;
`$` continuing an operator run (`<$>`) but never starting one;
strings supporting `\\`, `\"`, `\'`, `\n`, `\r`, `\t`, `\u{HEX}`
with a valid scalar; tabs rejected in indentation; line endings
normalizing to LF.

The self-hosting forms the compiler's own sources use are lexed
here, each as a token that carries what a parser needs:
  `#[name]`, `#[name(...)]` and `#[name=...]` attribute annotations
    (amendment section 5) become one `TAttr` token holding the inner
    text between `#[` and `]`;
  `prim` bodies (primitive operations and inline target IR
    specification section 2) become the `prim` keyword plus the
    balanced `{ ... }` region a registered family name opens, as
    the compiler emits it: `TPunct "{"`, one `TPrimFrag` token
    holding the verbatim inner IR text, and `TPunct "}"`;
  the tick name forms `'name` and `''T` (amendment section 12)
    become `TTickName` and `TTickType` tokens holding the name
    (only the `Char` literal form `'c'` stays a `TChar`).

Named refusals (malformed input each is an error naming itself,
never a silent drift): `RefusedAttr` for an attribute with no valid
name or no closing `]`, `RefusedPrim` for an unterminated `prim`
body fragment, and `RefusedTickName` for a tick that is neither a
`Char` literal nor a name. All three kinds stay exported names (a
module that mentions one keeps resolving, and `Text.Parse`'s error
vocabulary is unchanged); what moved is which inputs reach them: the
three well-formed forms above once refused and now lex to the
carrying tokens, so a refusal means malformed input, not a form
this module has not learned.

</details>

<details class="doc-synopsis"><summary>Synopsis (25 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-ErrorKind">ErrorKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ErrorKind</strong></code></li><li><a class="syn-name" href="#t-LToken">LToken</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LToken</strong></code></li><li><a class="syn-name" href="#t-Lexed">Lexed</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Lexed</strong></code></li><li><a class="syn-name" href="#t-Span">Span</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Span</strong></code></li><li><a class="syn-name" href="#t-Token">Token</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Token</strong></code></li><li><a class="syn-name" href="#v-bytes-slice">bytes-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-chars-bytes">chars-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chars-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-eq">eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-error-kind">error-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Error" title="text/lex/token.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-span">error-span</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Error" title="text/lex/token.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a></code></li><li><a class="syn-name" href="#v-kind-name">kind-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-lt-span">lt-span</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lt-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a></code></li><li><a class="syn-name" href="#v-lt-token">lt-token</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lt-token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li><a class="syn-name" href="#v-lt-virtual">lt-virtual</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lt-virtual</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-mk-ltoken">mk-ltoken</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mk-ltoken</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a></code></li><li><a class="syn-name" href="#v-render">render</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-source">source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code></li><li><a class="syn-name" href="#v-source-slice">source-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">source-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code></li><li><a class="syn-name" href="#v-span-col">span-col</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">span-col</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-span-end">span-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">span-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-span-line">span-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">span-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-span-start">span-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">span-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-tokens">tokens</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tokens</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L338" title="View source at line 338">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Error"><code><strong class="tok-constructor">Error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Error" title="text/lex/token.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ErrorKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ErrorKind</strong></code><span class="doc-sig-links"><a href="#t-ErrorKind" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Every rejection this module can produce. The layout kinds carry
the columns the compiler's diagnostics name; the refusal kinds are
the named unproductions of the module header.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TabInIndentation"><code><strong class="tok-constructor">TabInIndentation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-UnterminatedComment"><code><strong class="tok-constructor">UnterminatedComment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-UnterminatedString"><code><strong class="tok-constructor">UnterminatedString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-UnterminatedChar"><code><strong class="tok-constructor">UnterminatedChar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-BadEscape"><code><strong class="tok-constructor">BadEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-MalformedUnicodeEscape"><code><strong class="tok-constructor">MalformedUnicodeEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-NonScalarEscape"><code><strong class="tok-constructor">NonScalarEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-MalformedNumber"><code><strong class="tok-constructor">MalformedNumber</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-UnexpectedChar"><code><strong class="tok-constructor">UnexpectedChar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-MalformedTick"><code><strong class="tok-constructor">MalformedTick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-LayoutTooShallow"><code><strong class="tok-constructor">LayoutTooShallow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-MismatchedDelimiter"><code><strong class="tok-constructor">MismatchedDelimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-UnclosedDelimiter"><code><strong class="tok-constructor">UnclosedDelimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-InWithoutLet"><code><strong class="tok-constructor">InWithoutLet</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-InCrossesDelimiter"><code><strong class="tok-constructor">InCrossesDelimiter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-RefusedAttr"><code><strong class="tok-constructor">RefusedAttr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-RefusedPrim"><code><strong class="tok-constructor">RefusedPrim</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-RefusedTickName"><code><strong class="tok-constructor">RefusedTickName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code></li><li id="k-HeaderWhere"><code><strong class="tok-constructor">HeaderWhere</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code><div class="doc-child-prose">A where on a declaration or handler header: the column of the header whose body it was meant to open.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-LToken">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LToken</strong></code><span class="doc-sig-links"><a href="#t-LToken" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

A token with its span; the flag marks `{`, `;`, `}` inserted by
the layout pass (the compiler's `Token.virtual_`).

</div>
</article>

<article class="doc-entry" id="t-Lexed">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Lexed</strong></code><span class="doc-sig-links"><a href="#t-Lexed" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L373" title="View source at line 373">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Tokens"><code><strong class="tok-constructor">Tokens</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code></li><li id="k-Fail"><code><strong class="tok-constructor">Fail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Span">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Span</strong></code><span class="doc-sig-links"><a href="#t-Span" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

A source span: byte offsets [start, end) and the start position as
line and character column (the compiler's `Span` shape).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Span"><code><strong class="tok-constructor">Span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Token">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Token</strong></code><span class="doc-sig-links"><a href="#t-Token" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

One token of the surface grammar's tokenization: the lexical
classes of "Layout and lexing" after the local amendments. The
spelling payloads are the canonical forms the compiler's lexer
records: `TInt` is the canonical decimal digit string (hex folded,
underscores dropped, leading zeros stripped, a leading `-` for a
signed literal), `TFloat` the scanned decimal text, `TStr` the
decoded UTF-8 content, `TChar` the decoded scalar.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TVar"><code><strong class="tok-constructor">TVar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TCon"><code><strong class="tok-constructor">TCon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TOp"><code><strong class="tok-constructor">TOp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TInt"><code><strong class="tok-constructor">TInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TFloat"><code><strong class="tok-constructor">TFloat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TStr"><code><strong class="tok-constructor">TStr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TChar"><code><strong class="tok-constructor">TChar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TWord"><code><strong class="tok-constructor">TWord</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TPunct"><code><strong class="tok-constructor">TPunct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li><li id="k-TAttr"><code><strong class="tok-constructor">TAttr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">One #[...] attribute annotation: the inner text between #[ and ] (the compiler's Attr, whose name and raw argument text a parser splits out).</div></li><li id="k-TInnerAttr"><code><strong class="tok-constructor">TInnerAttr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">One #![...] inner module attribute: the inner text between #![ and ], read exactly as TAttr reads an outer one.</div></li><li id="k-TColon"><code><strong class="tok-constructor">TColon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">Tight : (x: T, Circle: Nat -&gt; Shape, (0: U128)), the typing separator.</div></li><li id="k-TQualSlash"><code><strong class="tok-constructor">TQualSlash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">Tight / (data/list/map, semigroup/(&lt;&gt;)): the module qualification separator.</div></li><li id="k-TProjDot"><code><strong class="tok-constructor">TProjDot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">Tight .</div></li><li id="k-TOpticDot"><code><strong class="tok-constructor">TOpticDot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">Leading .</div></li><li id="k-TLArrowOpt"><code><strong class="tok-constructor">TLArrowOpt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">&lt;-?, the flat short-circuiting bind inside do.</div></li><li id="k-TPrimFrag"><code><strong class="tok-constructor">TPrimFrag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">The verbatim inner text of a prim body's inline target-IR fragment (the compiler's Fragment): the balanced { ...</div></li><li id="k-TTickName"><code><strong class="tok-constructor">TTickName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">'name: the tick lexeme's symbol form (amendment section 12), the name lexword's shape, dashes included.</div></li><li id="k-TTickType"><code><strong class="tok-constructor">TTickType</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><div class="doc-child-prose">''T: the tick lexeme's type-name form (amendment section 12).</div></li><li id="k-TEOF"><code><strong class="tok-constructor">TEOF</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-bytes-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes-slice" title="Permalink">#</a><a href="/packages/stdlib/text/lex/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

The byte range [i, j) of a buffer as a fresh copy; a reversed or
out-of-bounds range yields the empty copy.

</div>
</article>

<article class="doc-entry" id="v-chars-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chars-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-chars-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/lex/source/#L156" title="View source at line 156">Source</a></span></div>
</article>

<article class="doc-entry" id="v-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-eq" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L151" title="View source at line 151">Source</a></span></div>
<div class="doc-body">

Token equality over the kind and its spelling: `Text.Parse`'s
token matchers compare with this.

</div>
</article>

<article class="doc-entry" id="v-error-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Error" title="text/lex/token.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a></code><span class="doc-sig-links"><a href="#v-error-kind" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L345" title="View source at line 345">Source</a></span></div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-ErrorKind" title="text/lex/token.ErrorKind">ErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L349" title="View source at line 349">Source</a></span></div>
</article>

<article class="doc-entry" id="v-error-span">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Error" title="text/lex/token.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a></code><span class="doc-sig-links"><a href="#v-error-span" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L341" title="View source at line 341">Source</a></span></div>
</article>

<article class="doc-entry" id="v-kind-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-kind-name" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L214" title="View source at line 214">Source</a></span></div>
</article>

<article class="doc-entry" id="v-lt-span">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lt-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a></code><span class="doc-sig-links"><a href="#v-lt-span" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L127" title="View source at line 127">Source</a></span></div>
</article>

<article class="doc-entry" id="v-lt-token">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lt-token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a></code><span class="doc-sig-links"><a href="#v-lt-token" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L135" title="View source at line 135">Source</a></span></div>
</article>

<article class="doc-entry" id="v-lt-virtual">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lt-virtual</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-lt-virtual" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L131" title="View source at line 131">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mk-ltoken">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mk-ltoken</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Token" title="text/lex/token.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a></code><span class="doc-sig-links"><a href="#v-mk-ltoken" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L124" title="View source at line 124">Source</a></span></div>
</article>

<article class="doc-entry" id="v-render">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-LToken" title="text/lex/token.LToken">LToken</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

The canonical rendering the drift tests compare against the
compiler's lexer: `kind:spelling@line:col`, with `!v` marking a
layout-inserted token. A spelling's `\` and newline characters
render as the two-character escapes `\\` and `\n`, so one token
is always one line of the rendering (the drift tests split on
lines); a `TChar` renders its scalar's UTF-8 text (the compiler
records the decoded char).

</div>
</article>

<article class="doc-entry" id="v-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code><span class="doc-sig-links"><a href="#v-source" title="Permalink">#</a><a href="/packages/stdlib/text/lex/source/#L2579" title="View source at line 2579">Source</a></span></div>
<div class="doc-body">

lex-tokens over a source `String`'s bytes.

</div>
</article>

<article class="doc-entry" id="v-source-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">source-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code><span class="doc-sig-links"><a href="#v-source-slice" title="Permalink">#</a><a href="/packages/stdlib/text/lex/source/#L2593" title="View source at line 2593">Source</a></span></div>
</article>

<article class="doc-entry" id="v-span-col">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">span-col</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-span-col" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L60" title="View source at line 60">Source</a></span></div>
</article>

<article class="doc-entry" id="v-span-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">span-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-span-end" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L52" title="View source at line 52">Source</a></span></div>
</article>

<article class="doc-entry" id="v-span-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">span-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-span-line" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L56" title="View source at line 56">Source</a></span></div>
</article>

<article class="doc-entry" id="v-span-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">span-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Span" title="text/lex/token.Span">Span</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-span-start" title="Permalink">#</a><a href="/packages/stdlib/text/lex/token/source/#L48" title="View source at line 48">Source</a></span></div>
</article>

<article class="doc-entry" id="v-tokens">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tokens</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/lex/token/#t-Lexed" title="text/lex/token.Lexed">Lexed</a></code><span class="doc-sig-links"><a href="#v-tokens" title="Permalink">#</a><a href="/packages/stdlib/text/lex/source/#L2575" title="View source at line 2575">Source</a></span></div>
</article>
