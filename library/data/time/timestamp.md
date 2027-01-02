# data/time/timestamp

Instants on the Unix time line with nanosecond precision and checked arithmetic.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/time/timestamp</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/time/timestamp/source/">View source</a><a href="/packages/search/?q=%2Bdata/time/timestamp">Search module</a><a href="/reference-sources/data/time/timestamp.cinch" download="timestamp.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/machine](../machine.md), [data/option](../option.md), [data/ordering](../ordering.md), [data/time/duration](duration.md), [data/wide](../wide.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Time.Timestamp: an instant on the Unix time line
(design/datetime.md, layer L0 "machine time", lane A).

A `Timestamp` answers "when did that happen?": a count of
nanoseconds since 1970-01-01T00:00:00Z, with no leap seconds (Unix
time, as in Jiff and Temporal). It has no calendar fields and no
zone. Showing one to a person needs a `TimeZone`
(`Data.Time.Offset`, `Data.Time.Zone`), and that conversion is the
only road from machine time to civil time. The representation
constructor is not exported, so an out-of-range instant has no
representation.

REPRESENTATION. One `I128` nanosecond count behind the private
constructor `MkTimestamp` (the same shape and the same one-allocation
wrapper cost as `Data.Time.Duration`; see its header).

RANGE (T3). `-9999-01-02T01:59:59Z ..= 9999-12-30T22:00:00.999999999Z`
(`min-timestamp`, `max-timestamp`), Jiff's bounds. Derivation:
  - civil years are -9999..=9999 and offsets are within 25:59:59 of
    UTC (93599 seconds), so the range is the civil range pulled in
    by one maximal offset at each end; then every timestamp has a
    civil reading in every offset.
  - -9999-01-01 is epoch day -4371587: 0001-01-01 is day -719162,
    and the 10000 years -9999..=0 are 25 Gregorian cycles of 146097
    days (3652425 days) before it. In seconds, -377705116800; plus
    93599 is -377705023201; in nanoseconds
    -377705023201000000000.
  - 9999-12-31 is epoch day 2932896, so 9999-12-31T23:59:59 is
    253402300799 seconds; less 93599 is 253402207200
    (9999-12-30T22:00:00); the last nanosecond of that second is
    253402207200999999999.
Both bounds are past `I64` nanoseconds (about +-9.22e18), which is
why the representation is wide and why `timestamp-from-unix-nanos`
on an `I64` is total.

Design law shape. The nanosecond count is the value: equality and
`timestamp-cmp` are the integer order, which is the order of the
instants. The Unix conversions floor: `to-unix-seconds` is the
greatest whole second not after the instant and `subsec-nanos` is
the rest, always `0..=999999999`, so 1 ns before the epoch is second
-1 with 999999999 ns, and `from-unix-seconds-and-nanos` inverts
`to-unix-seconds-and-nanos` exactly. `timestamp-since a b` is
`a - b` and `timestamp-until a b` is `b - a`, so each is the other's
negation; `checked-add t (since u t)` is `u`; `checked-add` and
`checked-sub` of the same duration undo each other whenever both
exist. A `checked-` result is `Some` exactly when the true result is
in the range; the `saturating-` twin clamps to the bounds. The
checks are seed/tests/lib_time_a.rs.

NAMED REFUSALS (boundaries this module deliberately does not
cross):
  - instants outside the range above: construction and arithmetic
    answer `None` (or clamp, in the `saturating-` spellings).
  - leap seconds: not modelled (Unix time).
  - calendar fields, formatting and parsing: `Data.Time.Offset`,
    `Data.Time.Zone` and `Text.Time.Iso` own those.
  - reading the clock: `Effect.Time.now`.
  - operator instances for arithmetic (T2); only `Eq` and `Ord`.
  - `Int`/`Nat` (bignums): neither appears.
  - an allocation-free wrapper: as `Data.Time.Duration`.
  - a refined component in the pair `to-unix-seconds-and-nanos`
    returns: a tuple whose component type is refined accepts only a
    literal there ("type mismatch: expected I64, got InRange 0
    999999999 I64" for any computed value), so the pair is
    `(I64, I64)` and the bound is carried by `timestamp-subsec-nanos`.

Naming: every export is prefixed `timestamp-` (the bounds are
`min-timestamp`/`max-timestamp`); see `Data.Time.Duration`'s header.

</details>

<details class="doc-synopsis"><summary>Synopsis (24 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Timestamp">Timestamp</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Timestamp</strong></code></li><li><a class="syn-name" href="#v-checked-add">checked-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">checked-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-checked-sub">checked-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">checked-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-cmp">cmp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code></li><li><a class="syn-name" href="#v-epoch">epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-from-unix-micros">from-unix-micros</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-unix-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-from-unix-millis">from-unix-millis</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-unix-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-from-unix-nanos">from-unix-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-unix-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-from-unix-nanos-i128">from-unix-nanos-i128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-unix-nanos-i128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-from-unix-seconds">from-unix-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-from-unix-seconds-and-nanos">from-unix-seconds-and-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-unix-seconds-and-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-max">max</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-min">min</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">min</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-saturating-add">saturating-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-saturating-sub">saturating-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-since">since</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">since</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-subsec-nanos">subsec-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">subsec-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 999999999) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-unix-micros">to-unix-micros</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-unix-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-unix-millis">to-unix-millis</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-unix-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-unix-nanos">to-unix-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-unix-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a></code></li><li><a class="syn-name" href="#v-to-unix-nanos-i64">to-unix-nanos-i64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-unix-nanos-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-unix-seconds">to-unix-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-unix-seconds-and-nanos">to-unix-seconds-and-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-unix-seconds-and-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code></li><li><a class="syn-name" href="#v-until">until</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">until</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Timestamp</strong></code><span class="doc-sig-links"><a href="#t-Timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Nanoseconds since the Unix epoch. Not exported (the range
invariant above); named apart from the type so that
`export Timestamp` does not export it.

<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/time/timestamp/#instances">data/time/timestamp</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/time/timestamp/#instances">data/time/timestamp</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-checked-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">checked-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-checked-add" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

The instant `d` after `t` (before it for a negative `d`).

</div>
</article>

<article class="doc-entry" id="v-checked-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">checked-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-checked-sub" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

The instant `d` before `t`.

</div>
</article>

<article class="doc-entry" id="v-cmp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code><span class="doc-sig-links"><a href="#v-cmp" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L272" title="View source at line 272">Source</a></span></div>
</article>

<article class="doc-entry" id="v-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-epoch" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

1970-01-01T00:00:00Z.

</div>
</article>

<article class="doc-entry" id="v-from-unix-micros">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-unix-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-from-unix-micros" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L172" title="View source at line 172">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-unix-millis">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-unix-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-from-unix-millis" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L169" title="View source at line 169">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-unix-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-unix-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-from-unix-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Total: every `I64` nanosecond count (1677-09-21 to 2262-04-11) is
inside the range, whose bounds are past `I64` on both sides.

</div>
</article>

<article class="doc-entry" id="v-from-unix-nanos-i128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-unix-nanos-i128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-from-unix-nanos-i128" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L180" title="View source at line 180">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-unix-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-from-unix-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

`None` outside -377705023201..=253402207200.

</div>
</article>

<article class="doc-entry" id="v-from-unix-seconds-and-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-unix-seconds-and-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-from-unix-seconds-and-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

`secs` whole seconds plus `nanos` nanoseconds. The two are added,
so any `I64` nanosecond part is accepted and normalised (the pair
`(-1, 999999999)` is 1 ns before the epoch, the pair
`to-unix-seconds-and-nanos` gives for it). The wrapping sum is
exact: the seconds term is below 2^93 and the other below 2^63.

</div>
</article>

<article class="doc-entry" id="v-max">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-max" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

9999-12-30T22:00:00.999999999Z.

</div>
</article>

<article class="doc-entry" id="v-min">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">min</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-min" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

-9999-01-02T01:59:59Z.

</div>
</article>

<article class="doc-entry" id="v-saturating-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-saturating-add" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

The same, clamped to `min-timestamp`/`max-timestamp`.

</div>
</article>

<article class="doc-entry" id="v-saturating-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-saturating-sub" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L254" title="View source at line 254">Source</a></span></div>
</article>

<article class="doc-entry" id="v-since">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">since</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-since" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

`timestamp-since a b` is `a - b`: the time from `b` to `a`,
positive when `a` is the later. Total: two counts in the range
differ by at most 631107230401999999999 (below 2^70), so the
wrapping subtraction is exact and far inside a duration's range.

</div>
</article>

<article class="doc-entry" id="v-subsec-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">subsec-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 999999999) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-subsec-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

The nanoseconds past the floored second: `0..=999999999`. The
value is `n - floor(n / 10^9) * 10^9`, which is in that interval,
so both wrapping steps are exact; the guard restates the bound for
the checker (a wide scalar has no solver sort) and its `else` arm
is unreachable.

</div>
</article>

<article class="doc-entry" id="v-to-unix-micros">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-unix-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-unix-micros" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L203" title="View source at line 203">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-unix-millis">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-unix-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-unix-millis" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L200" title="View source at line 200">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-unix-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-unix-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a></code><span class="doc-sig-links"><a href="#v-to-unix-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

The whole count, exactly.

</div>
</article>

<article class="doc-entry" id="v-to-unix-nanos-i64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-unix-nanos-i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-unix-nanos-i64" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L212" title="View source at line 212">Source</a></span></div>
<div class="doc-body">

`None` outside `I64` nanoseconds (before 1677-09-21T00:12:43.145224192Z
or after 2262-04-11T23:47:16.854775807Z).

</div>
</article>

<article class="doc-entry" id="v-to-unix-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-unix-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L197" title="View source at line 197">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-unix-seconds-and-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-unix-seconds-and-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>)</code><span class="doc-sig-links"><a href="#v-to-unix-seconds-and-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L231" title="View source at line 231">Source</a></span></div>
<div class="doc-body">

The floored second and the nanoseconds past it (`0..=999999999`),
together: what the zone layer splits an instant into. The second
component is a plain `I64` here (named refusal in the header);
`timestamp-subsec-nanos` is the same number with its bound in the
type.

</div>
</article>

<article class="doc-entry" id="v-until">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">until</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-until" title="Permalink">#</a><a href="/packages/stdlib/data/time/timestamp/source/#L265" title="View source at line 265">Source</a></span></div>
<div class="doc-body">

`timestamp-until a b` is `b - a`: the time from `a` to `b`.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Timestamp"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code> <span class="doc-inst-meta">Implicit · <code>data/time/timestamp.Eq_Timestamp</code></span></li>
<li id="i-Ord_Timestamp"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code> <span class="doc-inst-meta">Implicit · <code>data/time/timestamp.Ord_Timestamp</code></span></li>
</ul>
