# text/crc32

Prepared reflected polynomial tables, persistent CRC-32 states and table-checked binary checkpoints.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/crc32</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/crc32/source/">View source</a><a href="/packages/search/?q=%2Btext/crc32">Search module</a><a href="/reference-sources/text/crc32.cinch" download="crc32.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [prim/wide](../prim/wide.md), [text/binary](binary.md).

<details class="doc-notes"><summary>Module notes</summary>

Prepared reflected CRC-32 tables, immutable accumulators and portable binary checkpoints.

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#t-StateError">StateError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code></li><li><a class="syn-name" href="#t-Table">Table</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state">state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code></li><li><a class="syn-name" href="#v-state-append">state-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-append-save">state-append-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-block-size">state-block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state-error-message">state-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-StateError" title="text/crc32.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-state-load">state-load</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-StateError" title="text/crc32.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code></li><li><a class="syn-name" href="#v-state-reset">state-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code></li><li><a class="syn-name" href="#v-state-save">state-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-size">state-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state-sum">state-sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-update">state-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code></li><li><a class="syn-name" href="#v-state-word">state-word</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table">table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a></code></li><li><a class="syn-name" href="#v-table-entries">table-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-entry">table-entry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-sum">table-sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-table-update">table-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L338" title="View source at line 338">Source</a></span></div>
<div class="doc-body">

An immutable checksum accumulator retaining its immutable prepared table.

</div>
</article>

<article class="doc-entry" id="t-StateError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code><span class="doc-sig-links"><a href="#t-StateError" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L396" title="View source at line 396">Source</a></span></div>
<div class="doc-body">

A checkpoint's identifier, exact byte size or prepared table does not match.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidCrc32StateIdentifier"><code><strong class="tok-constructor">InvalidCrc32StateIdentifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-StateError" title="text/crc32.StateError">StateError</a></code><div class="doc-child-prose">The four-byte crc/version identifier is absent or does not match.</div></li><li id="k-InvalidCrc32StateSize"><code><strong class="tok-constructor">InvalidCrc32StateSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-StateError" title="text/crc32.StateError">StateError</a></code><div class="doc-child-prose">Expected complete checkpoint size and actual input length.</div></li><li id="k-StateTableMismatch"><code><strong class="tok-constructor">StateTableMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-StateError" title="text/crc32.StateError">StateError</a></code><div class="doc-child-prose">Expected table fingerprint and actual checkpoint fingerprint, in that order.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Table">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code><span class="doc-sig-links"><a href="#t-Table" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

Private little-endian Slice-by-8 tables (8 x 256 U32 = 8192 bytes),
IEEE checkpoint fingerprint of table 0, and reflected polynomial.

</div>
</article>

# Values

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

Number of bytes in a CRC-32 digest.

</div>
</article>

<article class="doc-entry" id="v-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code><span class="doc-sig-links"><a href="#v-state" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

Start an accumulator at zero with the supplied prepared table.

</div>
</article>

<article class="doc-entry" id="v-state-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L381" title="View source at line 381">Source</a></span></div>
<div class="doc-body">

Append the network-order digest to a copied prefix without changing either argument.

</div>
</article>

<article class="doc-entry" id="v-state-append-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append-save" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L392" title="View source at line 392">Source</a></span></div>
<div class="doc-body">

Append a complete checkpoint to a copied prefix, preserving the state.

</div>
</article>

<article class="doc-entry" id="v-state-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-state-block-size" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L359" title="View source at line 359">Source</a></span></div>
<div class="doc-body">

Input block size in bytes, always one; updates accept any chunk length.

</div>
</article>

<article class="doc-entry" id="v-state-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-StateError" title="text/crc32.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-state-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Render a checkpoint diagnostic, including complete expected and actual byte lengths.

</div>
</article>

<article class="doc-entry" id="v-state-load">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-StateError" title="text/crc32.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code><span class="doc-sig-links"><a href="#v-state-load" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L413" title="View source at line 413">Source</a></span></div>
<div class="doc-body">

Restore a checkpoint against the supplied immutable table without retaining input bytes.
Identifier checks precede exact-size checks, which precede table matching. Every checksum word is accepted.

</div>
</article>

<article class="doc-entry" id="v-state-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code><span class="doc-sig-links"><a href="#v-state-reset" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L351" title="View source at line 351">Source</a></span></div>
<div class="doc-body">

Return a zero accumulator retaining the same prepared polynomial table.

</div>
</article>

<article class="doc-entry" id="v-state-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-save" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L386" title="View source at line 386">Source</a></span></div>
<div class="doc-body">

Return a twelve-byte checkpoint: ASCII crc, version 1, table fingerprint and checksum.
Both words use network order. The fingerprint identifies the complete base table.

</div>
</article>

<article class="doc-entry" id="v-state-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-state-size" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L355" title="View source at line 355">Source</a></span></div>
<div class="doc-body">

Digest size in bytes, always four.

</div>
</article>

<article class="doc-entry" id="v-state-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-sum" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Return four fresh digest bytes in network order without changing the state.

</div>
</article>

<article class="doc-entry" id="v-state-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a></code><span class="doc-sig-links"><a href="#v-state-update" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L347" title="View source at line 347">Source</a></span></div>
<div class="doc-body">

Consume a chunk without changing any earlier state, input buffer or table.

</div>
</article>

<article class="doc-entry" id="v-state-word">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-State" title="text/crc32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-state-word" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Observe the complete numeric checksum without advancing or resetting.

</div>
</article>

<article class="doc-entry" id="v-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a></code><span class="doc-sig-links"><a href="#v-table" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Prepare all 8 x 256 Slice-by-8 entries for any reflected polynomial.

</div>
</article>

<article class="doc-entry" id="v-table-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-entries" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Return all 256 base entries in index order without exposing the owned backing bytes.

</div>
</article>

<article class="doc-entry" id="v-table-entry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-entry" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Observe a base entry at an index in 0..255; other indices return None.

</div>
</article>

<article class="doc-entry" id="v-table-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-sum" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Checksum all bytes from the initial zero state with a reusable prepared table.

</div>
</article>

<article class="doc-entry" id="v-table-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc32/#t-Table" title="text/crc32.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-table-update" title="Permalink">#</a><a href="/packages/stdlib/text/crc32/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Continue any finished checksum using a prepared polynomial table.
Empty input preserves every supplied bit; inputs and table storage are never modified.

</div>
</article>
