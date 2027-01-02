# effect/time/zone

The system time zone database and the current system zone.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/time/zone</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/time/zone/source/">View source</a><a href="/packages/search/?q=%2Beffect/time/zone">Search module</a><a href="/reference-sources/effect/time/zone.cinch" download="zone.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/path](../../data/path.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/time/timestamp](../../data/time/timestamp.md), [data/time/zone](../../data/time/zone.md), [data/time/zone/tzif](../../data/time/zone/tzif.md), [data/time/zoned](../../data/time/zoned.md), [effect/fs](../fs.md), [effect/time](../time.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Effect.Time.Zone: the time zone database and the system zone
(design/datetime.md, layer L5, lane C; T5, T12).

Getting a `TimeZone` by name reads a file, so it is an effect under
`[IO]` and it is kept apart from using a zone, which
is pure (T5). A `TzDb` is a value naming a zoneinfo directory (a
tree of TZif files, one per zone, at the path its IANA name
spells); `tzdb-lookup` reads one file through `Effect.Fs` and
parses it with `Data.Time.Zone.Tzif`. Nothing is cached: keep the
`TimeZone`.

Design law shape. `tzdb-lookup db name` reads exactly the file
`<directory>/<name>` and nothing else, and only for a name that
`tzdb-valid-name` accepts: non-empty, at most 255 bytes, made of
`/`-separated components that are each non-empty, not `.` or `..`,
and spelled with ASCII letters, digits, `.`, `_`, `+` and `-`. Such
a name has no leading `/` and no `..`, so the path cannot leave the
database directory by its spelling (a symbolic link inside the
directory is the directory owner's business). The zone's name is
the name it was looked up under. The error says which stage
refused: the name, the file system, or the file's contents.
`system-time-zone` never fails: it answers the zone it found and
`system-time-zone-source` says where from.

NAMED REFUSALS:
  - the `TZ` and `TZDIR` environment variables: the prelude has no
    reader for the process environment (`Effect.Process`'s header
    records the refusal), so `tzdb-system` is always
    /usr/share/zoneinfo and `system-time-zone` does not consult
    `TZ`. When an environment reader exists, `TZ` goes first in
    `system-time-zone` and `TZDIR` in `tzdb-system`; meanwhile a
    caller holding the variable's text can use `tzdb-lookup` or
    `Data.Time.Zone.Posix.parse-posix-tz` on it.
  - the target of the /etc/localtime symbolic link: `Effect.Fs` has
    no `readlink`, so the zone's NAME is taken from /etc/timezone
    (the Debian convention) when that file names a zone the
    database has; otherwise the bytes of /etc/localtime are parsed
    and the zone is named "Etc/Unknown" (Jiff's name for a system
    zone it cannot identify).
  - a bundled or build-time database (T13): not built.
  - caching and reloading.
  - names outside the grammar above, even if a file exists for
    them (`posixrules`, `right/...` parse or not on their merits;
    `../x` and `/x` are refused unread).

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-SystemZone">SystemZone</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SystemZone</strong></code></li><li><a class="syn-name" href="#t-SystemZoneSource">SystemZoneSource</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SystemZoneSource</strong></code></li><li><a class="syn-name" href="#t-TzDb">TzDb</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TzDb</strong></code></li><li><a class="syn-name" href="#t-TzLookupError">TzLookupError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TzLookupError</strong></code></li><li><a class="syn-name" href="#v-system-time">system-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">system-time</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-system-time-zone-source">system-time-zone-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">system-time-zone-source</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZone" title="effect/time/zone.SystemZone">SystemZone</a></code></li><li><a class="syn-name" href="#v-system-zone-source">system-zone-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">system-zone-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZone" title="effect/time/zone.SystemZone">SystemZone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZoneSource" title="effect/time/zone.SystemZoneSource">SystemZoneSource</a></code></li><li><a class="syn-name" href="#v-system-zone-time">system-zone-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">system-zone-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZone" title="effect/time/zone.SystemZone">SystemZone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-tzdb-at">tzdb-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tzdb-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a></code></li><li><a class="syn-name" href="#v-tzdb-directory">tzdb-directory</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tzdb-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-tzdb-lookup">tzdb-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tzdb-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code></li><li><a class="syn-name" href="#v-tzdb-system">tzdb-system</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tzdb-system</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a></code></li><li><a class="syn-name" href="#v-tzdb-valid-name">tzdb-valid-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tzdb-valid-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-zoned-now">zoned-now</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zoned-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li><li><a class="syn-name" href="#v-zoned-now-system">zoned-now-system</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zoned-now-system</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-SystemZone">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SystemZone</strong></code><span class="doc-sig-links"><a href="#t-SystemZone" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

The system zone and where it came from.

</div>
</article>

<article class="doc-entry" id="t-SystemZoneSource">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SystemZoneSource</strong></code><span class="doc-sig-links"><a href="#t-SystemZoneSource" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Where `system-time-zone` found its answer.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FromEtcTimezone"><code><strong class="tok-constructor">FromEtcTimezone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZoneSource" title="effect/time/zone.SystemZoneSource">SystemZoneSource</a></code><div class="doc-child-prose">/etc/timezone named a zone the system database has.</div></li><li id="k-FromEtcLocaltime"><code><strong class="tok-constructor">FromEtcLocaltime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZoneSource" title="effect/time/zone.SystemZoneSource">SystemZoneSource</a></code><div class="doc-child-prose">The contents of /etc/localtime (named &quot;Etc/Unknown&quot;).</div></li><li id="k-FallbackUtc"><code><strong class="tok-constructor">FallbackUtc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZoneSource" title="effect/time/zone.SystemZoneSource">SystemZoneSource</a></code><div class="doc-child-prose">Neither worked: UTC.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TzDb">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TzDb</strong></code><span class="doc-sig-links"><a href="#t-TzDb" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

A zoneinfo directory. Abstract; `tzdb-at` makes one.

</div>
</article>

<article class="doc-entry" id="t-TzLookupError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TzLookupError</strong></code><span class="doc-sig-links"><a href="#t-TzLookupError" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Why a lookup failed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidName"><code><strong class="tok-constructor">InvalidName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a></code><div class="doc-child-prose">The name is not a zone name (the header's grammar); no file was touched.</div></li><li id="k-NotFound"><code><strong class="tok-constructor">NotFound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a></code><div class="doc-child-prose">The database has no file of that name (or it is a directory).</div></li><li id="k-Unreadable"><code><strong class="tok-constructor">Unreadable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/fs/#t-Error" title="effect/fs.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a></code><div class="doc-child-prose">The file exists and could not be read.</div></li><li id="k-Malformed"><code><strong class="tok-constructor">Malformed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/tzif/#t-Error" title="data/time/zone/tzif.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a></code><div class="doc-child-prose">The file is not a usable TZif file.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-system-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">system-time</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-system-time" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

The system's zone.

</div>
</article>

<article class="doc-entry" id="v-system-time-zone-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">system-time-zone-source</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZone" title="effect/time/zone.SystemZone">SystemZone</a></code><span class="doc-sig-links"><a href="#v-system-time-zone-source" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

The system's zone and where it was found: /etc/timezone's name
looked up in the system database, else the contents of
/etc/localtime, else UTC. (`TZ` is not consulted; see NAMED
REFUSALS.)

</div>
</article>

<article class="doc-entry" id="v-system-zone-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">system-zone-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZone" title="effect/time/zone.SystemZone">SystemZone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZoneSource" title="effect/time/zone.SystemZoneSource">SystemZoneSource</a></code><span class="doc-sig-links"><a href="#v-system-zone-source" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L113" title="View source at line 113">Source</a></span></div>
</article>

<article class="doc-entry" id="v-system-zone-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">system-zone-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-SystemZone" title="effect/time/zone.SystemZone">SystemZone</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-system-zone-time" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L109" title="View source at line 109">Source</a></span></div>
</article>

<article class="doc-entry" id="v-tzdb-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tzdb-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a></code><span class="doc-sig-links"><a href="#v-tzdb-at" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

The database rooted at a directory (absolute, or relative to the
process's working directory).

</div>
</article>

<article class="doc-entry" id="v-tzdb-directory">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tzdb-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-tzdb-directory" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L131" title="View source at line 131">Source</a></span></div>
</article>

<article class="doc-entry" id="v-tzdb-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tzdb-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzLookupError" title="effect/time/zone.TzLookupError">TzLookupError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a></code><span class="doc-sig-links"><a href="#v-tzdb-lookup" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

The zone called `name` in the database. The path's kind is asked
first and only a regular file is read: a zone name that is a
directory of the database (`America`) is `TzNotFound`, and
`fs-read` is never pointed at a directory (it sizes its buffer
from `lseek`, which on a directory can answer an enormous
length and exhaust the heap).

</div>
</article>

<article class="doc-entry" id="v-tzdb-system">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tzdb-system</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/time/zone/#t-TzDb" title="effect/time/zone.TzDb">TzDb</a></code><span class="doc-sig-links"><a href="#v-tzdb-system" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

The system database, /usr/share/zoneinfo (see NAMED REFUSALS for
`TZDIR`).

</div>
</article>

<article class="doc-entry" id="v-tzdb-valid-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tzdb-valid-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-tzdb-valid-name" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L175" title="View source at line 175">Source</a></span></div>
<div class="doc-body">

Whether a string is a zone name (the header's grammar). Pure.

</div>
</article>

<article class="doc-entry" id="v-zoned-now">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zoned-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zone/#t-Zone" title="data/time/zone.Zone">Zone</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-zoned-now" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L276" title="View source at line 276">Source</a></span></div>
<div class="doc-body">

The current instant read in a zone.

</div>
</article>

<article class="doc-entry" id="v-zoned-now-system">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zoned-now-system</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/zoned/#t-Zoned" title="data/time/zoned.Zoned">Zoned</a></code><span class="doc-sig-links"><a href="#v-zoned-now-system" title="Permalink">#</a><a href="/packages/stdlib/effect/time/zone/source/#L280" title="View source at line 280">Source</a></span></div>
<div class="doc-body">

The current instant read in the system's zone.

</div>
</article>
