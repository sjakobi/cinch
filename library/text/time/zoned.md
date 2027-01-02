# text/time/zoned

Offset and zoned-value text functions.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/time/zoned</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/time/zoned/source/">View source</a><a href="/packages/search/?q=%2Btext/time/zoned">Search module</a><a href="/reference-sources/text/time/zoned.cinch" download="zoned.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/time/date-time](../../data/time/date-time.md), [data/time/offset](../../data/time/offset.md), [data/time/timestamp](../../data/time/timestamp.md), [data/time/zone](../../data/time/zone.md), [data/time/zoned](../../data/time/zoned.md), [effect/time/zone](../../effect/time/zone.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md), [text/time/iso](iso.md), [text/time/rfc9557](rfc9557.md), [text/time/scan](scan.md), [text/time/strtime](strtime.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Time.Zoned: the `Offset`- and `Zoned`-typed text functions
(design/datetime.md, layer L4; T5, T9, T10).

Text.Time.Iso and Text.Time.Strtime sit below the zone layer and take
an offset as plain `I64` seconds; Text.Time.Rfc9557 is pure and takes
an already looked-up `TimeZone`. This module is where those meet the
zone layer:
  - RFC 3339 for a `Timestamp` at an `Offset`
    (`timestamp-to-string-at`, `timestamp-and-offset-from-string`);
  - `strftime` for a `Zoned` and for a `Timestamp` at an `Offset`
    (`zoned-strftime`, `timestamp-strftime-at`), through
    `broken-down-from-zoned`, which fills the offset, the zone
    abbreviation and the zone name so `%z`, `%Z` and `%Q` work;
  - `strptime` results to a `Zoned` (`broken-down-to-zoned-in`,
    `broken-down-to-zoned-at-offset`, `broken-down-to-zoned`);
  - the one effectful step, looking a zone up by the name a text
    carries (`zoned-text-lookup`), and the parse, look up and resolve
    conveniences built on it (`zoned-from-string`, `zoned-strptime`).

Design law shape.
  - `timestamp-to-string-at o t` is TOTAL where Text.Time.Iso's
    `timestamp-to-string-with-offset` answers `Option`: that `None` is
    for an `I64` outside +-93599, and an `Offset` is inside it by
    construction; the civil reading is `offset-timestamp-to-datetime`,
    which is total (T3). It writes the numeric offset, never `Z`, and
    `timestamp-and-offset-from-string` reads back the same instant
    and offset.
  - `timestamp-and-offset-from-string` reads `Z` and `-00:00` as
    `offset-utc` (the spelling is Text.Time.Iso's
    `timestamp-from-string-with-offset` to ask for).
  - `broken-down-from-zoned x` has the civil fields of
    `zoned-datetime x`, the offset in force, the Unix second, the
    abbreviation in force and, when the zone's name is a zone name of
    RFC 9557's grammar (every IANA name; not `zone-fixed`'s `+05:30`
    label), that name; so `%Q` prints the name, or the offset for a
    fixed-offset zone.
  - `broken-down-to-zoned-in conflict strategy zone b` reads the
    fields in `zone` by Text.Time.Rfc9557's resolution rules: a Unix
    second (`%s`) is the instant; otherwise the civil reading, with
    the offset (`%z`) checked against the zone by the
    `OffsetConflict`, or with no offset resolved by the
    `Disambiguation`. `zone` is the zone the caller looked up for
    `broken-down-zone-name b` (or chose).
  - `broken-down-to-zoned-at-offset b` needs no zone: the instant is
    the civil reading at the offset and the zone is `zone-fixed` of
    it.
  - `broken-down-to-zoned zone b` is the two with the defaults
    (`OffsetReject`, `Compatible`): in `Some zone`; at the offset for
    `None`; and `ZonedTextMissingZone` when there is neither a zone
    nor an offset (a civil reading names no instant).
  - `zoned-from-string db s` is `parse-zoned-text`, a `tzdb-lookup` of
    the annotation's name (none for an offset annotation), and
    `zoned-text-resolve-default`. `zoned-strptime db format s` is
    `strptime`, a lookup of the `%Q` name when one was read, and
    `broken-down-to-zoned`.
  - No operation faults; `ZonedTextError` says which stage refused.

NAMED REFUSALS:
  - a zone abbreviation as input (`%Z`, `EST`): Text.Time.Strtime
    refuses to parse one, and so does this module.
  - a default zone for a text that names none: `zoned-strptime`
    answers `ZonedTextMissingZone`; a caller with a zone in hand uses
    `broken-down-to-zoned-in`.
  - whether the zone handed to the pure functions is the one the text
    names is not checked (as Text.Time.Rfc9557).
  - the unreachable `None` of `broken-down-from-timestamp-at-offset`
    (an offset outside +-93599) reads as the civil fields alone.

</details>

<details class="doc-synopsis" open><summary>Synopsis (18 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-TextError">TextError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TextError</strong></code></li><li><a class="syn-name" href="#v-broken-down-from-timestamp-at">broken-down-from-timestamp-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">broken-down-from-timestamp-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a></code></li><li><a class="syn-name" href="#v-broken-down-to-at-offset">broken-down-to-at-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">broken-down-to-at-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-broken-down-to-in">broken-down-to-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">broken-down-to-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc9557/#t-OffsetConflict" title="text/time/rfc9557.OffsetConflict">OffsetConflict</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-from-broken-down">from-broken-down</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-broken-down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-from-string">from-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-from-string-lenient">from-string-lenient</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-string-lenient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-from-string-with">from-string-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-string-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc9557/#t-OffsetConflict" title="text/time/rfc9557.OffsetConflict">OffsetConflict</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-strftime">strftime</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">strftime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Error" title="text/time/strtime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-strftime-format">strftime-format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">strftime-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Format" title="text/time/strtime.Format">Format</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Error" title="text/time/strtime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-strptime">strptime</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">strptime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-text-lookup">text-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">text-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc9557/#t-ZonedText" title="text/time/rfc9557.ZonedText">ZonedText</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-timestamp-and-offset-from-string">timestamp-and-offset-from-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timestamp-and-offset-from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/iso/#t-Error" title="text/time/iso.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code></li><li><a class="syn-name" href="#v-timestamp-and-offset-from-string-lenient">timestamp-and-offset-from-string-lenient</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timestamp-and-offset-from-string-lenient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/iso/#t-Error" title="text/time/iso.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code></li><li><a class="syn-name" href="#v-timestamp-strftime-at">timestamp-strftime-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timestamp-strftime-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Error" title="text/time/strtime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-timestamp-to-string-at">timestamp-to-string-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timestamp-to-string-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-timestamp-to-string-at-precision">timestamp-to-string-at-precision</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timestamp-to-string-at-precision</strong>: (<span class="tok-variable">digits</span>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 9) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-to-broken-down">to-broken-down</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-broken-down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-TextError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TextError</strong></code><span class="doc-sig-links"><a href="#t-TextError" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Which stage refused.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TextRfc9557"><code><strong class="tok-constructor">TextRfc9557</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc9557/#t-Error" title="text/time/rfc9557.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a></code><div class="doc-child-prose">The RFC 9557 text, or the resolution of a civil reading and an offset in the zone (Rfc9557OffsetMismatch, Rfc9557Ambiguous, Rfc9557OutOfRange).</div></li><li id="k-TextStrtime"><code><strong class="tok-constructor">TextStrtime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Error" title="text/time/strtime.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a></code><div class="doc-child-prose">The format, the input, or the fields (no date, a contradiction).</div></li><li id="k-TextLookup"><code><strong class="tok-constructor">TextLookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a></code><div class="doc-child-prose">The database has no usable zone of the name the text carries.</div></li><li id="k-TextMissingZone"><code><strong class="tok-constructor">TextMissingZone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a></code><div class="doc-child-prose">The fields carry neither a zone name nor an offset.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-broken-down-from-timestamp-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">broken-down-from-timestamp-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a></code><span class="doc-sig-links"><a href="#v-broken-down-from-timestamp-at" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L178" title="View source at line 178">Source</a></span></div>
<div class="doc-body">

The civil reading at `o`, that offset and the Unix second.

</div>
</article>

<article class="doc-entry" id="v-broken-down-to-at-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">broken-down-to-at-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-broken-down-to-at-offset" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L231" title="View source at line 231">Source</a></span></div>
<div class="doc-body">

The instant the fields name at their own offset, in the
fixed-offset zone of that offset. `StrtimeMissingOffset` when there
is none.

</div>
</article>

<article class="doc-entry" id="v-broken-down-to-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">broken-down-to-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc9557/#t-OffsetConflict" title="text/time/rfc9557.OffsetConflict">OffsetConflict</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-broken-down-to-in" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

The fields read in `z` (header).

</div>
</article>

<article class="doc-entry" id="v-from-broken-down">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-broken-down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-from-broken-down" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L241" title="View source at line 241">Source</a></span></div>
<div class="doc-body">

With the defaults: in `Some zone`; at the offset for `None`;
`ZonedTextMissingZone` when there is neither.

</div>
</article>

<article class="doc-entry" id="v-from-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-from-string" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Parse (strict), look the zone up, resolve with `OffsetReject` and
the compatible strategy.

</div>
</article>

<article class="doc-entry" id="v-from-string-lenient">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-string-lenient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-from-string-lenient" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

The same with the lenient grammar (a date with no time is the
first instant of that day in the zone).

</div>
</article>

<article class="doc-entry" id="v-from-string-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-string-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc9557/#t-OffsetConflict" title="text/time/rfc9557.OffsetConflict">OffsetConflict</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-from-string-with" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L272" title="View source at line 272">Source</a></span></div>
<div class="doc-body">

Strict, with the conflict policy and the strategy chosen.

</div>
</article>

<article class="doc-entry" id="v-strftime">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">strftime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Error" title="text/time/strtime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-strftime" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L190" title="View source at line 190">Source</a></span></div>
</article>

<article class="doc-entry" id="v-strftime-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">strftime-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Format" title="text/time/strtime.Format">Format</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Error" title="text/time/strtime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-strftime-format" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

With a format compiled once (`strtime-format-compile`).

</div>
</article>

<article class="doc-entry" id="v-strptime">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">strptime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/zoned/#t-TextError" title="text/time/zoned.TextError">TextError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-strptime" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

`strptime`, then the zone: the `%Q` name looked up in `db` when
one was read, otherwise the `%z` offset as a fixed zone, otherwise
`ZonedTextMissingZone`. (`%Q` also reads a numeric offset, which
arrives here as the offset field.)

</div>
</article>

<article class="doc-entry" id="v-text-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">text-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc9557/#t-ZonedText" title="text/time/rfc9557.ZonedText">ZonedText</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-text-lookup" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

The zone a text's annotation names: a database lookup for a name,
`zone-fixed` (no lookup) for an offset.

</div>
</article>

<article class="doc-entry" id="v-timestamp-and-offset-from-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timestamp-and-offset-from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/iso/#t-Error" title="text/time/iso.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code><span class="doc-sig-links"><a href="#v-timestamp-and-offset-from-string" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

An RFC 3339 timestamp as the instant and the offset it was written
at (strict: Text.Time.Iso's grammar).

</div>
</article>

<article class="doc-entry" id="v-timestamp-and-offset-from-string-lenient">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timestamp-and-offset-from-string-lenient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/iso/#t-Error" title="text/time/iso.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code><span class="doc-sig-links"><a href="#v-timestamp-and-offset-from-string-lenient" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L160" title="View source at line 160">Source</a></span></div>
</article>

<article class="doc-entry" id="v-timestamp-strftime-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timestamp-strftime-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-Error" title="text/time/strtime.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-timestamp-strftime-at" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

The instant read at `o`: `%z` prints the offset; `%Z` and `%Q` have
no zone to name (`%Q` prints the offset).

</div>
</article>

<article class="doc-entry" id="v-timestamp-to-string-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timestamp-to-string-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-timestamp-to-string-at" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

The civil reading of the instant at `o`, then the numeric offset
(`+00:00` for UTC, never `Z`), with the shortest exact fraction.
Total (header).

</div>
</article>

<article class="doc-entry" id="v-timestamp-to-string-at-precision">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timestamp-to-string-at-precision</strong>: (<span class="tok-variable">digits</span>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 9) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-timestamp-to-string-at-precision" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Exactly `digits` fraction digits, truncating.

</div>
</article>

<article class="doc-entry" id="v-to-broken-down">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-broken-down</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/strtime/#t-BrokenDown" title="text/time/strtime.BrokenDown">BrokenDown</a></code><span class="doc-sig-links"><a href="#v-to-broken-down" title="Permalink">#</a><a href="/packages/stdlib/text/time/zoned/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Everything a `Zoned` knows (header).

</div>
</article>
