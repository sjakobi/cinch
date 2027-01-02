# data/unicode/range

Immutable Unicode range tables with checked construction, exact membership and copied observations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/unicode/range</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/unicode/range/source/">View source</a><a href="/packages/search/?q=%2Bdata/unicode/range">Search module</a><a href="/reference-sources/data/unicode/range.cinch" download="range.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../bool.md), [data/bytes](../bytes.md), [data/bytes/word](../bytes/word.md), [data/char](../char.md), [data/list](../list.md), [data/machine](../machine.md), [data/nat](../nat.md), [data/option](../option.md), [data/result](../result.md), [data/unicode/tables](tables.md).

<details class="doc-synopsis"><summary>Synopsis (27 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Table">Table</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code></li><li><a class="syn-name" href="#t-UnicodeRange16">UnicodeRange16</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">UnicodeRange16</strong></code></li><li><a class="syn-name" href="#t-UnicodeRange32">UnicodeRange32</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">UnicodeRange32</strong></code></li><li><a class="syn-name" href="#v-builtin-range-table">builtin-range-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">builtin-range-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code></li><li><a class="syn-name" href="#v-error-index">error-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-error-is-wide">error-is-wide</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-is-wide</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-in-code">in-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">in-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-one-of">is-one-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-one-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-one-of-code">is-one-of-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-one-of-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-latin-offset">latin-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">latin-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-range-contains">range-contains</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range-contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-range-contains-code">range-contains-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range-contains-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-range-table">range-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code></li><li><a class="syn-name" href="#v-range16-at">range16-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range16-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a></code></li><li><a class="syn-name" href="#v-range16-count">range16-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range16-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-range16-high">range16-high</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range16-high</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-range16-low">range16-low</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range16-low</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-range16-stride">range16-stride</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range16-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-range32-at">range32-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range32-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a></code></li><li><a class="syn-name" href="#v-range32-count">range32-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range32-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-range32-high">range32-high</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range32-high</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-range32-low">range32-low</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range32-low</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-range32-stride">range32-stride</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">range32-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-clone">table-clone</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code></li><li><a class="syn-name" href="#v-table-with-offset">table-with-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-with-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code></li><li><a class="syn-name" href="#v-unicode-in">unicode-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unicode-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

A precise invalid custom interval or metadata observation.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RangeInvalidBounds"><code><strong class="tok-constructor">RangeInvalidBounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a></code><div class="doc-child-prose">A reversed or out-of-domain interval; the flag identifies the 32-bit half.</div></li><li id="k-RangeZeroStride"><code><strong class="tok-constructor">RangeZeroStride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a></code><div class="doc-child-prose">A zero stride; the flag identifies the 32-bit half.</div></li><li id="k-RangeInvalidOrder"><code><strong class="tok-constructor">RangeInvalidOrder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a></code><div class="doc-child-prose">An overlapping or out-of-order interval; the flag identifies the 32-bit half.</div></li><li id="k-RangeInvalidLatinOffset"><code><strong class="tok-constructor">RangeInvalidLatinOffset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a></code><div class="doc-child-prose">A supplied Latin-1 prefix count differs from the validated interval metadata.</div></li><li id="k-RangeTooManyRecords"><code><strong class="tok-constructor">RangeTooManyRecords</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a></code><div class="doc-child-prose">More records than the complete Unicode domain can contain.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Table">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code><span class="doc-sig-links"><a href="#t-Table" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

An immutable built-in table or private copied custom interval storage.

</div>
</article>

<article class="doc-entry" id="t-UnicodeRange16">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">UnicodeRange16</strong></code><span class="doc-sig-links"><a href="#t-UnicodeRange16" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

An inclusive 16-bit strided code-point interval, which may include surrogates.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkUnicodeRange16"><code><strong class="tok-constructor">MkUnicodeRange16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a></code><div class="doc-child-prose">Observable raw fields; a custom table validates nonzero stride and ordering.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-UnicodeRange32">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">UnicodeRange32</strong></code><span class="doc-sig-links"><a href="#t-UnicodeRange32" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">

An inclusive supplementary-plane strided code-point interval.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkUnicodeRange32"><code><strong class="tok-constructor">MkUnicodeRange32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a></code><div class="doc-child-prose">Observable raw fields; a custom table validates the Unicode domain and ordering.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-builtin-range-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">builtin-range-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code><span class="doc-sig-links"><a href="#v-builtin-range-table" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Select one immutable built-in identity, rejecting out-of-range internal identifiers.

</div>
</article>

<article class="doc-entry" id="v-error-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-error-index" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

Observe the zero-based invalid interval index; metadata-only failures return zero.

</div>
</article>

<article class="doc-entry" id="v-error-is-wide">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-is-wide</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-error-is-wide" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Identify an invalid interval in the supplementary-plane half; metadata-only failures return false.

</div>
</article>

<article class="doc-entry" id="v-in-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">in-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-in-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

Test numeric membership in any supplied immutable table, retaining invalid-input policy.

</div>
</article>

<article class="doc-entry" id="v-is-one-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-one-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-one-of" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Test a table list before a scalar, with the same union semantics as unicode-in.

</div>
</article>

<article class="doc-entry" id="v-is-one-of-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-one-of-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-one-of-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

Test a table list before a numeric code point, with the same union semantics as unicode-in-code.

</div>
</article>

<article class="doc-entry" id="v-latin-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">latin-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-latin-offset" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Observe the exact original built-in Latin offset, or the calculated custom prefix count.

</div>
</article>

<article class="doc-entry" id="v-range-contains">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range-contains</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-range-contains" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L298" title="View source at line 298">Source</a></span></div>
<div class="doc-body">

Test the membership of one valid scalar without copying or exposing a backing table.

</div>
</article>

<article class="doc-entry" id="v-range-contains-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range-contains-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-range-contains-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L285" title="View source at line 285">Source</a></span></div>
<div class="doc-body">

Test numeric membership, including surrogates and excluding negative or out-of-domain values.

</div>
</article>

<article class="doc-entry" id="v-range-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code><span class="doc-sig-links"><a href="#v-range-table" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Construct a validated custom code-point table, including legitimate surrogate intervals.

</div>
</article>

<article class="doc-entry" id="v-range16-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range16-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a></code><span class="doc-sig-links"><a href="#v-range16-at" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L229" title="View source at line 229">Source</a></span></div>
<div class="doc-body">

Observe a 16-bit record by zero-based index; invalid indices return None.

</div>
</article>

<article class="doc-entry" id="v-range16-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range16-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-range16-count" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Observe the original number of 16-bit records without materializing the table.

</div>
</article>

<article class="doc-entry" id="v-range16-high">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range16-high</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-range16-high" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

The upper inclusive 16-bit bound, whether or not the stride lands on it.

</div>
</article>

<article class="doc-entry" id="v-range16-low">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range16-low</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-range16-low" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

The lower inclusive 16-bit bound.

</div>
</article>

<article class="doc-entry" id="v-range16-stride">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range16-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-range16-stride" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

The exact original 16-bit stride.

</div>
</article>

<article class="doc-entry" id="v-range32-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range32-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a></code><span class="doc-sig-links"><a href="#v-range32-at" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L236" title="View source at line 236">Source</a></span></div>
<div class="doc-body">

Observe a supplementary-plane record by zero-based index; invalid indices return None.

</div>
</article>

<article class="doc-entry" id="v-range32-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range32-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-range32-count" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Observe the original number of supplementary-plane records without materializing them.

</div>
</article>

<article class="doc-entry" id="v-range32-high">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range32-high</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-range32-high" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

The upper inclusive supplementary-plane bound, whether or not the stride lands on it.

</div>
</article>

<article class="doc-entry" id="v-range32-low">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range32-low</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-range32-low" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

The lower inclusive supplementary-plane bound.

</div>
</article>

<article class="doc-entry" id="v-range32-stride">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">range32-stride</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-range32-stride" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

The exact original 32-bit stride, including values larger than the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-table-clone">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-clone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code><span class="doc-sig-links"><a href="#v-table-clone" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Retain an independent immutable table value without copying private storage.

</div>
</article>

<article class="doc-entry" id="v-table-with-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-with-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange16" title="data/unicode/range.UnicodeRange16">UnicodeRange16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-UnicodeRange32" title="data/unicode/range.UnicodeRange32">UnicodeRange32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Error" title="data/unicode/range.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a></code><span class="doc-sig-links"><a href="#v-table-with-offset" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

Construct a custom table only when the explicit Latin prefix matches its validated metadata.

</div>
</article>

<article class="doc-entry" id="v-unicode-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unicode-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/range/#t-Table" title="data/unicode/range.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-unicode-in" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/range/source/#L306" title="View source at line 306">Source</a></span></div>
<div class="doc-body">

Test scalar membership in any supplied immutable table.

</div>
</article>
