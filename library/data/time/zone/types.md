# data/time/zone/types

Shared vocabulary for time zones: transitions, ambiguity and disambiguation policies.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/time/zone/types</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/time/zone/types/source/">View source</a><a href="/packages/search/?q=%2Bdata/time/zone/types">Search module</a><a href="/reference-sources/data/time/zone/types.cinch" download="types.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/machine](../../machine.md), [data/option](../../option.md), [data/result](../../result.md), [data/time/date-time](../date-time.md), [data/time/offset](../offset.md), [data/time/timestamp](../timestamp.md), [relation/eq](../../../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Time.Zone.Types: the vocabulary the zone modules share
(design/datetime.md, layer L2, lane C).

`Data.Time.Zone` imports `Data.Time.Zone.Posix` (a zone's tail is a
POSIX rule), and both need `OffsetInfo` and `Ambiguous`, so the
shared types live here and `Data.Time.Zone` re-exports this whole
module. Import `Data.Time.Zone` unless you are writing a zone
module.

The two mappings a time zone is (T4):
  - instant to offset: total, an `OffsetInfo` (the offset, whether
    it is daylight saving time, and the abbreviation such as "EST").
  - civil reading to offset: `Ambiguous`. A reading is
    `Unambiguous o` (it occurs once, at offset `o`), a
    `Gap before after` (it never occurs: the clocks jumped from
    offset `before` to `after` over it), or a `Fold before after`
    (it occurs twice: first at offset `before`, then at `after`).

Design law shape. Ambiguity is a value; a `Disambiguation` is an
eliminator for it, never applied silently. With `at o x` the
instant whose civil reading at offset `o` is `x`
(`offset-datetime-to-timestamp`), `ambiguous-resolve s x a` is, as
Temporal and Jiff define the four strategies:

  a               Compatible     Earlier        Later          Reject
  Unambiguous o   at o x         at o x         at o x         at o x
  Gap b a         at b x         at a x         at b x         Err
  Fold b a        at b x         at b x         at a x         Err

In a gap the reading does not exist, so it is read with the offset
that was in force on one side of the jump: reading it with the
offset BEFORE the gap gives the later instant (the reading shifted
forward by the gap's length, shown with the offset after it:
02:30 in New York's spring gap becomes 03:30 -04:00), and reading it
with the offset AFTER the gap gives the earlier instant (01:30
-05:00). In a fold the first occurrence has the offset before the
transition. "Compatible" (RFC 5545's rule) is the later instant in
a gap and the earlier one in a fold.
`ambiguous-from-lookups` derives the `Ambiguous` of a reading from
a zone's two instant-side lookups and is the one implementation
every kind of zone uses, so a gap or fold is exactly the set of
readings that zero or two instants map back to.

NAMED REFUSALS:
  - a default strategy: no function here picks one silently.
  - an instant outside the timestamp range: `AmbiguityOutOfRange`
    (only within 26 hours of the ends of the civil range).
  - sub-second offsets and leap seconds: as `Data.Time.Offset`.

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AmbiguityError">AmbiguityError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AmbiguityError</strong></code></li><li><a class="syn-name" href="#t-Ambiguous">Ambiguous</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ambiguous</strong></code></li><li><a class="syn-name" href="#t-Disambiguation">Disambiguation</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Disambiguation</strong></code></li><li><a class="syn-name" href="#t-OffsetInfo">OffsetInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OffsetInfo</strong></code></li><li><a class="syn-name" href="#v-ambiguous-compatible">ambiguous-compatible</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-compatible</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-earlier">ambiguous-earlier</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-earlier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-from-lookups">ambiguous-from-lookups</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-from-lookups</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a></code></li><li><a class="syn-name" href="#v-ambiguous-is-ambiguous">ambiguous-is-ambiguous</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-ambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ambiguous-is-fold">ambiguous-is-fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ambiguous-is-gap">ambiguous-is-gap</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-is-gap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ambiguous-later">ambiguous-later</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-later</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-offset">ambiguous-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li><li><a class="syn-name" href="#v-ambiguous-reject">ambiguous-reject</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-reject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-resolve">ambiguous-resolve</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-resolve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Disambiguation" title="data/time/zone/types.Disambiguation">Disambiguation</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/date-time/#t-DateTime" title="data/time/date-time.DateTime">DateTime</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-AmbiguityError" title="data/time/zone/types.AmbiguityError">AmbiguityError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a></code></li><li><a class="syn-name" href="#v-ambiguous-unambiguous">ambiguous-unambiguous</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ambiguous-unambiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-Ambiguous" title="data/time/zone/types.Ambiguous">Ambiguous</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li><li><a class="syn-name" href="#v-offset-info">offset-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a></code></li><li><a class="syn-name" href="#v-offset-info-abbreviation">offset-info-abbreviation</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info-abbreviation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-offset-info-is-dst">offset-info-is-dst</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info-is-dst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-offset-info-offset">offset-info-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">offset-info-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/types/#t-OffsetInfo" title="data/time/zone/types.OffsetInfo">OffsetInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a></code></li></ul>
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
