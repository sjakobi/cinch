# text/regex

Regular-expression parsing/matching and replacement under the module's admitted regex language.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/regex</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/regex/source/">View source</a><a href="/packages/search/?q=%2Btext/regex">Search module</a><a href="/reference-sources/text/regex.cinch" download="regex.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/monoid](../algebra/monoid.md), [algebra/semigroup](../algebra/semigroup.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/search](../data/bytes/search.md), [data/char](../data/char.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Regex: RE2-style regular expressions with linear-time matching.

The engine is a Pike VM (a Thompson NFA simulation with capture
slots and thread priority): one pass over the input, at most one
thread per program instruction per position, so a match costs
O(input * program) instruction dispatches BY CONSTRUCTION and no
input can make it cost more. A backtracking engine's ReDoS surface
(the classic `(a+)+b` against a long run of `a`) does not exist
here: there is no backtracking to blow up. The claim is pinned
step-for-step and against the clock in `seed/tests/regex.rs`.

THE PATTERN LANGUAGE (the RE2 subset):
  literals and escapes: `\n \r \t \f \v`, `\<punctuation>` as the
    literal character, `\xHH` and `\x{HEX}` for scalar values;
  classes: `[abc]`, `[^abc]`, ranges `[a-z]`, the shorthands
    `\d \D \w \W \s \S`; a `]` first in the class is a literal,
    a `-` first or last is a literal;
  `.` matches one Unicode scalar value except LF (this subset has
    no flag surface, so `.` never matches LF);
  repetition: `*` `+` `?`, `{n}` `{n,}` `{n,m}` (each bound at
    most 1000), each with a lazy `?` suffix (`a*?`, `a{2,4}?`);
  alternation `|`, grouping `( ... )` and `(?: ... )`;
  captures: numbered groups; group 0 is the whole match;
  anchors: `^` `\$` at the text start and end (no multiline mode),
    `\b` `\B` at word boundaries (ASCII word characters).

SEMANTICS are leftmost-first, the Ruby/Perl order: the earliest
start position wins and, at that position, the first alternative
in backtracking order wins (`a` before `ab` in `(a|ab)`), with
greedy quantifiers before lazy ones. Capture slots record the
winning (highest priority) path, exactly as a backtracking engine
would report them.

NAMED REFUSALS (each error names itself; nothing silently
misbehaves): backreferences and digit escapes (`\1`, `\0`:
backreference-refused), lookahead and lookbehind (`(?=`, `(?!`,
`(?<=`, `(?<!`: lookaround-refused), named capture groups
(`(?<name>`, `(?P<name>`: named-group-refused), inline flags and
other `(?` extensions (flag-group-refused), possessive quantifiers
(`a*+`: possessive-refused), nested quantifiers (`a**`:
nested-repeat-refused), quantifiers over empty-width assertions
(`^*`: empty-width-repeat-refused), `\p{...}` Unicode property
classes (unicode-property-refused: they need the Unicode character
database, which the UTF-8 layers do not carry), the `\A \Z \z \G`
anchor aliases and every other unknown letter escape
(unsupported-escape), malformed counts (`a{2,1}`:
invalid-repeat-range; `a{`: invalid-repeat-syntax), bounds above
the 1000 repeat cap (repeat-limit-exceeded), programs above 65536
instructions after repeat expansion (program-too-large), and the
structural errors: unterminated-class, unterminated-group,
unmatched-close-paren, trailing-backslash, invalid-hex-escape,
invalid-class-range, dangling-quantifier.

UNICODE SCOPE (what the UTF-8 layers permit, and what they do
not): matching operates on Unicode scalar values, never bytes:
`.` consumes one scalar, classes range over scalar values,
captures span scalar boundaries, `\x{...}` names any scalar, and
match spans report byte offsets into the UTF-8 subject. What is
NOT here, because the UTF-8 machinery carries no Unicode character
database: canonical normalization (NFC/NFD/NFKC/NFKD), grapheme
clusters, locale-aware casing, and `\p{...}` property classes.
Precomposed and decomposed spellings of one grapheme are different
inputs to this engine; the boundary is pinned in the tests.

Module scheme (design/base-library.md): `Text.*` is text
processing over String/Bytes. The regex-driven scanning family
(scan, split, replace) rides on this engine and lives here beside
it; `Text.Scan` holds the literal-string scanning and formatting
utilities.

</details>

<details class="doc-synopsis"><summary>Synopsis (22 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Match">Match</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Match</strong></code></li><li><a class="syn-name" href="#t-Regex">Regex</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Regex</strong></code></li><li><a class="syn-name" href="#v-count">count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-escape">escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-match">match</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a></code></li><li><a class="syn-name" href="#v-match-counted">match-counted</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-counted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-match-end">match-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-match-group">match-group</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-match-group-count">match-group-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-group-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-match-start">match-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-match-text">match-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-parse-regex">parse-regex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-regex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a></code></li><li><a class="syn-name" href="#v-render-error">render-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-replace-all">replace-all</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">replace-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-replace-all-template">replace-all-template</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">replace-all-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-replace-first">replace-first</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">replace-first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-replace-first-template">replace-first-template</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">replace-first-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-scan">scan</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a></code></li><li><a class="syn-name" href="#v-scan-texts">scan-texts</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scan-texts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-search-from">search-from</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">search-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a></code></li><li><a class="syn-name" href="#v-split">split</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

The named refusals and structural errors: one constructor per
refusal so each error names itself, with the pattern's scalar
offset for the report.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BackreferenceRefused"><code><strong class="tok-constructor">BackreferenceRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-LookaroundRefused"><code><strong class="tok-constructor">LookaroundRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-NamedGroupRefused"><code><strong class="tok-constructor">NamedGroupRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-FlagGroupRefused"><code><strong class="tok-constructor">FlagGroupRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-UnicodePropertyRefused"><code><strong class="tok-constructor">UnicodePropertyRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-UnsupportedEscape"><code><strong class="tok-constructor">UnsupportedEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-PossessiveRefused"><code><strong class="tok-constructor">PossessiveRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-NestedRepeatRefused"><code><strong class="tok-constructor">NestedRepeatRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-EmptyWidthRepeatRefused"><code><strong class="tok-constructor">EmptyWidthRepeatRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-DanglingQuantifier"><code><strong class="tok-constructor">DanglingQuantifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-RepeatLimitExceeded"><code><strong class="tok-constructor">RepeatLimitExceeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-InvalidRepeatSyntax"><code><strong class="tok-constructor">InvalidRepeatSyntax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-InvalidRepeatRange"><code><strong class="tok-constructor">InvalidRepeatRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-InvalidClassRange"><code><strong class="tok-constructor">InvalidClassRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-UnterminatedClass"><code><strong class="tok-constructor">UnterminatedClass</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-UnterminatedGroup"><code><strong class="tok-constructor">UnterminatedGroup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-UnmatchedCloseParen"><code><strong class="tok-constructor">UnmatchedCloseParen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-TrailingBackslash"><code><strong class="tok-constructor">TrailingBackslash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-InvalidHexEscape"><code><strong class="tok-constructor">InvalidHexEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-ProgramTooLarge"><code><strong class="tok-constructor">ProgramTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li><li id="k-InvalidPatternSyntax"><code><strong class="tok-constructor">InvalidPatternSyntax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Match">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Match</strong></code><span class="doc-sig-links"><a href="#t-Match" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L928" title="View source at line 928">Source</a></span></div>
<div class="doc-body">

A match: byte offsets into the subject and one text per group
(index 0 is the whole match; a group that did not participate is
None).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Match"><code><strong class="tok-constructor">Match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Regex">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Regex</strong></code><span class="doc-sig-links"><a href="#t-Regex" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L829" title="View source at line 829">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Regex"><code><strong class="tok-constructor">Regex</strong>: <span class="tok-constructor">Prog</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">RegexMeta</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-count" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1643" title="View source at line 1643">Source</a></span></div>
<div class="doc-body">

Count the matches (the scan's length).

</div>
</article>

<article class="doc-entry" id="v-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-escape" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1191" title="View source at line 1191">Source</a></span></div>
<div class="doc-body">

Escape the regex metacharacters in a literal string, so the
result matches exactly that string (Ruby's Regexp.escape).

</div>
</article>

<article class="doc-entry" id="v-match">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a></code><span class="doc-sig-links"><a href="#v-match" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1547" title="View source at line 1547">Source</a></span></div>
<div class="doc-body">

The leftmost-first match of the pattern anywhere in the string.

</div>
</article>

<article class="doc-entry" id="v-match-counted">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-counted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-match-counted" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1552" title="View source at line 1552">Source</a></span></div>
<div class="doc-body">

The match and the engine's VM dispatch count (the ReDoS pin:
this counter is the wall-clock-independent measure of work).

</div>
</article>

<article class="doc-entry" id="v-match-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-match-end" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L935" title="View source at line 935">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-group">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-match-group" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L947" title="View source at line 947">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-group-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-group-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-match-group-count" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L953" title="View source at line 953">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-match-start" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L931" title="View source at line 931">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-match-text" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L939" title="View source at line 939">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse-regex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-regex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a></code><span class="doc-sig-links"><a href="#v-parse-regex" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L961" title="View source at line 961">Source</a></span></div>
<div class="doc-body">

Compile a pattern. The parser is strict about quantifier
position: `{` right after an atom MUST be a valid quantifier
(escape it as `\{` for a literal brace there); a bare `{`
elsewhere is a literal.

</div>
</article>

<article class="doc-entry" id="v-render-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Error" title="text/regex.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-error" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L237" title="View source at line 237">Source</a></span></div>
</article>

<article class="doc-entry" id="v-replace-all">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">replace-all</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-replace-all" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1648" title="View source at line 1648">Source</a></span></div>
<div class="doc-body">

Replace every match with `f` applied to it (the text between
matches is copied through unchanged).

</div>
</article>

<article class="doc-entry" id="v-replace-all-template">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">replace-all-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-replace-all-template" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1671" title="View source at line 1671">Source</a></span></div>
</article>

<article class="doc-entry" id="v-replace-first">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">replace-first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-replace-first" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1652" title="View source at line 1652">Source</a></span></div>
</article>

<article class="doc-entry" id="v-replace-first-template">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">replace-first-template</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-replace-first-template" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1676" title="View source at line 1676">Source</a></span></div>
</article>

<article class="doc-entry" id="v-scan">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a></code><span class="doc-sig-links"><a href="#v-scan" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1585" title="View source at line 1585">Source</a></span></div>
</article>

<article class="doc-entry" id="v-scan-texts">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scan-texts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-scan-texts" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1614" title="View source at line 1614">Source</a></span></div>
</article>

<article class="doc-entry" id="v-search-from">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">search-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Match" title="text/regex.Match">Match</a></code><span class="doc-sig-links"><a href="#v-search-from" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1563" title="View source at line 1563">Source</a></span></div>
<div class="doc-body">

The leftmost-first match starting at or after byte offset
`from` (`^` still means the text start; `from` only bounds
where matches may begin).

</div>
</article>

<article class="doc-entry" id="v-split">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-split" title="Permalink">#</a><a href="/packages/stdlib/text/regex/source/#L1625" title="View source at line 1625">Source</a></span></div>
<div class="doc-body">

Split at every match (the separators are removed; a captured
group is not echoed into the output). Trailing empty pieces are
dropped, Ruby's default.

</div>
</article>
