# data/bytes/search

Exact first, last, containment and count queries over raw bytes with bounded SWAR traversals.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/bytes/search</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/bytes/search/source/">View source</a><a href="/packages/search/?q=%2Bdata/bytes/search">Search module</a><a href="/reference-sources/data/bytes/search.cinch" download="search.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../bool.md), [data/bytes](../bytes.md), [data/list](../list.md), [data/machine](../machine.md), [data/nat](../nat.md), [data/option](../option.md), [data/string](../string.md), [data/wide](../wide.md), [prim/simd-ext](../../prim/simd-ext.md).

<details class="doc-notes"><summary>Module notes</summary>

Exact raw-byte searching with bounded machine loops and portable 16-byte SIMD classification.
Complete sixteen-byte blocks use portable Data.Wide vector comparisons and bitmasks.
Scalar fringes read only their available bytes through checked Data.Bytes loads.
Public results are zero-based byte offsets; every byte value, including malformed UTF-8,
is compared exactly.

</details>

<details class="doc-synopsis" open><summary>Synopsis (9 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-contains-byte">contains-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">contains-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-count-byte">count-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-find-nibble-set-from">find-nibble-set-from</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">find-nibble-set-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-index-any-byte">index-any-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">index-any-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-index-byte">index-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">index-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-index-byte-set">index-byte-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">index-byte-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-last-index-byte">last-index-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">last-index-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-nibble-luts-ascii">nibble-luts-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nibble-luts-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>)</code></li><li><a class="syn-name" href="#v-string-find-nibble-set-from">string-find-nibble-set-from</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">string-find-nibble-set-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-contains-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">contains-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-contains-byte" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Test whether any exact byte value occurs, including zero and high-bit byte values.

</div>
</article>

<article class="doc-entry" id="v-count-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-count-byte" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Count every exact matching byte using 64-byte SIMD block accumulation,
sixteen-lane SIMD masks, and a bounded scalar fringe.

</div>
</article>

<article class="doc-entry" id="v-find-nibble-set-from">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">find-nibble-set-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-find-nibble-set-from" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Scan `buf[start..end)` using two-nibble SIMD classification `(lo-lut, hi-lut)`; returns byte offset or `-1`.

</div>
</article>

<article class="doc-entry" id="v-index-any-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">index-any-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-index-any-byte" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L332" title="View source at line 332">Source</a></span></div>
<div class="doc-body">

Find the first byte belonging to a set of ASCII bytes (`0..127`).

</div>
</article>

<article class="doc-entry" id="v-index-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">index-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-index-byte" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Find the first exact byte value, returning no offset when the input contains no match.

</div>
</article>

<article class="doc-entry" id="v-index-byte-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">index-byte-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-index-byte-set" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L327" title="View source at line 327">Source</a></span></div>
<div class="doc-body">

Find the first byte matching `(lo-lut, hi-lut)`, returning its zero-based byte offset.

</div>
</article>

<article class="doc-entry" id="v-last-index-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">last-index-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-last-index-byte" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Find the last exact byte value without decoding or changing the input.

</div>
</article>

<article class="doc-entry" id="v-nibble-luts-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nibble-luts-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>)</code><span class="doc-sig-links"><a href="#v-nibble-luts-ascii" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Build exact two-nibble `simd-u8x16-shuffle` lookup tables `(lo-lut, hi-lut)`
for any list of ASCII bytes (`0..127`), following Muła & Langdale's nibble-LUT
classification (`0x80.pl`, `branchfree.org`). Non-ASCII bytes in the list are ignored.

</div>
</article>

<article class="doc-entry" id="v-string-find-nibble-set-from">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">string-find-nibble-set-from</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-string-find-nibble-set-from" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/search/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

Scan `s[start..end)` in place without copying using two-nibble SIMD classification `(lo-lut, hi-lut)`; returns byte offset or `-1`.

</div>
</article>
