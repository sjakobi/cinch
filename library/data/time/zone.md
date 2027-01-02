# data/time/zone

Time zones: offsets for instants, resolution of civil times, and fixed or rule-based zones.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/time/zone</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/time/zone/source/">View source</a><a href="/packages/search/?q=%2Bdata/time/zone">Search module</a><a href="/reference-sources/data/time/zone.cinch" download="zone.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/bool](../bool.md), [data/bytes](../bytes.md), [data/list](../list.md), [data/machine](../machine.md), [data/nat](../nat.md), [data/option](../option.md), [data/result](../result.md), [data/string](../string.md), [data/time/date-time](date-time.md), [data/time/offset](offset.md), [data/time/timestamp](timestamp.md), [data/time/zone/posix](zone/posix.md), [data/time/zone/types](zone/types.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Time.Zone: time zones
(design/datetime.md, layer L2, lane C).

A `TimeZone` is the pair of mappings between instants and civil
readings in one place: every instant has exactly one offset
(`zone-offset-at`), and a civil reading has zero, one or two
(`zone-to-ambiguous`, T4). A zone is one of
  - a fixed offset (`zone-fixed`, `zone-utc`),
  - a table of transitions read from a TZif file
    (`Data.Time.Zone.Tzif`), with an optional POSIX rule for the
    instants after the table's last transition, or
  - a POSIX rule alone (`zone-posix`).
Getting a zone by name is an effect and lives in `Effect.Time.Zone`
(T5); everything here is pure. This module re-exports
`Data.Time.Zone.Types` (`Ambiguous`, `Disambiguation`, `OffsetInfo`
and their eliminators).

REPRESENTATION of a table zone. The transition instants are Unix
seconds in one packed `Array I64` (`Data.Array.Packed`'s
`array-from-i64s`: eight bytes an element, no per-element object),
each transition's local time type index is a byte in a packed
`Array U8`, and the local time types are a small boxed
`Array OffsetInfo` (at most 256 entries) so a lookup returns the
table's own `OffsetInfo` without building one. A lookup is a binary
search over the instants. `array-get` is the only reader the
compiler offers for an `Array` and it answers `Option`, so each
probe passes through an `Option I64`; nothing else is built.
`Data.Array` and `Data.Array.Packed` are "ship source" modules (not
in the embedded base package), so importing them would oblige every
user of the datetime family to copy them beside their entry file;
this module instead binds the four runtime entry points it needs
privately, under the names and types those modules give them.

Design law shape. For a table of transitions `t_0 < t_1 < ...`
with types `k_i` (RFC 9636): an instant before `t_0` has local time
type 0; an instant in `[t_i, t_i+1)` has type `k_i`; an instant at
or after the last transition follows the POSIX rule when there is
one, and type `k_last` otherwise. `zone-to-datetime z t` is the
civil reading of `t` at `zone-offset-at z t`. `zone-to-ambiguous`
is derived from the same instant-side lookups
(`ambiguous-from-lookups`), so: a reading is `Unambiguous o`
exactly when one instant has it as its civil reading (and that
instant's offset is `o`), a `Fold` when two do, and a `Gap` when
none does; and for every instant `t`, resolving
`zone-to-datetime z t` with any strategy but `Reject` gives an
instant with the same civil reading. `zone-next-transition` and
`zone-previous-transition` are strict on both sides.

NAMED REFUSALS:
  - a default disambiguation (T4): `zone-to-timestamp` takes the
    strategy and the four named forms carry it in their names.
  - lookup by name (T5): `Effect.Time.Zone`.
  - leap seconds: a table zone is on the Unix time scale.
  - a "transition" is whatever the table or rule lists, including
    one that changes only the abbreviation or the daylight flag;
    they are not filtered.
  - an unboxed probe: see REPRESENTATION.
  - `Eq` on `TimeZone`: two zones with the same rules under
    different names are neither clearly equal nor clearly distinct;
    `Data.Time.Zoned` compares names and says so.

</details>

<details class="doc-synopsis"><summary>Synopsis (43 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AmbiguityError">AmbiguityError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AmbiguityError</strong></code></li><li><a class="syn-name" href="#t-Ambiguous">Ambiguous</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ambiguous</strong></code></li><li><a class="syn-name" href="#t-Disambiguation">Disambiguation</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Disambiguation</strong></code></li><li><a class="syn-name" href="#t-OffsetInfo">OffsetInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OffsetInfo</strong></code></li><li><a class="syn-name" href="#t-TableError">TableError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TableError</strong></code></li><li><a class="syn-name" href="#t-Zone">Zone</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Zone</strong></code></li><li><a class="syn-name" href="#v-ambiguous-compatible">ambiguous-compatible</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-compatible</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-earlier">ambiguous-earlier</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-earlier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-from-lookups">ambiguous-from-lookups</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-from-lookups</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code></li><li><a class="syn-name" href="#v-ambiguous-is-ambiguous">ambiguous-is-ambiguous</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-ambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ambiguous-is-fold">ambiguous-is-fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ambiguous-is-gap">ambiguous-is-gap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-gap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ambiguous-later">ambiguous-later</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-later</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-offset">ambiguous-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li><li><a class="syn-name" href="#v-ambiguous-reject">ambiguous-reject</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-resolve">ambiguous-resolve</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-resolve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-unambiguous">ambiguous-unambiguous</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-unambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li><li><a class="syn-name" href="#v-fixed">fixed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fixed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-fixed-named">fixed-named</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fixed-named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-fixed-offset">fixed-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fixed-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li><li><a class="syn-name" href="#v-from-table">from-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/posix/#t-PosixRule" title="data/time/zone/posix.PosixRule">PosixRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-TableError" title="data/time/zone.TableError">TableError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-info-at">info-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">info-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a></code></li><li><a class="syn-name" href="#v-info-at-unix-seconds">info-at-unix-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">info-at-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a></code></li><li><a class="syn-name" href="#v-name">name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-next-transition">next-transition</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next-transition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-next-transition-unix-seconds">next-transition-unix-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next-transition-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-offset-at">offset-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li><li><a class="syn-name" href="#v-offset-info">offset-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a></code></li><li><a class="syn-name" href="#v-offset-info-abbreviation">offset-info-abbreviation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info-abbreviation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-offset-info-is-dst">offset-info-is-dst</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info-is-dst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-offset-info-offset">offset-info-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li><li><a class="syn-name" href="#v-posix">posix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">posix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/posix/#t-PosixRule" title="data/time/zone/posix.PosixRule">PosixRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-previous-transition">previous-transition</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">previous-transition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-previous-transition-unix-seconds">previous-transition-unix-seconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">previous-transition-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-to-ambiguous">to-ambiguous</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-ambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code></li><li><a class="syn-name" href="#v-to-datetime">to-datetime</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-datetime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a></code></li><li><a class="syn-name" href="#v-to-timestamp">to-timestamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-to-timestamp-compatible">to-timestamp-compatible</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-timestamp-compatible</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-to-timestamp-earlier">to-timestamp-earlier</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-timestamp-earlier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-to-timestamp-later">to-timestamp-later</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-timestamp-later</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-to-timestamp-reject">to-timestamp-reject</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-timestamp-reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-transition-count">transition-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transition-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-utc">utc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">utc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AmbiguityError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AmbiguityError</strong></code><span class="doc-sig-links"><a href="#t-AmbiguityError" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

Why a civil reading was not turned into an instant: `Reject` met a
gap or a fold (the two offsets are the `Ambiguous` value's), or
the instant is outside the timestamp range.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RejectedGap"><code><strong class="tok-constructor">RejectedGap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a></code></li><li id="k-RejectedFold"><code><strong class="tok-constructor">RejectedFold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a></code></li><li id="k-OutOfRange"><code><strong class="tok-constructor">OutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Ambiguous">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ambiguous</strong></code><span class="doc-sig-links"><a href="#t-Ambiguous" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

The offsets a civil reading can have (T4). `Gap before after` and
`Fold before after` name the offset in force before the
transition and the one after it.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Unambiguous"><code><strong class="tok-constructor">Unambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code></li><li id="k-Gap"><code><strong class="tok-constructor">Gap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code></li><li id="k-Fold"><code><strong class="tok-constructor">Fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Disambiguation">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Disambiguation</strong></code><span class="doc-sig-links"><a href="#t-Disambiguation" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

How to choose (the header's table).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Compatible"><code><strong class="tok-constructor">Compatible</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a></code></li><li id="k-Earlier"><code><strong class="tok-constructor">Earlier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a></code></li><li id="k-Later"><code><strong class="tok-constructor">Later</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a></code></li><li id="k-Reject"><code><strong class="tok-constructor">Reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OffsetInfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OffsetInfo</strong></code><span class="doc-sig-links"><a href="#t-OffsetInfo" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

What a zone says about one instant: the offset in force, whether
it is daylight saving time, and the abbreviation ("EST", "+0330").
Abstract; `offset-info` builds one (any three values are valid).

</div>
</article>

<article class="doc-entry" id="t-TableError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TableError</strong></code><span class="doc-sig-links"><a href="#t-TableError" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Why `zone-from-table` refused a table.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NoTypes"><code><strong class="tok-constructor">NoTypes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-TableError" title="data/time/zone.TableError">TableError</a></code><div class="doc-child-prose">There is no local time type.</div></li><li id="k-LengthMismatch"><code><strong class="tok-constructor">LengthMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-TableError" title="data/time/zone.TableError">TableError</a></code><div class="doc-child-prose">The instants and the type indices differ in number.</div></li><li id="k-UnsortedTransitions"><code><strong class="tok-constructor">UnsortedTransitions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-TableError" title="data/time/zone.TableError">TableError</a></code><div class="doc-child-prose">The instants are not strictly ascending.</div></li><li id="k-TypeIndexOutOfRange"><code><strong class="tok-constructor">TypeIndexOutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-TableError" title="data/time/zone.TableError">TableError</a></code><div class="doc-child-prose">A type index is not below the number of types (or above 255).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Zone">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Zone</strong></code><span class="doc-sig-links"><a href="#t-Zone" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

A zone (header). The constructors are not exported: a table zone
is only made by `zone-from-table`, which checks it.

</div>
</article>

# Values

<article class="doc-entry" id="v-ambiguous-compatible">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-compatible</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-ambiguous-compatible" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

The four strategies by name.

</div>
</article>

<article class="doc-entry" id="v-ambiguous-earlier">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-earlier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-ambiguous-earlier" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L183" title="View source at line 183">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ambiguous-from-lookups">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-from-lookups</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code><span class="doc-sig-links"><a href="#v-ambiguous-from-lookups" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">

`ambiguous-from-lookups offset-at next x`: for a zone given by
`offset-at` (the offset in force at a Unix second) and `next` (the
first transition instant strictly after a Unix second, if any).

With `l` the reading's position on the civil line in seconds, a
period of constant offset `o` running over the instants `[s, e)`
contains the reading exactly when `s <= l - o < e`. Offsets are
within 93599 seconds of UTC, so the walk starts at the period
holding the instant `l - 93599`, which the reading cannot precede,
and steps forward while the reading is past the period's end. At
the first period it is not past: if it is at or after the
period's start it occurs there (and occurs again, a fold, when it
is also at or after the start of the next period read with that
period's offset); if it is before the start it fell between two
periods, a gap. A transition that does not change the offset can
produce neither. Each step moves to a strictly later transition
and stops at the latest once the period's end passes `l + 93599`,
so the walk ends. All sums are of Unix seconds within +-3.8e11
and offsets, so none wraps.

</div>
</article>

<article class="doc-entry" id="v-ambiguous-is-ambiguous">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-ambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ambiguous-is-ambiguous" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

A gap or a fold.

</div>
</article>

<article class="doc-entry" id="v-ambiguous-is-fold">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ambiguous-is-fold" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L131" title="View source at line 131">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ambiguous-is-gap">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-gap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ambiguous-is-gap" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L125" title="View source at line 125">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ambiguous-later">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-later</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-ambiguous-later" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L186" title="View source at line 186">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ambiguous-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code><span class="doc-sig-links"><a href="#v-ambiguous-offset" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

The offset the strategy reads the civil value with (the header's
table), or `None` when `Reject` meets a gap or a fold. Note that
for a gap this is the offset the reading is INTERPRETED with; the
resulting instant then displays with the other one.

</div>
</article>

<article class="doc-entry" id="v-ambiguous-reject">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-ambiguous-reject" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L189" title="View source at line 189">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ambiguous-resolve">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-resolve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-ambiguous-resolve" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L171" title="View source at line 171">Source</a></span></div>
</article>

<article class="doc-entry" id="v-ambiguous-unambiguous">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ambiguous-unambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code><span class="doc-sig-links"><a href="#v-ambiguous-unambiguous" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

The one offset, when there is exactly one.

</div>
</article>

<article class="doc-entry" id="v-fixed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fixed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-fixed" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

A fixed offset. Its name and abbreviation are the offset as
`+hh:mm` (`+hh:mm:ss` when the seconds are not zero); offset zero
is `zone-utc`.

</div>
</article>

<article class="doc-entry" id="v-fixed-named">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fixed-named</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-fixed-named" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

A fixed offset under a name of the caller's choosing (also its
abbreviation).

</div>
</article>

<article class="doc-entry" id="v-fixed-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fixed-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code><span class="doc-sig-links"><a href="#v-fixed-offset" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

The offset of a fixed-offset zone.

</div>
</article>

<article class="doc-entry" id="v-from-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/posix/#t-PosixRule" title="data/time/zone/posix.PosixRule">PosixRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-TableError" title="data/time/zone.TableError">TableError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-from-table" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

A table zone (the header's law). `instants` are Unix seconds and
must be strictly ascending; `indices` gives each transition's
local time type as an index into `types`, which must not be
empty and whose first element is the type before the first
transition; `tail` is the rule after the last transition.

</div>
</article>

<article class="doc-entry" id="v-info-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">info-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a></code><span class="doc-sig-links"><a href="#v-info-at" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L330" title="View source at line 330">Source</a></span></div>
<div class="doc-body">

Offset, daylight flag and abbreviation in force at an instant.

</div>
</article>

<article class="doc-entry" id="v-info-at-unix-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">info-at-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a></code><span class="doc-sig-links"><a href="#v-info-at-unix-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L276" title="View source at line 276">Source</a></span></div>
<div class="doc-body">

What the zone says at Unix second `t` (the header's law).

</div>
</article>

<article class="doc-entry" id="v-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

The zone's name: the IANA name it was looked up under, "UTC", a
fixed offset's label, or whatever its maker called it.

</div>
</article>

<article class="doc-entry" id="v-next-transition">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next-transition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-next-transition" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L382" title="View source at line 382">Source</a></span></div>
<div class="doc-body">

The first transition strictly after `t`; `None` when there is
none (a fixed zone, a table without a rule past its end) or it is
outside the timestamp range.

</div>
</article>

<article class="doc-entry" id="v-next-transition-unix-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next-transition-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-next-transition-unix-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

The first transition strictly after Unix second `t`.

</div>
</article>

<article class="doc-entry" id="v-offset-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offset-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code><span class="doc-sig-links"><a href="#v-offset-at" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L333" title="View source at line 333">Source</a></span></div>
</article>

<article class="doc-entry" id="v-offset-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offset-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a></code><span class="doc-sig-links"><a href="#v-offset-info" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L76" title="View source at line 76">Source</a></span></div>
</article>

<article class="doc-entry" id="v-offset-info-abbreviation">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offset-info-abbreviation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-offset-info-abbreviation" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L87" title="View source at line 87">Source</a></span></div>
</article>

<article class="doc-entry" id="v-offset-info-is-dst">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offset-info-is-dst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-offset-info-is-dst" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L83" title="View source at line 83">Source</a></span></div>
</article>

<article class="doc-entry" id="v-offset-info-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">offset-info-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code><span class="doc-sig-links"><a href="#v-offset-info-offset" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/types/source/#L79" title="View source at line 79">Source</a></span></div>
</article>

<article class="doc-entry" id="v-posix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">posix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/posix/#t-PosixRule" title="data/time/zone/posix.PosixRule">PosixRule</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-posix" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

A zone that follows a POSIX rule for every instant.

</div>
</article>

<article class="doc-entry" id="v-previous-transition">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">previous-transition</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-previous-transition" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L391" title="View source at line 391">Source</a></span></div>
<div class="doc-body">

The last transition strictly before `t`. A transition at `t`'s
own whole second is before `t` exactly when `t` has a fractional
part. The seconds are within +-3.8e11, so the increment cannot
wrap.

</div>
</article>

<article class="doc-entry" id="v-previous-transition-unix-seconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">previous-transition-unix-seconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-previous-transition-unix-seconds" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L303" title="View source at line 303">Source</a></span></div>
<div class="doc-body">

The last transition strictly before Unix second `t`. Past the
table's end it is the rule's, unless the table's last transition
is later than that.

</div>
</article>

<article class="doc-entry" id="v-to-ambiguous">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-ambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code><span class="doc-sig-links"><a href="#v-to-ambiguous" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L348" title="View source at line 348">Source</a></span></div>
<div class="doc-body">

The offsets a civil reading can have in the zone (T4).

</div>
</article>

<article class="doc-entry" id="v-to-datetime">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-datetime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a></code><span class="doc-sig-links"><a href="#v-to-datetime" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L337" title="View source at line 337">Source</a></span></div>
<div class="doc-body">

The civil reading of an instant in the zone.

</div>
</article>

<article class="doc-entry" id="v-to-timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-to-timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L356" title="View source at line 356">Source</a></span></div>
<div class="doc-body">

The instant of a civil reading, by the given strategy
(`Data.Time.Zone.Types`' table).

</div>
</article>

<article class="doc-entry" id="v-to-timestamp-compatible">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-timestamp-compatible</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-to-timestamp-compatible" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L360" title="View source at line 360">Source</a></span></div>
<div class="doc-body">

In a gap the later instant, in a fold the earlier one.

</div>
</article>

<article class="doc-entry" id="v-to-timestamp-earlier">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-timestamp-earlier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-to-timestamp-earlier" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L364" title="View source at line 364">Source</a></span></div>
<div class="doc-body">

The earlier instant in a gap and in a fold.

</div>
</article>

<article class="doc-entry" id="v-to-timestamp-later">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-timestamp-later</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-to-timestamp-later" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L368" title="View source at line 368">Source</a></span></div>
<div class="doc-body">

The later instant in a gap and in a fold.

</div>
</article>

<article class="doc-entry" id="v-to-timestamp-reject">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-timestamp-reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code><span class="doc-sig-links"><a href="#v-to-timestamp-reject" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Refuses a gap and a fold.

</div>
</article>

<article class="doc-entry" id="v-transition-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transition-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-transition-count" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

How many transitions a table zone lists (0 for the other kinds).

</div>
</article>

<article class="doc-entry" id="v-utc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">utc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-utc" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

UTC: offset zero, named and abbreviated "UTC".

</div>
</article>
