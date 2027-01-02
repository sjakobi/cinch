# data/time/monotonic

Monotonic clock readings for measuring elapsed time; never related to the civil calendar.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/time/monotonic</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/time/monotonic/source/">View source</a><a href="/packages/search/?q=%2Bdata/time/monotonic">Search module</a><a href="/reference-sources/data/time/monotonic.cinch" download="monotonic.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/machine](../machine.md), [data/option](../option.md), [data/ordering](../ordering.md), [data/time/duration](duration.md), [data/wide](../wide.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Time.Monotonic: a reading of the monotonic clock
(design/datetime.md, layer L0 "machine time", lane A).

A `Monotonic` answers "how long did that take?" and nothing else. It
is a count of nanoseconds since an origin the runtime picks at
start-up, so a single reading means nothing and only the difference
of two readings from the same process does. There is deliberately no
way to turn one into a `Timestamp` or a date: "when did that
happen?" is `Data.Time.Timestamp`'s question.

REPRESENTATION. One `I64` (what `cinch_clock_monotonic_ns` returns,
unconverted) behind the private constructor `MkMonotonic`. As for
`Duration`, the scalar is unboxed and the single-constructor `data`
wrapper is one 8-byte heap object per value (`cinch_alloc_ctor(8,
0)`); `#[repr(transparent)] record` does not remove the box in
native code and would make the type constructible by importers.

Design law shape. `monotonic-elapsed-between a b` is `b - a`, signed
and exact (the difference of two `I64`s always fits a `Duration`),
so it is antisymmetric (`elapsed-between b a` is its negation) and
zero on equal readings. `monotonic-checked-add m d` is the reading
`d` later, so `elapsed-between m (add m d)` is `d` whenever the sum
exists, and `checked-sub m d` is `checked-add m (neg d)`.
`monotonic-cmp` is the integer order, and it is the order of the
instants when both readings come from one process. The checks are
seed/tests/lib_time_a.rs.

NAMED REFUSALS (boundaries this module deliberately does not
cross):
  - conversion to or from wall-clock time: no function relates a
    `Monotonic` to a `Timestamp`.
  - readings from different processes or boots: the origin is
    per-process; comparing across processes is meaningless and the
    type cannot detect it.
  - a friend-only constructor: Cinch has no friend modules, so the
    raw constructor `monotonic-from-raw-nanos` is exported for
    `Effect.Time`. Only a clock reader should call it (tests use it
    to build fixed readings).
  - sums outside `I64` nanoseconds (about 292 years from the
    origin): `monotonic-checked-add` answers `None`, the
    `saturating-` twin clamps.
  - `Int`/`Nat` (bignums): neither appears.

Naming: every export is prefixed `monotonic-` (see
`Data.Time.Duration`'s header).

</details>

<details class="doc-synopsis" open><summary>Synopsis (9 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Monotonic">Monotonic</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Monotonic</strong></code></li><li><a class="syn-name" href="#v-checked-add">checked-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">checked-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code></li><li><a class="syn-name" href="#v-checked-sub">checked-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">checked-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code></li><li><a class="syn-name" href="#v-cmp">cmp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code></li><li><a class="syn-name" href="#v-elapsed-between">elapsed-between</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elapsed-between</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-raw-nanos">from-raw-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-raw-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code></li><li><a class="syn-name" href="#v-saturating-add">saturating-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code></li><li><a class="syn-name" href="#v-saturating-sub">saturating-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code></li><li><a class="syn-name" href="#v-to-raw-nanos">to-raw-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-raw-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Monotonic">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Monotonic</strong></code><span class="doc-sig-links"><a href="#t-Monotonic" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

Nanoseconds since the runtime's origin. Not exported (named
apart from the type so that `export Monotonic` does not export it).

<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/time/monotonic/#instances">data/time/monotonic</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/time/monotonic/#instances">data/time/monotonic</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-checked-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">checked-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code><span class="doc-sig-links"><a href="#v-checked-add" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

The reading `d` after `m` (before it for a negative `d`); `None`
when that leaves `I64` nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-checked-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">checked-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code><span class="doc-sig-links"><a href="#v-checked-sub" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

The reading `d` before `m`. Negation is total on durations.

</div>
</article>

<article class="doc-entry" id="v-cmp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code><span class="doc-sig-links"><a href="#v-cmp" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L117" title="View source at line 117">Source</a></span></div>
</article>

<article class="doc-entry" id="v-elapsed-between">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elapsed-between</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-elapsed-between" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

The time from `earlier` to `later`: `later - earlier`, negative
when the arguments are the other way round. Total: the difference
of two `I64`s has magnitude below 2^64, so the wrapping `I128`
subtraction is exact and the result is a duration.

</div>
</article>

<article class="doc-entry" id="v-from-raw-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-raw-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code><span class="doc-sig-links"><a href="#v-from-raw-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

RAW: wrap a monotonic clock word. For clock readers
(`Effect.Time.monotonic-now`) and tests only; a number that did
not come from this process's monotonic clock makes a reading that
compares meaninglessly with real ones.

</div>
</article>

<article class="doc-entry" id="v-saturating-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code><span class="doc-sig-links"><a href="#v-saturating-add" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

The same, clamped to the `I64` bounds.

</div>
</article>

<article class="doc-entry" id="v-saturating-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code><span class="doc-sig-links"><a href="#v-saturating-sub" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L114" title="View source at line 114">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-raw-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-raw-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-raw-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/monotonic/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

RAW: the clock word back (for logging and tracing; it is not a
time of day and not comparable across processes).

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Monotonic"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code> <span class="doc-inst-meta">Implicit · <code>data/time/monotonic.Eq_Monotonic</code></span></li>
<li id="i-Ord_Monotonic"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/monotonic/#t-Monotonic" title="data/time/monotonic.Monotonic">Monotonic</a></code> <span class="doc-inst-meta">Implicit · <code>data/time/monotonic.Ord_Monotonic</code></span></li>
</ul>
