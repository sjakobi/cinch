# text/time/scan

Shared byte cursor, digit readers and digit writers for the time text modules.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/time/scan</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/time/scan/source/">View source</a><a href="/packages/search/?q=%2Btext/time/scan">Search module</a><a href="/reference-sources/text/time/scan.cinch" download="scan.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../../algebra/arithmetic.md), [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/string](../../data/string.md), [relation/eq](../../relation/eq.md), [relation/ord](../../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Time.Scan: the byte cursor, digit readers and digit writers the
datetime text modules share (Text.Time.Iso, Text.Time.Strtime, and
the later RFC 9557 and duration modules).

Design law shape. An input is a `Bytes` and a cursor is a plain `I64`
byte position; nothing here allocates per byte read, and nothing
decodes to `Char`.
  - `scan-byte-at b i` is the byte at `i` as 0..=255, and -1 for every
    position outside the buffer (negative or past the end). The end
    of input is therefore one more "byte value" a state machine
    branches on, and no read can fault.
  - `scan-digit-at b i` is 0..=9 for an ASCII digit and -1 otherwise
    (including the end).
  - `scan-digits b i n` reads exactly `n` digits as a number, or -1 if
    any of the `n` bytes is not a digit. `n` is at most 18 so the
    value fits an `I64` (the callers pass at most 9).
  - `scan-count-digits b i limit` counts the run of digits at `i`,
    stopping at `limit`.
  - `scan-fraction-digits`/`scan-fraction-head` are the two halves of
    printing a subsecond: how many digits are exact, and the leading
    digits of the nine.
  - `scan-put-byte b i v` writes one byte and answers `i + 1`;
    `scan-put-digits b i width v` writes `v` (non-negative) as exactly
    `width` decimal digits, most significant first, keeping the low
    `width` digits. A write outside the buffer is skipped, never a
    fault; the callers size their buffers exactly, so no write is
    skipped in practice.

String views. `scan-bytes-of-string` is `Data.String.string-to-bytes`:
ONE `memmove` copy of the backing. `Data.String` keeps the backing
private on purpose (its immutability contract: "every conversion out
of a String copies"), so no no-copy byte view of a `String` exists
for a module outside `Data.String`. `scan-string-of-bytes` is
`string-from-bytes`: one UTF-8 validation pass and one copy.

NAMED REFUSALS:
  - a no-copy view of a `String` as bytes: not available (above). A
    parse costs one copy of the input; a print costs one copy of the
    output buffer.
  - machine-indexed byte access: `bytes-get`/`bytes-set` take a `Nat`
    index, so every byte read converts the `I64` cursor with
    `nat-from-i64` inside `scan-byte-at`. The cursor itself, and all
    arithmetic on it, stays an `I64`.
  - a total machine division: `scan-quot`/`scan-rem` take the divisor
    at `InRange 2 9223372036854775807 I64` (the `Data.Time.Date`
    convention), which excludes both `None` cases of the checked
    operations.

</details>

<details class="doc-synopsis"><summary>Synopsis (20 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-byte-at">byte-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-bytes-of-string">bytes-of-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes-of-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-count-digits">count-digits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count-digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-digit-at">digit-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">digit-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-digits">digits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-fraction-digits">fraction-digits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fraction-digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 9) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-fraction-head">fraction-head</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fraction-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-is-space">is-space</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-length">length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-lower-at">lower-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lower-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-pow10">pow10</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pow10</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-put-byte">put-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-put-bytes">put-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-put-digits">put-digits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-quot">quot</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">d</span>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 2) 9223372036854775807) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-rem">rem</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">d</span>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 2) 9223372036854775807) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-slice">slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-string-of-bytes">string-of-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">string-of-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-take">take</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">take</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-byte-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-byte-at" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L91" title="View source at line 91">Source</a></span></div>
</article>

<article class="doc-entry" id="v-bytes-of-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes-of-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes-of-string" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

The UTF-8 bytes of a string: one copy (see the header).

</div>
</article>

<article class="doc-entry" id="v-count-digits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count-digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-count-digits" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

The length of the run of digits at `i`, at most `limit`.

</div>
</article>

<article class="doc-entry" id="v-digit-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">digit-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-digit-at" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L98" title="View source at line 98">Source</a></span></div>
</article>

<article class="doc-entry" id="v-digits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-digits" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Exactly `n` digits at `i` as a number, -1 if one is missing. The
accumulator is below 10^n <= 10^18, so the wrapping operations never
wrap for n <= 18; a larger `n` is refused with -1.

</div>
</article>

<article class="doc-entry" id="v-fraction-digits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fraction-digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 9) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-fraction-digits" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

The number of fraction digits the shortest exact rendering of a
subsecond nanosecond count needs: 0 for zero, otherwise 9 less the
trailing zeros.

</div>
</article>

<article class="doc-entry" id="v-fraction-head">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fraction-head</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-fraction-head" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L259" title="View source at line 259">Source</a></span></div>
<div class="doc-body">

The first `digits` digits of a nine-digit subsecond (truncation);
all nine for `digits` of 9 or more, the first for 1 or less.

</div>
</article>

<article class="doc-entry" id="v-is-space">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-space" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

ASCII white space: space, tab, LF, VT, FF, CR.

</div>
</article>

<article class="doc-entry" id="v-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-length" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L84" title="View source at line 84">Source</a></span></div>
</article>

<article class="doc-entry" id="v-lower-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lower-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-lower-at" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

The byte at `i` with ASCII upper case letters folded to lower case;
other bytes (and -1) unchanged.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

A zeroed buffer of `n` bytes (none for a negative `n`).

</div>
</article>

<article class="doc-entry" id="v-pow10">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pow10</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-pow10" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L228" title="View source at line 228">Source</a></span></div>
<div class="doc-body">

10^k for k in 0..=9; 1 below 0 and 10^9 above 9.

</div>
</article>

<article class="doc-entry" id="v-put-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-put-byte" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Writes the low eight bits of `v` at `i`; answers `i + 1`. Positions
are far below 2^62, so the increment does not wrap.

</div>
</article>

<article class="doc-entry" id="v-put-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-put-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Copies `n` bytes of `src` from `si` to `dst` at `di`; answers
`di + n`. A range that does not fit either buffer copies nothing.

</div>
</article>

<article class="doc-entry" id="v-put-digits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-digits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-put-digits" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

`v` as exactly `width` decimal digits at `i`; answers `i + width`.
Written from the least significant digit backward. A negative `v`
is written as zeros.

</div>
</article>

<article class="doc-entry" id="v-quot">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">d</span>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 2) 9223372036854775807) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-quot" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L217" title="View source at line 217">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rem">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">d</span>: ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 2) 9223372036854775807) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-rem" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L222" title="View source at line 222">Source</a></span></div>
</article>

<article class="doc-entry" id="v-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-slice" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

The bytes `start .. end` of `b` as a fresh buffer; the empty buffer
when the range is empty or does not lie inside `b`.

</div>
</article>

<article class="doc-entry" id="v-string-of-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">string-of-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-string-of-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

The string a printer's buffer holds. The printers write ASCII only,
so the validation never fails; the fallback is the empty string.

</div>
</article>

<article class="doc-entry" id="v-take">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">take</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-take" title="Permalink">#</a><a href="/packages/stdlib/text/time/scan/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

The first `n` bytes of `b` as a fresh buffer (all of it when `n` is
its length or more).

</div>
</article>
