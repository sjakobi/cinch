# data/suffix-array

Immutable O(n log n) suffix arrays over raw bytes with binary-search lookup, regex search and checked versioned binary serialization.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/suffix-array</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/suffix-array/source/">View source</a><a href="/packages/search/?q=%2Bdata/suffix-array">Search module</a><a href="/reference-sources/data/suffix-array.cinch" download="suffix-array.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/bytes](bytes.md), [data/bytes/word](bytes/word.md), [data/list](list.md), [data/machine](machine.md), [data/nat](nat.md), [data/option](option.md), [data/ordering](ordering.md), [data/result](result.md), [data/string](string.md), [text/regex](../text/regex.md).

<details class="doc-notes"><summary>Module notes</summary>

In-memory suffix array for fast substring search, sorted match lookup,
regular expression scanning, and validated binary serialization.

A SuffixArray owns an immutable owned-bytes of its indexed byte sequence and
the lexicographically sorted array of all suffix starting offsets. Neither
construction nor inspection aliases caller-owned byte buffers, so mutating
a buffer passed to suffix-array-new or returned by suffix-array-bytes never
invalidates the index.

Construction uses prefix doubling with linear counting sort in O(n log n)
time and O(n) space over packed little-endian offset tables, with early exit
once all suffix ranks become unique. Substring queries run two binary
searches in O(log(n) * len(pattern) + k) time. Serialization uses a
versioned binary framing ("CSA1") whose decoder checks header integrity,
exact payload length, permutation validity, and full lexicographic order in
O(n) time before accepting an index.

</details>

<details class="doc-synopsis" open><summary>Synopsis (13 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-SuffixArray">SuffixArray</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SuffixArray</strong></code></li><li><a class="syn-name" href="#v-at">at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-count">count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-Error" title="data/suffix-array.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-Error" title="data/suffix-array.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-find-all-regex">find-all-regex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">find-all-regex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-len">len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-lookup">lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-lookup-sorted">lookup-sorted</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-sorted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Reasons why decoding a serialized suffix array can fail.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidHeader"><code><strong class="tok-constructor">InvalidHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-Error" title="data/suffix-array.Error">Error</a></code><div class="doc-child-prose">The header magic, version, entry width, reserved flags, or declared length is invalid.</div></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-Error" title="data/suffix-array.Error">Error</a></code><div class="doc-child-prose">The input ended before the full header, data bytes, and suffix table were present.</div></li><li id="k-CorruptIndex"><code><strong class="tok-constructor">CorruptIndex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-Error" title="data/suffix-array.Error">Error</a></code><div class="doc-child-prose">Trailing bytes were present or the suffix table failed bounds, uniqueness, or order validation.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SuffixArray">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SuffixArray</strong></code><span class="doc-sig-links"><a href="#t-SuffixArray" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

An immutable suffix array over a private owned-bytes of the indexed bytes
together with its packed sorted suffix offsets.

</div>
</article>

# Values

<article class="doc-entry" id="v-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-at" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

Read the suffix starting offset at position pos in the sorted suffix array.

</div>
</article>

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Return a fresh copy of the indexed bytes so the caller cannot mutate internal storage.

</div>
</article>

<article class="doc-entry" id="v-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-count" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Count all occurrences of pattern in the indexed bytes in O(log(n) * len(pattern)) time.
An empty pattern returns zero.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-Error" title="data/suffix-array.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

Decode and validate a "CSA1" binary suffix array representation.
Rejects malformed headers, truncated payloads, trailing bytes, out-of-range offsets,
duplicate offsets, and unsorted suffix tables.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Encode a suffix array into the versioned "CSA1" binary representation containing
the 16-byte header, raw indexed bytes, and packed little-endian suffix offsets.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-Error" title="data/suffix-array.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Human-readable explanation of a suffix array decode error.

</div>
</article>

<article class="doc-entry" id="v-find-all-regex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">find-all-regex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/regex/#t-Regex" title="text/regex.Regex">Regex</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-find-all-regex" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Find up to limit non-overlapping matches of a compiled regular expression as (start, end)
byte offset pairs in ascending order. A negative limit returns all matches; zero returns Nil.
Returns Nil when the indexed bytes are not valid UTF-8.

</div>
</article>

<article class="doc-entry" id="v-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-len" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Number of indexed bytes (and suffixes) in the suffix array.

</div>
</article>

<article class="doc-entry" id="v-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-lookup" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Return at most limit starting offsets where pat occurs in the indexed bytes.
A negative limit returns all matches; zero or an empty pattern returns Nil.
Offsets are returned in suffix-array order in O(log(n) * len(pat) + k) time.

</div>
</article>

<article class="doc-entry" id="v-lookup-sorted">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-sorted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-lookup-sorted" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Return at most limit starting offsets where pat occurs, sorted in ascending offset order.
A negative limit returns all matches in ascending document order; zero or an empty pattern returns Nil.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/suffix-array/#t-SuffixArray" title="data/suffix-array.SuffixArray">SuffixArray</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/data/suffix-array/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

Build an immutable suffix array over a fresh owned-bytes copy of the input bytes.

</div>
</article>
