# text/path

Portable slash-path lexical operations and checked shell patterns with reusable compiled matchers and exact SIMD scans.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/path</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/path/source/">View source</a><a href="/packages/search/?q=%2Btext/path">Search module</a><a href="/reference-sources/text/path.cinch" download="path.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Portable lexical operations and shell patterns for slash-separated UTF-8 paths.
Only / separates components; backslashes, drive letters and NUL are ordinary
path text. Cleaning resolves dots lexically without touching the filesystem.
Matching supports *, ?, escaped literals and nonempty Unicode range classes.
Stars never consume /; classes can explicitly match it. Patterns are checked
completely before matching, including patterns whose first term fails.
Complete scans use portable 16-byte SIMD lanes with bounded loads and exact tails.

</details>

<details class="doc-synopsis" open><summary>Synopsis (13 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Pattern">Pattern</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pattern</strong></code></li><li><a class="syn-name" href="#t-PatternError">PatternError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PatternError</strong></code></li><li><a class="syn-name" href="#v-base">base</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-clean">clean</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-dir">dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ext">ext</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-is-absolute">is-absolute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-join">join</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-match">match</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-PatternError" title="text/path.PatternError">PatternError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-pattern">pattern</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-PatternError" title="text/path.PatternError">PatternError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-Pattern" title="text/path.Pattern">Pattern</a></code></li><li><a class="syn-name" href="#v-pattern-error-message">pattern-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pattern-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-PatternError" title="text/path.PatternError">PatternError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-pattern-match">pattern-match</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pattern-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-Pattern" title="text/path.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-split">split</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Pattern">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pattern</strong></code><span class="doc-sig-links"><a href="#t-Pattern" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L429" title="View source at line 429">Source</a></span></div>
<div class="doc-body">

An immutable, fully checked shell pattern reusable across independent path names.

</div>
</article>

<article class="doc-entry" id="t-PatternError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PatternError</strong></code><span class="doc-sig-links"><a href="#t-PatternError" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

A shell pattern contains an incomplete escape or malformed Unicode range class.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidPathPattern"><code><strong class="tok-constructor">InvalidPathPattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-PatternError" title="text/path.PatternError">PatternError</a></code><div class="doc-child-prose">The complete pattern cannot be interpreted by the shell-pattern grammar.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-base">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-base" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L279" title="View source at line 279">Source</a></span></div>
<div class="doc-body">

Return the final nonempty component, / for slash-only paths, and . for empty input.

</div>
</article>

<article class="doc-entry" id="v-clean">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clean</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-clean" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Lexically collapse separators and dot components; an empty result becomes .
Rooted parent components stop at /; leading relative parent components are retained.

</div>
</article>

<article class="doc-entry" id="v-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-dir" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L295" title="View source at line 295">Source</a></span></div>
<div class="doc-body">

Return the cleaned directory portion, using . when no directory is present.

</div>
</article>

<article class="doc-entry" id="v-ext">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ext" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Return the final dot and following bytes of the last component, or empty text.
Leading dots count as extensions; a path ending in / has no extension.

</div>
</article>

<article class="doc-entry" id="v-is-absolute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-absolute" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

Whether a path starts with /; no normalization or filesystem lookup is performed.

</div>
</article>

<article class="doc-entry" id="v-join">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-join" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

Join nonempty path elements with / and clean the result; all-empty input returns empty text.
Later absolute-looking elements do not discard preceding elements.

</div>
</article>

<article class="doc-entry" id="v-match">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-PatternError" title="text/path.PatternError">PatternError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-match" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L630" title="View source at line 630">Source</a></span></div>
<div class="doc-body">

Check and match a shell pattern against the entire UTF-8 path name.

</div>
</article>

<article class="doc-entry" id="v-pattern">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pattern</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-PatternError" title="text/path.PatternError">PatternError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-Pattern" title="text/path.Pattern">Pattern</a></code><span class="doc-sig-links"><a href="#v-pattern" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Parse a complete pattern, rejecting malformed suffixes even when an earlier term cannot match.

</div>
</article>

<article class="doc-entry" id="v-pattern-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pattern-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-PatternError" title="text/path.PatternError">PatternError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-pattern-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L414" title="View source at line 414">Source</a></span></div>
<div class="doc-body">

Render the stable malformed-pattern diagnostic.

</div>
</article>

<article class="doc-entry" id="v-pattern-match">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pattern-match</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/path/#t-Pattern" title="text/path.Pattern">Pattern</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-pattern-match" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L626" title="View source at line 626">Source</a></span></div>
<div class="doc-body">

Match a reusable checked pattern against an entire path name.
Pattern state and path text remain immutable across repeated calls.

</div>
</article>

<article class="doc-entry" id="v-split">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-split" title="Permalink">#</a><a href="/packages/stdlib/text/path/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Split immediately after the final slash, preserving repeated and trailing separators.

</div>
</article>
