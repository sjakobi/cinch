# effect/coverage

Coverage collection/reporting utilities with explicit runtime and source metadata.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/coverage</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/coverage/source/">View source</a><a href="/packages/search/?q=%2Beffect/coverage">Search module</a><a href="/reference-sources/effect/coverage.cinch" download="coverage.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/monoid](../algebra/monoid.md), [algebra/semigroup](../algebra/semigroup.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/map](../data/map.md), [data/option](../data/option.md), [data/string](../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Coverage: the coverage recorder (Ruby's `Coverage`, the
recorder half).

Module scheme (design/base-library.md): `Effect.*` is the effect
system's vocabulary. This is the tooling member of that home, the
counterpart of `Effect.Log`/`Effect.Trace`: a pure value the
instrumentation stage accumulates into. The Ruby item
(design/stdlib-parity-ruby.md, "Tooling: `OptionParser`, `Benchmark`,
`Coverage`, `Minitest`") is `Coverage.peek_result`, a map from site
to hit count; the value half of that pair is the recorder here, the
reporting half is `coverage-report`.

WHAT THIS MODULE IS NOT. There is no source-level instrumentation in
this compiler: nothing in the pipeline emits per-site calls yet, and
this module does not add one. It is the RECORDER ONLY, the state a
generated instrumentation would accumulate into plus the reporting
over that state, with the call shape fixed so the eventual pass has a
target. An instrumenting pass must supply, per instrumented site,
exactly two things: a stable LABEL (a `String` naming the site, say
a source path with a line and column) and one `coverage-hit label`
call at that site. Nothing else: the recorder treats labels as
opaque, orders them by byte value only (`Ord String`), and merging
two recorders sums the counts at equal labels. The pass chooses its
own granularity (one label per function, per branch, or per basic
block) because granularity is a property of the labels it invents,
never of a type here. It is deliberately NOT the instrumentation: the
compiler does not know the set of "all the sites", so the recorder
can only report the labels it was hit with (see the refusals).

THE INTENDED CALL SHAPE (what the generated code does). One call per
site, threading the recorder:

  let c = coverage-hit "examples/fib.cinch:12:3" c in
  let c = coverage-hit "examples/fib.cinch:12:3" c in
  ...

Where the recorder lives is the pass's choice: as a pure value it
threads through the instrumented functions, and a caller wanting
per-run totals threads one recorder from `coverage-new` and reads
`coverage-report` when the run ends.

THE LAW SHAPE. `Coverage` is the hit multiset: `coverage-merge` is
keywise addition of the counts, so
  identity:      `coverage-merge coverage-new c` and
                 `coverage-merge c coverage-new` have the same
                 `coverage-counts` as `c` (the empty recorder is the
                 identity element);
  associativity: `coverage-merge (coverage-merge a b) c` and
                 `coverage-merge a (coverage-merge b c)` have the
                 same `coverage-counts`;
  agreement:     `coverage-total c` is the sum of the counts
                 `coverage-counts` reports.
The test asserts all three over sample recorders
(seed/tests/lib_coverage.rs). Commutativity also holds (addition
and the map union are symmetric) and is checked there, but it is not
the law anything depends on: only the keywise sum is observable.

NAMED REFUSALS (boundaries this module deliberately does not cross):
  instrumentation: the module is the recorder, not the pass; it never
    decides which sites exist and never emits a call;
  un-hit sites: a recorder reports exactly the labels it was hit
    with, so a site that never ran cannot appear (the "all the sites"
    list is the pass's, not the recorder's);
  granularity and label syntax: the label is an opaque `String`, so
    line-level vs statement-level, and any path/line/column encoding,
    are the pass's decisions, never a type or a parser here;
  representation exposure: the label tree is module-private (the
    `Data.Map` ordered map, decision D105), so every reachable
    recorder is a correct search tree and `coverage-counts` is always
    in ascending label order (D143's surface rule: the export list is
    exactly the named set);
  persistence and output: no file format and no `Coverage.result`
    serialization; `coverage-report` is a `String`, and writing it
    somewhere is the caller's (the `Effect.Fs` home's) business.

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Coverage">Coverage</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Coverage</strong></code></li><li><a class="syn-name" href="#v-counts">counts</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">counts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-hit">hit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a></code></li><li><a class="syn-name" href="#v-merge">merge</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">merge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a></code></li><li><a class="syn-name" href="#v-report">report</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-total">total</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">total</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Coverage">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Coverage</strong></code><span class="doc-sig-links"><a href="#t-Coverage" title="Permalink">#</a><a href="/packages/stdlib/effect/coverage/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

The recorder: hit counts keyed by site label. The tree is the
`Data.Map` ordered map, so a hit is a lookup plus an insert and
`coverage-counts` is the map's in-order walk.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Coverage"><code><strong class="tok-constructor">Coverage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/map/#t-Map" title="data/map.Map">Map</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-counts">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">counts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-counts" title="Permalink">#</a><a href="/packages/stdlib/effect/coverage/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Every site with its count, in ascending label order: the in-order
walk of the search tree, so the order is byte-wise on the label
(the `Ord String` the map is built over), independent of the order
the hits arrived in.

</div>
</article>

<article class="doc-entry" id="v-hit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a></code><span class="doc-sig-links"><a href="#v-hit" title="Permalink">#</a><a href="/packages/stdlib/effect/coverage/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Record one hit at `site`: the counter goes up by one, and a site
not seen before starts at one. This is the one call a generated
instrumentation makes per instrumented site.

</div>
</article>

<article class="doc-entry" id="v-merge">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">merge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a></code><span class="doc-sig-links"><a href="#v-merge" title="Permalink">#</a><a href="/packages/stdlib/effect/coverage/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Combine two recorders: the counts at equal labels add, and a label
present in only one side keeps its count. The identity element is
`coverage-new` and the operation is associative (the header's law
shape; the test checks both over sample recorders).

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/effect/coverage/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

A recorder with no hits (the merge identity).

</div>
</article>

<article class="doc-entry" id="v-report">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-report" title="Permalink">#</a><a href="/packages/stdlib/effect/coverage/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

The report: one line per site, `label` TAB count NEWLINE, then a
final `total` TAB total NEWLINE. An empty recorder is the total
line alone (`total\t0\n`), with no site lines.
The lines are combined once by `mconcat` (String's is one buffer);
nesting `<>` would re-copy the rest of the report at every site.

</div>
</article>

<article class="doc-entry" id="v-total">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">total</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/coverage/#t-Coverage" title="effect/coverage.Coverage">Coverage</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-total" title="Permalink">#</a><a href="/packages/stdlib/effect/coverage/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

The sum of every count: the number of hits recorded.

</div>
</article>
