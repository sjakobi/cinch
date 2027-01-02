# text/args

Command-line argument processing and its named value/error vocabulary.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/args</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/args/source/">View source</a><a href="/packages/search/?q=%2Btext/args">Search module</a><a href="/reference-sources/text/args.cinch" download="args.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../algebra/semigroup.md), [data/bool](../data/bool.md), [data/char](../data/char.md), [data/list](../data/list.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Args: CLI argument parsing over an argv-shaped `List String`.

Module scheme (design/base-library.md): `Text.*` is conversion to
and from String/Bytes; this is the driver port's argument reader (a
small `Text.Args`-shape module, P31): named options and positional
values out of `argv`, with named errors.

The argv grammar (after the program name):

  `--name`         a flag occurrence (`FlagSpec`)
  `--name value`   a value occurrence (`ValueSpec`)
  `--name=value`   the same, spelled inline
  `--`             the end of options; every later word is a value
  bare word        a positional value

A `Required`-wrapped spec must occur (a missing one is
`MissingRequired`); every other spec is optional. Occurrences keep
argv order (an option may repeat). `render-argv` renders an `Args`
back through the `--name=value` spelling, so the round trip
`parse-args specs (render-argv a) == Ok a` holds for well-formed
`a` (asserted over sample argvs in seed/tests/json.rs).

Named refusals (unproductions this module deliberately does not
implement; each is a named boundary, never a silent gap):
  short-option clusters (`-abc`) and `-o value` single-dash forms:
    long options only (the Cinch driver spells `--output`);
  option-argument syntax beyond `--name=value` and `--name value`;
  `--name=` with an empty value: the value is the empty string
    (an occurrence, not a refusal).

</details>

<details class="doc-synopsis" open><summary>Synopsis (11 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ArgSpec">ArgSpec</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ArgSpec</strong></code></li><li><a class="syn-name" href="#t-Args">Args</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Args</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-OptVal">OptVal</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptVal</strong></code></li><li><a class="syn-name" href="#v-opt-name">opt-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-opt-value">opt-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-options">options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-ArgSpec" title="text/args.ArgSpec">ArgSpec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a></code></li><li><a class="syn-name" href="#v-render-argv">render-argv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-argv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-render-error">render-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-values">values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ArgSpec">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ArgSpec</strong></code><span class="doc-sig-links"><a href="#t-ArgSpec" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

One option's spec: a flag (no value), a value option, or a
required wrapper around either.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FlagSpec"><code><strong class="tok-constructor">FlagSpec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-ArgSpec" title="text/args.ArgSpec">ArgSpec</a></code></li><li id="k-ValueSpec"><code><strong class="tok-constructor">ValueSpec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-ArgSpec" title="text/args.ArgSpec">ArgSpec</a></code></li><li id="k-Required"><code><strong class="tok-constructor">Required</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-ArgSpec" title="text/args.ArgSpec">ArgSpec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-ArgSpec" title="text/args.ArgSpec">ArgSpec</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Args">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Args</strong></code><span class="doc-sig-links"><a href="#t-Args" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

The parse result: the option occurrences in argv order and the
positional values in argv order.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Args"><code><strong class="tok-constructor">Args</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

The named errors: an option the specs do not know, a value option
without its value, a value on a flag, a required spec that did
not occur.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-UnknownOption"><code><strong class="tok-constructor">UnknownOption</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a></code></li><li id="k-MissingValue"><code><strong class="tok-constructor">MissingValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a></code></li><li id="k-UnexpectedValue"><code><strong class="tok-constructor">UnexpectedValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a></code></li><li id="k-MissingRequired"><code><strong class="tok-constructor">MissingRequired</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OptVal">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptVal</strong></code><span class="doc-sig-links"><a href="#t-OptVal" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

One option occurrence: its name and its value (a flag's value is
`None`).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OptVal"><code><strong class="tok-constructor">OptVal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-opt-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-opt-name" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L60" title="View source at line 60">Source</a></span></div>
</article>

<article class="doc-entry" id="v-opt-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-opt-value" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L64" title="View source at line 64">Source</a></span></div>
</article>

<article class="doc-entry" id="v-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-OptVal" title="text/args.OptVal">OptVal</a></code><span class="doc-sig-links"><a href="#v-options" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L73" title="View source at line 73">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-ArgSpec" title="text/args.ArgSpec">ArgSpec</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

The argv walk: options and values accumulate in order; `--` ends
the options.

</div>
</article>

<article class="doc-entry" id="v-render-argv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-argv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-argv" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

The canonical argv of one parse: `--name=value` per value
occurrence, `--name` per flag, then the positional values.

</div>
</article>

<article class="doc-entry" id="v-render-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Error" title="text/args.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-error" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L90" title="View source at line 90">Source</a></span></div>
</article>

<article class="doc-entry" id="v-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/args/#t-Args" title="text/args.Args">Args</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-values" title="Permalink">#</a><a href="/packages/stdlib/text/args/source/#L77" title="View source at line 77">Source</a></span></div>
</article>
