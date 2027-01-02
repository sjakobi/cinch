# text/tab-writer

Elastic tabstops: align tab-separated cells into padded columns, with escapes, HTML-aware widths, right alignment and incremental flushing.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/tab-writer</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/tab-writer/source/">View source</a><a href="/packages/search/?q=%2Btext/tab-writer">Search module</a><a href="/reference-sources/text/tab-writer.cinch" download="tab-writer.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md).

<details class="doc-notes"><summary>Module notes</summary>

Elastic tabstops: align tab-separated cells into columns, the way terminal tables and aligned listings need.
Input is a sequence of cells, each terminated by a horizontal tab ('\t') or
a vertical tab ('\v'); a newline ends a line and a form feed ('\f') ends a
line and forces output. Consecutive lines whose cells reach the same column
form a column block; every cell in a block is padded to the block's widest
cell plus the configured padding. The last cell of each line is never
aligned. Text between two 0xff escape bytes is copied literally (its tabs and
newlines do not split cells), and with tab-filter-html, HTML tags have zero
width and entities a width of one. Cell width counts Unicode scalars, using
SWAR to skip eight bytes at a time; in malformed UTF-8 every byte that is not
a continuation byte counts as one column.

The writer is an immutable value: tab-write returns the output that became
final (blocks are released at a form feed or after a line with a single
cell) together with the advanced writer, and tab-flush releases everything
buffered. Retaining a writer branches the formatting.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Config">Config</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code></li><li><a class="syn-name" href="#t-TabWriter">TabWriter</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TabWriter</strong></code></li><li><a class="syn-name" href="#v-align-right">align-right</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">align-right</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-config">config</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 255) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-Config" title="text/tab-writer.Config">Config</a></code></li><li><a class="syn-name" href="#v-debug">debug</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">debug</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-discard-empty-columns">discard-empty-columns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">discard-empty-columns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-escape">escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-filter-html">filter-html</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">filter-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-flush">flush</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a>)</code></li><li><a class="syn-name" href="#v-indent">indent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-strip-escape">strip-escape</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">strip-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tab-format">tab-format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tab-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-Config" title="text/tab-writer.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a>)</code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-Config" title="text/tab-writer.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Config">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code><span class="doc-sig-links"><a href="#t-Config" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

Formatting parameters: minimum cell width, tab width (for tab padding), padding added to the
widest cell, the padding byte, and the bitwise union of the flag constants.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Config"><code><strong class="tok-constructor">Config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">r</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">r</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">r</span> <span class="tok-operator">&lt;=</span> 255 } <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-Config" title="text/tab-writer.Config">Config</a></code><div class="doc-child-prose">Private fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TabWriter">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TabWriter</strong></code><span class="doc-sig-links"><a href="#t-TabWriter" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Buffered lines (most recent first, each line's cells in order), the current line's finished
cells (most recent first), the current cell's chunks (most recent first) and width, and the lexer.

</div>
</article>

# Values

<article class="doc-entry" id="v-align-right">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">align-right</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-align-right" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

Pad cells on the left, aligning their text to the right edge of the column.

</div>
</article>

<article class="doc-entry" id="v-config">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> ((<a class="doc-type-link tok-constructor" href="/packages/stdlib/algebra/arithmetic/#t-InRange" title="algebra/arithmetic.InRange">InRange</a> 0) 255) <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-Config" title="text/tab-writer.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Build a configuration. A padding byte of 9 (tab) pads with tabs of the given tab width, rounding
column widths up to multiples of it; any other byte pads with repetitions of that byte.
Tab padding implies left alignment, so tab-align-right is cleared when the padding byte is a tab.

</div>
</article>

<article class="doc-entry" id="v-debug">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">debug</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-debug" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Print a vertical bar between columns and a dashed line after each form feed.

</div>
</article>

<article class="doc-entry" id="v-discard-empty-columns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">discard-empty-columns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-discard-empty-columns" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Give columns whose cells are all empty and soft-terminated a width of zero.

</div>
</article>

<article class="doc-entry" id="v-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-escape" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

The escape byte, 0xff, that brackets literal text.

</div>
</article>

<article class="doc-entry" id="v-filter-html">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">filter-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-filter-html" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

Treat HTML tags as zero width and entities as width one; both are copied unchanged.

</div>
</article>

<article class="doc-entry" id="v-flush">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flush</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a>)</code><span class="doc-sig-links"><a href="#v-flush" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Release every buffered line and the pending cell, ending any open escape, as final output.
The final line receives no newline of its own; the writer is empty afterwards.

</div>
</article>

<article class="doc-entry" id="v-indent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-indent" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Pad leading empty cells with tabs, whatever the padding byte, so indentation stays tab-based.

</div>
</article>

<article class="doc-entry" id="v-strip-escape">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">strip-escape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-strip-escape" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Remove the 0xff escape bytes that bracket literal text instead of copying them.

</div>
</article>

<article class="doc-entry" id="v-tab-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tab-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-Config" title="text/tab-writer.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tab-format" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Format an entire input as one write followed by a flush.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Consume input and return the output that became final, with the advanced writer.

</div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-Config" title="text/tab-writer.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tab-writer/#t-TabWriter" title="text/tab-writer.TabWriter">TabWriter</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/text/tab-writer/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

A writer with nothing buffered.

</div>
</article>
