# text/option-parser

Declarative option specifications, short/long forms, conversion, positionals, usage, and named parse errors.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/option-parser</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/option-parser/source/">View source</a><a href="/packages/search/?q=%2Btext/option-parser">Search module</a><a href="/reference-sources/text/option-parser.cinch" download="option-parser.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/char](../data/char.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/scan](scan.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.OptionParser: Ruby's `OptionParser` as a declarative flag
specification over an argv-shaped `List String`.

Module scheme (design/base-library.md): `Text.*` is conversion to and
from String/Bytes, and this is the argv reader of the `Text.*`
argument family (the Ruby `OptionParser` item of the P31 tooling port,
design/stdlib-parity-ruby.md). One `List OptionSpec` declares the whole
surface (short and long spelling, the named converter a value runs
through, the help text) and `parse-options` turns an argv into typed
bindings, with no per-option callback.

RELATION TO Text.Args. `Text.Args` is the low-level argv walker: it
takes `List ArgSpec` (an option NAME, no converter), returns the
occurrences in argv order as raw `String`s, and its named refusal is
exactly the short-option family (its header refuses `-abc` clusters and
`-o value`), so a short word falls through there as a positional value.
This module is the declarative layer ABOVE that grammar: it accepts a
superset of the same argv forms (adding short names, clusters and
prefix matching), binds each option at its declared type through the
converter, and renders the usage table. It does NOT delegate to
`Text.Args`, because the short forms `Text.Args` refuses are exactly the
forms this module must accept; the two agree on the long `--name` /
`--name=value` / `--name value` words, which the tests assert over one
shared argv.

The argv grammar (after the program name):

  --name          a long flag (no value)
  --name value    a long option and its separate value
  --name=value    the same, `=`-joined
  --abbrev        a unique long-name PREFIX (an exact name wins first)
  -n              a short flag
  -n value        a short option and its separate value
  -nvalue         the same, attached (a leading `=` is accepted:
                  `-n=value`)
  -abc            a cluster of short flags; the cluster breaks at the
                  first option that takes a value, whose value is the
                  rest of the cluster or the next word
  --              the end of options (every later word is a value)
  -               a positional value (the stdin-marker convention)
  bare word       a positional value

Law shape (what the tests assert): a value option binds the named
converter applied to its value spelling (`--count=3` binds the integer
3, and the `=`-joined and separated spellings agree), a binding is keyed
by the LONG name, a repeated option's LAST occurrence wins, positionals
keep argv order, and an argv outside the grammar returns a named error
with no partial result (the parse is total over admitted input, refusing
rather than guessing).

Named refusals (unproductions this module deliberately does not
implement; each is a named boundary, never a silent gap):
  `--[no-]name` negation and any boolean override spelling: a flag's
    presence is a `VBool True` binding, absence is no binding at all;
  per-option callbacks (Ruby's `on` blocks): the result is a value, not
    a handler, so there is no subcommand or `case` dispatch here;
  required options: every spec is optional (a must-occur option is the
    caller's check on `option-value`, or `Text.Args.Required`);
  single-dash LONG names (`-output`): a single dash always opens a short
    cluster, so `-output` reads as the cluster of `o`,`u`,...;
  leading-dash numerics (`-3`): a short-option word
    (`UnknownOption "-3"`), not a negative positional, unless it follows
    `--`;
  response files (`@file`) and environment fallbacks: argv only;
  a value on a flag (`--verbose=1`): `UnexpectedValue`;
  duplicate long names across specs: not diagnosed, the first spec in
    the list wins (the specification is the caller's to keep coherent).

</details>

<details class="doc-synopsis"><summary>Synopsis (23 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Converter">Converter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Converter</strong></code></li><li><a class="syn-name" href="#t-ParseError">ParseError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParseError</strong></code></li><li><a class="syn-name" href="#t-ParsedOptions">ParsedOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParsedOptions</strong></code></li><li><a class="syn-name" href="#t-Spec">Spec</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Spec</strong></code></li><li><a class="syn-name" href="#t-Value">Value</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code></li><li><a class="syn-name" href="#v-flag-present">flag-present</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flag-present</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-flags">flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-has">has</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-option-help">option-help</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">option-help</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-parse-options">parse-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a></code></li><li><a class="syn-name" href="#v-positionals">positionals</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">positionals</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-render-option-parse-error">render-option-parse-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-option-parse-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-spec-converter">spec-converter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spec-converter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Converter" title="text/option-parser.Converter">Converter</a></code></li><li><a class="syn-name" href="#v-spec-help">spec-help</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spec-help</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-spec-long">spec-long</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spec-long</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-spec-short">spec-short</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spec-short</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-spec-takes-value">spec-takes-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spec-takes-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-value">value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a></code></li><li><a class="syn-name" href="#v-value-bool">value-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-value-float">value-float</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-value-int">value-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-value-string">value-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-value-to-string">value-to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Converter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Converter</strong></code><span class="doc-sig-links"><a href="#t-Converter" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

The value converter family. `ConvFlag` takes no value: its presence
binds `VBool True`, which is the whole of a flag's information.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ConvString"><code><strong class="tok-constructor">ConvString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Converter" title="text/option-parser.Converter">Converter</a></code></li><li id="k-ConvInt"><code><strong class="tok-constructor">ConvInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Converter" title="text/option-parser.Converter">Converter</a></code></li><li id="k-ConvFloat"><code><strong class="tok-constructor">ConvFloat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Converter" title="text/option-parser.Converter">Converter</a></code></li><li id="k-ConvFlag"><code><strong class="tok-constructor">ConvFlag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Converter" title="text/option-parser.Converter">Converter</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ParseError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParseError</strong></code><span class="doc-sig-links"><a href="#t-ParseError" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

One error constructor per refusal: an unknown option (the spelling is
carried verbatim), a value option whose value is missing, a value that
fails its converter (the name and the offending spelling), an
ambiguous long-name prefix (the prefix and its candidates, in spec
order), and a value on a flag.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-UnknownOption"><code><strong class="tok-constructor">UnknownOption</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a></code></li><li id="k-MissingArgument"><code><strong class="tok-constructor">MissingArgument</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a></code></li><li id="k-InvalidValue"><code><strong class="tok-constructor">InvalidValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a></code></li><li id="k-AmbiguousOption"><code><strong class="tok-constructor">AmbiguousOption</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a></code></li><li id="k-UnexpectedValue"><code><strong class="tok-constructor">UnexpectedValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ParsedOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParsedOptions</strong></code><span class="doc-sig-links"><a href="#t-ParsedOptions" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

The parse result: the bindings keyed by long name (each name once,
holding its LAST occurrence) and the positional values in argv order.
Flags bind `VBool True`; `option-flags` is the flag subset of that
list.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ParsedOptions"><code><strong class="tok-constructor">ParsedOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Spec">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Spec</strong></code><span class="doc-sig-links"><a href="#t-Spec" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

One option's spec: an optional single-character short name, the
required long name (the binding key), the converter, and the help line
for `option-help`. `spec-takes-value` is derived from the converter
(every converter but `ConvFlag` consumes a value).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OptSpec"><code><strong class="tok-constructor">OptSpec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Converter" title="text/option-parser.Converter">Converter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Value">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code><span class="doc-sig-links"><a href="#t-Value" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

A bound value is one of the four converter images. `VBool` carries a
flag's presence.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-VString"><code><strong class="tok-constructor">VString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a></code></li><li id="k-VInt"><code><strong class="tok-constructor">VInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a></code></li><li id="k-VFloat"><code><strong class="tok-constructor">VFloat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a></code></li><li id="k-VBool"><code><strong class="tok-constructor">VBool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-flag-present">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flag-present</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-flag-present" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L209" title="View source at line 209">Source</a></span></div>
</article>

<article class="doc-entry" id="v-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-flags" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L216" title="View source at line 216">Source</a></span></div>
</article>

<article class="doc-entry" id="v-has">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">has</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-has" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L204" title="View source at line 204">Source</a></span></div>
</article>

<article class="doc-entry" id="v-option-help">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">option-help</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-option-help" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L539" title="View source at line 539">Source</a></span></div>
<div class="doc-body">

`option-help` renders one row per spec: the short/long spellings and
the value placeholder in a padded left column, then the help text, so
the rendered table names every declared option.

</div>
</article>

<article class="doc-entry" id="v-parse-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a></code><span class="doc-sig-links"><a href="#v-parse-options" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L254" title="View source at line 254">Source</a></span></div>
</article>

<article class="doc-entry" id="v-positionals">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">positionals</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-positionals" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L220" title="View source at line 220">Source</a></span></div>
</article>

<article class="doc-entry" id="v-render-option-parse-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-option-parse-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParseError" title="text/option-parser.ParseError">ParseError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-option-parse-error" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L241" title="View source at line 241">Source</a></span></div>
</article>

<article class="doc-entry" id="v-spec-converter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spec-converter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Converter" title="text/option-parser.Converter">Converter</a></code><span class="doc-sig-links"><a href="#v-spec-converter" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L127" title="View source at line 127">Source</a></span></div>
</article>

<article class="doc-entry" id="v-spec-help">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spec-help</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-spec-help" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L131" title="View source at line 131">Source</a></span></div>
</article>

<article class="doc-entry" id="v-spec-long">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spec-long</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-spec-long" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L123" title="View source at line 123">Source</a></span></div>
</article>

<article class="doc-entry" id="v-spec-short">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spec-short</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-spec-short" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L119" title="View source at line 119">Source</a></span></div>
</article>

<article class="doc-entry" id="v-spec-takes-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spec-takes-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Spec" title="text/option-parser.Spec">Spec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-spec-takes-value" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L135" title="View source at line 135">Source</a></span></div>
</article>

<article class="doc-entry" id="v-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-ParsedOptions" title="text/option-parser.ParsedOptions">ParsedOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a></code><span class="doc-sig-links"><a href="#v-value" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L200" title="View source at line 200">Source</a></span></div>
</article>

<article class="doc-entry" id="v-value-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-value-bool" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L170" title="View source at line 170">Source</a></span></div>
</article>

<article class="doc-entry" id="v-value-float">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-value-float" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L165" title="View source at line 165">Source</a></span></div>
</article>

<article class="doc-entry" id="v-value-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-value-int" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L160" title="View source at line 160">Source</a></span></div>
</article>

<article class="doc-entry" id="v-value-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-string" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L155" title="View source at line 155">Source</a></span></div>
</article>

<article class="doc-entry" id="v-value-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/option-parser/#t-Value" title="text/option-parser.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value-to-string" title="Permalink">#</a><a href="/packages/stdlib/text/option-parser/source/#L179" title="View source at line 179">Source</a></span></div>
<div class="doc-body">

The rendering (the `Text.*` conversion direction): a value's text for
diagnostics. The float uses the runtime's shortest round-trip decimal
(the same spelling `Data.Machine.f64-to-decimal` gives, which `Json`'s
printer uses).

</div>
</article>
