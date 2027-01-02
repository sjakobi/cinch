# text/crc64

Immutable SIMD-built polynomial tables, slicing-by-eight CRC-64, persistent states, network-order digests and table-checked checkpoints.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/crc64</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/crc64/source/">View source</a><a href="/packages/search/?q=%2Btext/crc64">Search module</a><a href="/reference-sources/text/crc64.cinch" download="crc64.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [prim/wide](../prim/wide.md), [text/binary](binary.md).

<details class="doc-notes"><summary>Module notes</summary>

CRC-64 polynomial tables, hardware CLMUL folding, persistent accumulators and binary checkpoints.
Standard ISO and ECMA polynomials use 4-way hardware carry-less multiplication
(PCLMULQDQ / PMULL) when supported by the target processor with zero table allocation.
Arbitrary reflected polynomials build slicing-by-eight storage using linear `%1` ownership
and SIMD lane generation. Digest and checkpoint words use network order.
Retaining a state branches the computation. This checksum does not authenticate data.

</details>

<details class="doc-synopsis"><summary>Synopsis (25 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#t-StateError">StateError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code></li><li><a class="syn-name" href="#t-Table">Table</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code></li><li><a class="syn-name" href="#v-ecma">ecma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ecma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-iso">iso</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">iso</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state">state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code></li><li><a class="syn-name" href="#v-state-append">state-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-append-save">state-append-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-block-size">state-block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state-error-message">state-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-StateError" title="text/crc64.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-state-load">state-load</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-StateError" title="text/crc64.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code></li><li><a class="syn-name" href="#v-state-reset">state-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code></li><li><a class="syn-name" href="#v-state-save">state-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-size">state-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state-sum">state-sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-update">state-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code></li><li><a class="syn-name" href="#v-state-word">state-word</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sum">sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-table">table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a></code></li><li><a class="syn-name" href="#v-table-entries">table-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-table-entry">table-entry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-table-sum">table-sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-table-update">table-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-update">update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L664" title="View source at line 664">Source</a></span></div>
<div class="doc-body">

An immutable checksum accumulator retaining its immutable prepared table.

</div>
</article>

<article class="doc-entry" id="t-StateError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code><span class="doc-sig-links"><a href="#t-StateError" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L721" title="View source at line 721">Source</a></span></div>
<div class="doc-body">

A checkpoint's identifier, exact byte size or prepared table does not match.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidCrc64StateIdentifier"><code><strong class="tok-constructor">InvalidCrc64StateIdentifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-StateError" title="text/crc64.StateError">StateError</a></code><div class="doc-child-prose">The four-byte crc/version identifier is absent or does not match.</div></li><li id="k-InvalidCrc64StateSize"><code><strong class="tok-constructor">InvalidCrc64StateSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-StateError" title="text/crc64.StateError">StateError</a></code><div class="doc-child-prose">Expected complete checkpoint size and actual input length.</div></li><li id="k-StateTableMismatch"><code><strong class="tok-constructor">StateTableMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-StateError" title="text/crc64.StateError">StateError</a></code><div class="doc-child-prose">Expected table fingerprint and actual checkpoint fingerprint, in that order.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Table">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code><span class="doc-sig-links"><a href="#t-Table" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L545" title="View source at line 545">Source</a></span></div>
<div class="doc-body">

An immutable polynomial table with eight derived slices, checkpoint fingerprint, and polynomial.
Retain and reuse a prepared table across updates to amortize its construction.

</div>
</article>

# Values

<article class="doc-entry" id="v-ecma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ecma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ecma" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L759" title="View source at line 759">Source</a></span></div>
<div class="doc-body">

The reflected ECMA CRC-64 polynomial, 0xC96C5795D7870F42.

</div>
</article>

<article class="doc-entry" id="v-iso">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">iso</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-iso" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L755" title="View source at line 755">Source</a></span></div>
<div class="doc-body">

The reflected ISO CRC-64 polynomial, 0xD800000000000000.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Digest size in bytes, always eight.

</div>
</article>

<article class="doc-entry" id="v-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code><span class="doc-sig-links"><a href="#v-state" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L669" title="View source at line 669">Source</a></span></div>
<div class="doc-body">

Start an accumulator at zero with the supplied prepared table.

</div>
</article>

<article class="doc-entry" id="v-state-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L706" title="View source at line 706">Source</a></span></div>
<div class="doc-body">

Append the network-order digest to a copied prefix without changing either argument.

</div>
</article>

<article class="doc-entry" id="v-state-append-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append-save" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L717" title="View source at line 717">Source</a></span></div>
<div class="doc-body">

Append a complete checkpoint to a copied prefix, preserving the state.

</div>
</article>

<article class="doc-entry" id="v-state-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-state-block-size" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L685" title="View source at line 685">Source</a></span></div>
<div class="doc-body">

Input block size in bytes, always one; updates accept any chunk length.

</div>
</article>

<article class="doc-entry" id="v-state-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-StateError" title="text/crc64.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-state-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L730" title="View source at line 730">Source</a></span></div>
<div class="doc-body">

Render a checkpoint diagnostic, including complete expected and actual byte lengths.

</div>
</article>

<article class="doc-entry" id="v-state-load">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-StateError" title="text/crc64.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code><span class="doc-sig-links"><a href="#v-state-load" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L738" title="View source at line 738">Source</a></span></div>
<div class="doc-body">

Restore a checkpoint against the supplied immutable table without retaining input bytes.
Identifier checks precede exact-size checks, which precede table matching. Every checksum word is accepted.

</div>
</article>

<article class="doc-entry" id="v-state-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code><span class="doc-sig-links"><a href="#v-state-reset" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L677" title="View source at line 677">Source</a></span></div>
<div class="doc-body">

Return a zero accumulator retaining the same prepared polynomial table.

</div>
</article>

<article class="doc-entry" id="v-state-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-save" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L711" title="View source at line 711">Source</a></span></div>
<div class="doc-body">

Return a twenty-byte checkpoint: ASCII crc, version 2, table fingerprint and checksum.
Both words use network order. The fingerprint identifies the complete base table.

</div>
</article>

<article class="doc-entry" id="v-state-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-state-size" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L681" title="View source at line 681">Source</a></span></div>
<div class="doc-body">

Digest size in bytes, always eight.

</div>
</article>

<article class="doc-entry" id="v-state-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-sum" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L693" title="View source at line 693">Source</a></span></div>
<div class="doc-body">

Return eight fresh digest bytes in network order without changing the state.

</div>
</article>

<article class="doc-entry" id="v-state-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a></code><span class="doc-sig-links"><a href="#v-state-update" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L673" title="View source at line 673">Source</a></span></div>
<div class="doc-body">

Consume a chunk without changing any earlier state, input buffer or table.

</div>
</article>

<article class="doc-entry" id="v-state-word">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-State" title="text/crc64.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-state-word" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L689" title="View source at line 689">Source</a></span></div>
<div class="doc-body">

Observe the complete numeric checksum without advancing or resetting.

</div>
</article>

<article class="doc-entry" id="v-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sum" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L763" title="View source at line 763">Source</a></span></div>
<div class="doc-body">

Compute CRC-64 with the supplied reflected polynomial. The empty checksum is zero.

</div>
</article>

<article class="doc-entry" id="v-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a></code><span class="doc-sig-links"><a href="#v-table" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Prepare all 256 polynomial entries and seven derived slices in fresh linearly owned storage.
The argument is a reflected polynomial; every U64 value is supported.

</div>
</article>

<article class="doc-entry" id="v-table-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-table-entries" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L601" title="View source at line 601">Source</a></span></div>
<div class="doc-body">

Return all 256 base entries in index order without exposing the owned backing bytes.

</div>
</article>

<article class="doc-entry" id="v-table-entry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-table-entry" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L594" title="View source at line 594">Source</a></span></div>
<div class="doc-body">

Observe a base entry at an index in 0..255; other indices return None.

</div>
</article>

<article class="doc-entry" id="v-table-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-table-sum" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L613" title="View source at line 613">Source</a></span></div>
<div class="doc-body">

Checksum all bytes from the initial zero state with a reusable prepared table.

</div>
</article>

<article class="doc-entry" id="v-table-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/crc64/#t-Table" title="text/crc64.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-table-update" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L620" title="View source at line 620">Source</a></span></div>
<div class="doc-body">

Continue any finished checksum using a prepared polynomial table.
Standard ISO and ECMA tables dispatch to 8-way hardware CLMUL + EOR3 when available.
Empty input preserves every supplied bit; inputs and table storage are never modified.

</div>
</article>

<article class="doc-entry" id="v-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-update" title="Permalink">#</a><a href="/packages/stdlib/text/crc64/source/#L770" title="View source at line 770">Source</a></span></div>
<div class="doc-body">

Continue a finished CRC-64 with a reflected polynomial, preserving empty updates.
Standard ISO and ECMA inputs of at least 16 bytes use 8-way hardware CLMUL + EOR3 with zero
table allocation; other polynomials use slicing tables for large inputs or shift registers.

</div>
</article>
