# data/time/duration

Exact signed elapsed-time durations with nanosecond precision and checked arithmetic.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/time/duration</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/time/duration/source/">View source</a><a href="/packages/search/?q=%2Bdata/time/duration">Search module</a><a href="/reference-sources/data/time/duration.cinch" download="duration.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/machine](../machine.md), [data/option](../option.md), [data/ordering](../ordering.md), [data/wide](../wide.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Time.Duration: an exact signed length of elapsed time
(design/datetime.md, layer L0 "machine time", lane A).

A `Duration` is a signed count of nanoseconds. It knows nothing of
calendars, zones or clocks: it is what `Monotonic - Monotonic` and
`Timestamp - Timestamp` are, and what a `Timestamp` moves by. The
representation constructor is not exported; the functions below are
the only way in, so the range invariant cannot be broken.

REPRESENTATION. One `I128` nanosecond count (`Data.Wide`) behind the
private constructor `MkDuration`. The scalar itself is unboxed (an
LLVM `i128` in locals, parameters and the constructor's payload),
so every operation is `i128` arithmetic and a compare is one `i128`
compare. The WRAPPER is not free today: a single-constructor `data`
is a 16-byte heap object (`cinch_alloc_ctor(16, 0)` in the emitted
IR), so each operation that returns a `Duration` allocates once.
See the named refusals.

RANGE. `-(2^127 - 1) ..= 2^127 - 1` nanoseconds (`min-duration`,
`max-duration`): the whole `I128` except its minimum. Dropping that
one value makes the range symmetric, which is what makes
`duration-neg`, `duration-abs` and both divisions total (the only
`I128` negation or division that overflows is the minimum's), at the
price of one refusal in `duration-from-i128-nanos`. About 5.39e21
years either way, so every unit constructor from an `I64` is total:
`|n| <= 2^63` and the largest unit is 3.6e12 < 2^42 nanoseconds, so
the product is below 2^105.

Design law shape. The nanosecond count is the value: two durations
are equal exactly when their counts are, and `duration-cmp` is the
integer order. `duration-zero` is the identity of `checked-add`;
`duration-neg` is an involution and `checked-add d (neg d)` is zero;
`checked-sub a b` is `checked-add a (neg b)`; `duration-abs` is
never negative. A `checked-` operation is `Some` of the exact
integer result when that lies in the range and `None` otherwise; the
`saturating-` twin is the exact result clamped to `min-duration` or
`max-duration`. Conversions to a coarser unit truncate toward zero
(`-1500 ms` is `-1 s`, as in Rust and Jiff), and
`whole-seconds * 10^9 + subsec-nanos` is the count again, so the
subsecond part carries the duration's sign. `duration-div` truncates
toward zero and `duration-div-floor` rounds toward negative
infinity. The checks are seed/tests/lib_time_a.rs.

NAMED REFUSALS (boundaries this module deliberately does not
cross):
  - operator instances for arithmetic (`+`, `-`, `*`): the name of
    each operation states its overflow policy (T2), as for the
    machine scalars; only `Eq` and `Ord` are instances.
  - an allocation-free wrapper: `#[repr(transparent)]` over an
    `I128` field is refused by code generation ("holds an `I128` or
    `U128` value in a boundary-layout (`repr(C)`) field, which code
    generation does not lower yet"), a transparent record is still a
    heap object in native code, and a `record` exported by type name
    can be built and projected by an importer, so it is not
    abstract. The private `data` constructor is the nearest design:
    abstract, one unboxed `i128` payload, one allocation per result.
  - `I128`'s minimum: not a duration (see RANGE).
  - calendar units (days and larger): a day is not a fixed number of
    nanoseconds once a zone is involved; that is `Data.Time.Span`.
  - floating-point seconds: no `F64` constructor or observer, since
    neither is exact.
  - `Int`/`Nat` (bignums): neither appears, in the representation or
    the API.
  - the millisecond `Effect.Clock.Duration`: the bridge lives in
    `Effect.Time` (`to-clock-duration`, `from-clock-duration`) so
    this module imports no effect vocabulary.

Naming. Every export is prefixed `duration-` (the bounds are
`min-duration`/`max-duration`, after `min-bound-i64`), because an
import clash is an error in Cinch and this module is imported beside
`Data.Time.Timestamp` and `Data.Time.Monotonic` unqualified.

Home (design/base-library.md): `Data.*` holds the concrete types, so
the `Eq`/`Ord` instances live with `Duration` here.

</details>

<details class="doc-synopsis"><summary>Synopsis (43 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Duration">Duration</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Duration</strong></code></li><li><a class="syn-name" href="#v-abs">abs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-checked-add">checked-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">checked-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-checked-mul">checked-mul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">checked-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-checked-sub">checked-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">checked-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-cmp">cmp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cmp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code></li><li><a class="syn-name" href="#v-div">div</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">div</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-div-floor">div-floor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">div-floor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-hours">from-hours</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-hours</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-i128-nanos">from-i128-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-i128-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-micros">from-micros</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-millis">from-millis</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-minutes">from-minutes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-minutes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-nanos">from-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-seconds">from-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-from-seconds-and-nanos">from-seconds-and-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-seconds-and-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-is-negative">is-negative</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-negative</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-positive">is-positive</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-positive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-zero">is-zero</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-max">max</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-max-of">max-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-min">min</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">min</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-min-of">min-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">min-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-neg">neg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">neg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-saturating-add">saturating-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-saturating-from-i128-nanos">saturating-from-i128-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-from-i128-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-saturating-mul">saturating-mul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-saturating-sub">saturating-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li><li><a class="syn-name" href="#v-saturating-to-hours">saturating-to-hours</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-to-hours</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-saturating-to-micros">saturating-to-micros</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-to-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-saturating-to-millis">saturating-to-millis</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-to-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-saturating-to-minutes">saturating-to-minutes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-to-minutes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-saturating-to-nanos">saturating-to-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-to-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-saturating-to-seconds">saturating-to-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">saturating-to-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-subsec-nanos">subsec-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">subsec-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> -999999999) 999999999) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-hours">to-hours</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-hours</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-micros">to-micros</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-millis">to-millis</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-minutes">to-minutes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-minutes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-nanos">to-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-seconds">to-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-total-nanos">total-nanos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">total-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a></code></li><li><a class="syn-name" href="#v-zero">zero</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Duration">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Duration</strong></code><span class="doc-sig-links"><a href="#t-Duration" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

The nanosecond count. Not exported (the range invariant above).
The constructor's name differs from the type's on purpose:
`export Duration` exports the type AND a constructor of the same
name, so a constructor called `Duration` would be public.

<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/time/duration/#instances">data/time/duration</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/time/duration/#instances">data/time/duration</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-abs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-abs" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L295" title="View source at line 295">Source</a></span></div>
<div class="doc-body">

Total, by the same argument.

</div>
</article>

<article class="doc-entry" id="v-checked-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">checked-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-checked-add" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L298" title="View source at line 298">Source</a></span></div>
</article>

<article class="doc-entry" id="v-checked-mul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">checked-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-checked-mul" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

The duration `k` times over.

</div>
</article>

<article class="doc-entry" id="v-checked-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">checked-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-checked-sub" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L303" title="View source at line 303">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cmp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cmp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code><span class="doc-sig-links"><a href="#v-cmp" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L347" title="View source at line 347">Source</a></span></div>
</article>

<article class="doc-entry" id="v-div">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">div</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-div" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L326" title="View source at line 326">Source</a></span></div>
<div class="doc-body">

One `k`th of the duration, truncated toward zero. Total: the
divisor is not zero by its type and the quotient's magnitude never
exceeds the dividend's.

</div>
</article>

<article class="doc-entry" id="v-div-floor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">div-floor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-NonZero" title="algebra/arithmetic.NonZero">NonZero</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-div-floor" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L334" title="View source at line 334">Source</a></span></div>
<div class="doc-body">

One `k`th of the duration, rounded toward negative infinity: the
truncated quotient, less one when the division is inexact and the
exact quotient is negative (remainder and divisor of opposite
signs). The decrement cannot leave the range: an inexact division
has `|k| >= 2`, so the quotient's magnitude is at most 2^126.

</div>
</article>

<article class="doc-entry" id="v-from-hours">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-hours</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-hours" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L190" title="View source at line 190">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-i128-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-i128-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-i128-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L202" title="View source at line 202">Source</a></span></div>
<div class="doc-body">

A raw nanosecond count: `None` for `I128`'s minimum only.

</div>
</article>

<article class="doc-entry" id="v-from-micros">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-micros" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L178" title="View source at line 178">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-millis">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-millis" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L181" title="View source at line 181">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-minutes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-minutes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-minutes" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L187" title="View source at line 187">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L175" title="View source at line 175">Source</a></span></div>
<div class="doc-body">

The unit constructors are total: every `I64` count of every unit
is in the range (the header's RANGE argument).

</div>
</article>

<article class="doc-entry" id="v-from-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L184" title="View source at line 184">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-seconds-and-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-seconds-and-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-from-seconds-and-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

`secs` seconds plus `nanos` nanoseconds, any signs (the two parts
are added, so `(-1, 999999999)` is -1 ns). Total: the seconds term
is below 2^93 and the nanosecond term below 2^63, so the wrapping
sum is exact.

</div>
</article>

<article class="doc-entry" id="v-is-negative">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-negative</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-negative" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L279" title="View source at line 279">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-positive">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-positive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-positive" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L282" title="View source at line 282">Source</a></span></div>
</article>

<article class="doc-entry" id="v-is-zero">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-zero" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L276" title="View source at line 276">Source</a></span></div>
</article>

<article class="doc-entry" id="v-max">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-max" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

2^127 - 1 nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-max-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-max-of" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

The longer (more positive) of two durations.

</div>
</article>

<article class="doc-entry" id="v-min">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">min</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-min" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

-(2^127 - 1) nanoseconds.

</div>
</article>

<article class="doc-entry" id="v-min-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">min-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-min-of" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L354" title="View source at line 354">Source</a></span></div>
<div class="doc-body">

The shorter (more negative) of two durations.

</div>
</article>

<article class="doc-entry" id="v-neg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">neg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-neg" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L291" title="View source at line 291">Source</a></span></div>
<div class="doc-body">

Total: the range is symmetric, so the wrapping negation is exact
and stays in the range.

</div>
</article>

<article class="doc-entry" id="v-saturating-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-saturating-add" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L308" title="View source at line 308">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-from-i128-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-from-i128-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-saturating-from-i128-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

The same, with the minimum clamped to `min-duration`.

</div>
</article>

<article class="doc-entry" id="v-saturating-mul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-saturating-mul" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L320" title="View source at line 320">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-saturating-sub" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L311" title="View source at line 311">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-to-hours">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-to-hours</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-saturating-to-hours" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L273" title="View source at line 273">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-to-micros">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-to-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-saturating-to-micros" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L261" title="View source at line 261">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-to-millis">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-to-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-saturating-to-millis" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L264" title="View source at line 264">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-to-minutes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-to-minutes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-saturating-to-minutes" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L270" title="View source at line 270">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-to-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-to-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-saturating-to-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L258" title="View source at line 258">Source</a></span></div>
</article>

<article class="doc-entry" id="v-saturating-to-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">saturating-to-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-saturating-to-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L267" title="View source at line 267">Source</a></span></div>
</article>

<article class="doc-entry" id="v-subsec-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">subsec-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> -999999999) 999999999) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-subsec-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L223" title="View source at line 223">Source</a></span></div>
<div class="doc-body">

The part below one second, with the duration's sign:
`-999999999..=999999999`, and zero or the sign of the duration.
The remainder of an `I128` by 10^9 is in that interval, so the
wrapping narrowing is exact; the guard restates the bound for the
checker (a wide scalar has no solver sort) and its `else` arm is
unreachable.

</div>
</article>

<article class="doc-entry" id="v-to-hours">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-hours</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-hours" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L255" title="View source at line 255">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-micros">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-micros</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-micros" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L241" title="View source at line 241">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-millis">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-millis</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-millis" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L244" title="View source at line 244">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-minutes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-minutes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-minutes" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L252" title="View source at line 252">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

`None` outside `I64` (about 292 years of nanoseconds).

</div>
</article>

<article class="doc-entry" id="v-to-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-to-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

The whole seconds (truncated toward zero; pair with
`duration-subsec-nanos`).

</div>
</article>

<article class="doc-entry" id="v-total-nanos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">total-nanos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="I128">I128</a></code><span class="doc-sig-links"><a href="#v-total-nanos" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

The whole count, exactly.

</div>
</article>

<article class="doc-entry" id="v-zero">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code><span class="doc-sig-links"><a href="#v-zero" title="Permalink">#</a><a href="/packages/stdlib/data/time/duration/source/#L162" title="View source at line 162">Source</a></span></div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Duration"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code> <span class="doc-inst-meta">Implicit · <code>data/time/duration.Eq_Duration</code></span><div class="doc-child-prose">Instances (the class spellings of the integer order; instances live with their type per design/base-library.md).</div></li>
<li id="i-Ord_Duration"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/duration/#t-Duration" title="data/time/duration.Duration">Duration</a></code> <span class="doc-inst-meta">Implicit · <code>data/time/duration.Ord_Duration</code></span></li>
</ul>
