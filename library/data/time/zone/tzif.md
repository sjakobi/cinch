# data/time/zone/tzif

Reading TZif time zone files (RFC 9636) into checked transition tables.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/time/zone/tzif</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/time/zone/tzif/source/">View source</a><a href="/packages/search/?q=%2Bdata/time/zone/tzif">Search module</a><a href="/reference-sources/data/time/zone/tzif.cinch" download="tzif.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../../algebra/arithmetic.md), [data/bool](../../bool.md), [data/bytes](../../bytes.md), [data/list](../../list.md), [data/machine](../../machine.md), [data/nat](../../nat.md), [data/option](../../option.md), [data/result](../../result.md), [data/string](../../string.md), [data/time/offset](../offset.md), [data/time/zone](../zone.md), [data/time/zone/posix](posix.md), [relation/eq](../../../relation/eq.md), [relation/ord](../../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Time.Zone.Tzif: reading TZif files
(design/datetime.md, layer L2, lane C; RFC 9636).

TZif is the binary format of the IANA time zone database as
installed under /usr/share/zoneinfo. `parse-tzif name bytes` turns
one file's bytes into a `TimeZone` named `name`, or says by name
why it could not. It is pure: reading the file is
`Effect.Time.Zone`'s.

THE FORMAT, as read here (all integers big-endian):
  - a 44-byte header: the magic "TZif", a version byte (NUL for
    version 1, the digits '2', '3', '4' for the later ones), 15
    reserved bytes, and six 32-bit counts: isutcnt, isstdcnt,
    leapcnt, timecnt, typecnt, charcnt;
  - a data block: timecnt transition instants (Unix seconds, 32-bit
    signed), timecnt one-byte local time type indices, typecnt
    six-byte local time types (32-bit signed UTC offset, a daylight
    flag byte, a byte index into the abbreviations), charcnt bytes
    of NUL-terminated abbreviations, leapcnt leap second records,
    isstdcnt and isutcnt indicator bytes;
  - in version 2 and later, a second header and a second data
    block with 64-bit instants, then a footer: a newline, a POSIX
    TZ string (possibly empty) and a newline. The second block is
    the one used; the first is only skipped over.

Design law shape. The zone is the table the file states, under
`Data.Time.Zone`'s law: local time type 0 before the first
transition, each transition's type from it on, and the footer's
rule from the last transition on. Every field is read through one
bounds-checked reader after the block's whole extent has been
checked against the buffer's length, so no input, however
malformed, can make a read fall outside the buffer; a file is
either accepted whole or refused by name.

NAMED REFUSALS (each a `TzifError`):
  - fewer bytes than the header and counts require: `TzifTruncated`
    (also an empty input, and a version 2+ file cut anywhere in
    its second header, second block or footer).
  - a first or second header without the magic: `TzifBadMagic`.
  - a version byte other than NUL, '2', '3', '4':
    `TzifUnsupportedVersion`.
  - no local time type: `TzifNoLocalTimeTypes`.
  - a transition whose type index is not below typecnt:
    `TzifTypeIndexOutOfRange`.
  - transition instants not strictly ascending:
    `TzifUnsortedTransitions`.
  - a UTC offset outside `Data.Time.Offset`'s +-25:59:59:
    `TzifBadOffset`; a daylight flag other than 0 or 1:
    `TzifBadDstFlag`.
  - an abbreviation index outside the abbreviation bytes, or an
    abbreviation with no NUL before their end:
    `TzifAbbreviationOutOfRange`; abbreviation bytes that are not
    UTF-8: `TzifBadAbbreviation`.
  - leap second records (the "right/" files, whose instants are not
    Unix time): `TzifLeapSeconds`. Leap seconds are not modelled.
  - a footer that does not begin with a newline:
    `TzifMalformedFooter`; a footer string that is not a POSIX rule:
    `TzifBadFooter` with the parser's reason.
  The standard/wall and UT/local indicators are skipped: they only
  matter for interpreting a POSIX TZ string without rules against
  another file, which nothing here does.

</details>

<details class="doc-synopsis" open><summary>Synopsis (2 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/tzif/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Why bytes are not a usable TZif file (the header's list).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-BadMagic"><code><strong class="tok-constructor">BadMagic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-UnsupportedVersion"><code><strong class="tok-constructor">UnsupportedVersion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-NoLocalTimeTypes"><code><strong class="tok-constructor">NoLocalTimeTypes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-TypeIndexOutOfRange"><code><strong class="tok-constructor">TypeIndexOutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-UnsortedTransitions"><code><strong class="tok-constructor">UnsortedTransitions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-BadOffset"><code><strong class="tok-constructor">BadOffset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-BadDstFlag"><code><strong class="tok-constructor">BadDstFlag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-AbbreviationOutOfRange"><code><strong class="tok-constructor">AbbreviationOutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-BadAbbreviation"><code><strong class="tok-constructor">BadAbbreviation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-LeapSeconds"><code><strong class="tok-constructor">LeapSeconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-MalformedFooter"><code><strong class="tok-constructor">MalformedFooter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li><li id="k-BadFooter"><code><strong class="tok-constructor">BadFooter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/posix/#t-TzError" title="data/time/zone/posix.TzError">TzError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/data/time/zone/tzif/source/#L332" title="View source at line 332">Source</a></span></div>
<div class="doc-body">

A `TimeZone` named `name` from the bytes of a TZif file (the
header's format and refusals).

</div>
</article>
