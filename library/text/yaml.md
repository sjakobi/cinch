# text/yaml

The module's supported YAML subset, structured values, and named parse errors; not an assertion of every YAML feature.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/yaml</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/yaml/source/">View source</a><a href="/packages/search/?q=%2Btext/yaml">Search module</a><a href="/reference-sources/text/yaml.cinch" download="yaml.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/char](../data/char.md), [data/int](../data/int.md), [data/json](../data/json.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Yaml: the YAML safe data subset: text to `Json` values and back.

Module scheme (design/base-library.md): `Text.*` is conversion to and
from String/Bytes, and this module is the P37 serialization family's
YAML member (design/stdlib-parity-ruby.md: Ruby's YAML loads are the
classic arbitrary-object-deserialization CVE, so the port is a
REDESIGN, not a translation). It speaks the JSON family's value
vocabulary (`Data.Json`'s `Json`, decision D148) so the codec family
has one shape: `yaml-parse :: String -> Result YamlError Json` and
`yaml-print :: Json -> String`. Like `Text.Json`/`Text.Args` it is an
ordinary importable module beside the entry, not a base-layer module
(the P30/P31 pattern, D309). Unlike them it imports the embedded
family's homes only (no `Text.Lex`/`Text.Parse`), so it can itself be
embedded without dragging a source module in behind it.

THE SAFE SUBSET LAW. A general YAML loader's expressive power is TYPE
CONSTRUCTION: a tag names a class and the loader instantiates it
(`!ruby/object`, `!!python/object/apply`), which is arbitrary
behaviour and arbitrary data flowing from an untrusted document into
the process. The safe subset is exactly the value forms the `Json`
family can hold, and the law this module must satisfy is: a document
parses to a finite tree of `Json` nodes, scalars typed only as
integer, float, boolean, null or string, with no node referring to
another, so parsing cannot construct an object, cannot invoke
anything, and cannot produce a cyclic or shared structure. An alias
resolves to a COPY of the anchored node (the safe form: the document's
text expands into data and no reference is materialized), and an alias
that reaches its own anchor is refused rather than expanded forever.
Alias expansion costs what the produced value costs; there is no
separate expansion budget, and the classic self-referential blowup is
the refused cycle, not a memory cliff.

THE ROUND-TRIP LAW. `yaml-print` is total, and `yaml-parse` accepts
its output: `yaml-parse (yaml-print v)` is `Ok v` for every value
whose spine is well formed (`JObj`/`JArr` cons spines ended by
`JObjEnd`/`JArrEnd`), whose floats are finite, and whose strings are
UTF-8. Two renderings carry the round trip on the printer's side:
a string that would re-read as a number, a boolean, null or an
indicator-led token is quoted, so its type survives; a non-finite
float renders `null` (Text.Json's choice, D310), the one rendering
that is not a round trip, and the law covers the finite domain.
Printing is block style (indentation carries the structure the parser
reads), with no trailing newline.

THE KEY LAW. A mapping key is its TEXT: `Json` carries `String` keys
(D148), so a plain key is not typed (`1:` and `"1":` are the same
key, as they are in the JSON data model), and a non-scalar key has no
representation at all and is refused.

NAMED REFUSALS (each is a named error kind with the offending text in
its message, never a silent misread):
  tags of any kind: `!!` and custom `!tag` are refused before the
    node behind them is read, because a tag's only job is to select a
    constructed type (YamlUnsupportedTag);
  object-constructing tags: `!ruby/object` and the runtime-namespace
    families (`ruby/`, `python/`, `perl/`, `java/`, `php/`,
    `dotnet/`, `golang/`, `lua/`) get their own kind, because the
    deserialization CVE this port exists to close is exactly this
    form (YamlObjectTag);
  merge keys `<<`: not implemented, so a plain `<<` key is refused
    rather than kept as an ordinary key (YamlMergeKey);
  multi-document streams: one document per call; a second `---` is
    refused (YamlMultiDocument);
  directives (`%YAML`, `%TAG`): refused, since a directive's whole
    purpose is to change how tags resolve (YamlDirective);
  non-scalar and explicit (`?`) mapping keys (YamlComplexKey);
  duplicate keys in one mapping, refused like Text.Json because
    canonical identity needs unique names (YamlDuplicateKey);
  scalars outside the safe typing: the `.inf`/`.nan` spellings the
    core schema types as non-finite floats, which the finite `JFloat`
    domain cannot carry (YamlUnsupportedScalar);
  an alias with no earlier anchor (YamlUndefinedAlias), and an alias
    that reaches its own anchor (YamlAliasCycle).

BOUNDARIES (forms deliberately narrowed, each a named syntax error
rather than a guess): multi-line plain and quoted scalars (a scalar
closes on its line, which also refuses a folded flow scalar); tabs in
indentation; a block collection starting on its mapping key's line;
a block collection starting on the `---` marker line; a flow mapping
key containing a `:` (a plain flow key ends at its first `:`, so the
1.1-style `{a:1}` reads as `a` -> `1`, while `{http://x: 1}` is a
named syntax error rather than a silent split); sexagesimal and
`0x`/`0o`/`_` separated numeric spellings (the core schema has no
such forms, so they stay strings).

The intermediate parse tree (anchors, aliases, block-scalar lines)
and every constructor of it are module-private (D143's surface rule,
D308's constructor privacy): the surface is `YamlError` plus the two
functions.

</details>

<details class="doc-synopsis" open><summary>Synopsis (9 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-ErrorKind">ErrorKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ErrorKind</strong></code></li><li><a class="syn-name" href="#v-error-column">error-column</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-column</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-error-kind">error-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li><a class="syn-name" href="#v-error-line">error-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li><li><a class="syn-name" href="#v-print">print</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-render-error">render-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Error"><code><strong class="tok-constructor">Error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ErrorKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ErrorKind</strong></code><span class="doc-sig-links"><a href="#t-ErrorKind" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SyntaxError"><code><strong class="tok-constructor">SyntaxError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-IndentationError"><code><strong class="tok-constructor">IndentationError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-UnsupportedTag"><code><strong class="tok-constructor">UnsupportedTag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-ObjectTag"><code><strong class="tok-constructor">ObjectTag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-MergeKey"><code><strong class="tok-constructor">MergeKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-MultiDocument"><code><strong class="tok-constructor">MultiDocument</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-UndefinedAlias"><code><strong class="tok-constructor">UndefinedAlias</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-AliasCycle"><code><strong class="tok-constructor">AliasCycle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-Directive"><code><strong class="tok-constructor">Directive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-ComplexKey"><code><strong class="tok-constructor">ComplexKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-DuplicateKey"><code><strong class="tok-constructor">DuplicateKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li><li id="k-UnsupportedScalar"><code><strong class="tok-constructor">UnsupportedScalar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/yaml/#instances">text/yaml</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-error-column">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-column</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-error-column" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L152" title="View source at line 152">Source</a></span></div>
</article>

<article class="doc-entry" id="v-error-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code><span class="doc-sig-links"><a href="#v-error-kind" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L144" title="View source at line 144">Source</a></span></div>
</article>

<article class="doc-entry" id="v-error-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-error-line" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L148" title="View source at line 148">Source</a></span></div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L156" title="View source at line 156">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L1758" title="View source at line 1758">Source</a></span></div>
</article>

<article class="doc-entry" id="v-print">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-print" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L1603" title="View source at line 1603">Source</a></span></div>
</article>

<article class="doc-entry" id="v-render-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-Error" title="text/yaml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-error" title="Permalink">#</a><a href="/packages/stdlib/text/yaml/source/#L176" title="View source at line 176">Source</a></span></div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_YamlErrorKind"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/yaml/#t-ErrorKind" title="text/yaml.ErrorKind">ErrorKind</a></code> <span class="doc-inst-meta">Implicit · <code>text/yaml.Eq_YamlErrorKind</code></span></li>
</ul>
