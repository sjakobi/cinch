# text/adler32

Portable SIMD Adler-32 with bounded machine-word segments, persistent states, network-order digests and checked versioned checkpoints.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/adler32</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/adler32/source/">View source</a><a href="/packages/search/?q=%2Btext/adler32">Search module</a><a href="/reference-sources/text/adler32.cinch" download="adler32.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [text/binary](binary.md).

<details class="doc-notes"><summary>Module notes</summary>

Adler-32 checksums, persistent accumulators and versioned binary checkpoints.
Updates consume sixteen bytes with packed parallel weighted reductions and normalize
the two sums after segments of at most 5552 bytes. Accumulators use explicit
32-bit wrapping; normal states satisfy the segment's no-overflow bound.
Digest bytes use network order. Retaining a state branches the computation,
and all returned byte buffers are fresh. This checksum does not authenticate data.

</details>

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#t-StateError">StateError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code></li><li><a class="syn-name" href="#v-state">state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code></li><li><a class="syn-name" href="#v-state-append">state-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-append-save">state-append-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-block-size">state-block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state-error-message">state-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-StateError" title="text/adler32.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-state-load">state-load</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-StateError" title="text/adler32.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code></li><li><a class="syn-name" href="#v-state-reset">state-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code></li><li><a class="syn-name" href="#v-state-save">state-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-size">state-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state-sum">state-sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-update">state-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code></li><li><a class="syn-name" href="#v-state-word">state-word</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sum">sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-update">update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

An immutable scalar checksum accumulator; input buffers are never retained.

</div>
</article>

<article class="doc-entry" id="t-StateError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code><span class="doc-sig-links"><a href="#t-StateError" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

A checkpoint identifier or complete byte length is invalid.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidAdler32StateIdentifier"><code><strong class="tok-constructor">InvalidAdler32StateIdentifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-StateError" title="text/adler32.StateError">StateError</a></code><div class="doc-child-prose">The four-byte adl/version identifier is absent or does not match.</div></li><li id="k-InvalidAdler32StateSize"><code><strong class="tok-constructor">InvalidAdler32StateSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-StateError" title="text/adler32.StateError">StateError</a></code><div class="doc-child-prose">Expected complete checkpoint length and actual input length.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code><span class="doc-sig-links"><a href="#v-state" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Initial accumulator: low sum 1 and high sum 0.

</div>
</article>

<article class="doc-entry" id="v-state-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Append the network-order digest to a copied prefix without changing either argument.

</div>
</article>

<article class="doc-entry" id="v-state-append-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append-save" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Append a complete binary checkpoint to a copied prefix, preserving the state.

</div>
</article>

<article class="doc-entry" id="v-state-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-state-block-size" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

Preferred input granularity in bytes, always four; updates accept any chunk length.

</div>
</article>

<article class="doc-entry" id="v-state-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-StateError" title="text/adler32.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-state-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Render a checkpoint diagnostic with the complete required and actual lengths.

</div>
</article>

<article class="doc-entry" id="v-state-load">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-StateError" title="text/adler32.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code><span class="doc-sig-links"><a href="#v-state-load" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Restore a complete checkpoint without retaining its mutable input buffer.
Identifier checks precede exact-size checks. Every stored word is accepted;
ordinary checksum states should be produced by initialization and updates.

</div>
</article>

<article class="doc-entry" id="v-state-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code><span class="doc-sig-links"><a href="#v-state-reset" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Return the initial accumulator, leaving the supplied state unchanged.

</div>
</article>

<article class="doc-entry" id="v-state-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-save" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Return an eight-byte checkpoint: ASCII adl, version byte 1, and the network-order checksum.

</div>
</article>

<article class="doc-entry" id="v-state-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-state-size" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Digest size in bytes, always four.

</div>
</article>

<article class="doc-entry" id="v-state-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-sum" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Return four fresh checksum bytes in network order without advancing or resetting.

</div>
</article>

<article class="doc-entry" id="v-state-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a></code><span class="doc-sig-links"><a href="#v-state-update" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Consume a complete chunk without changing any earlier retained state or input bytes.

</div>
</article>

<article class="doc-entry" id="v-state-word">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/adler32/#t-State" title="text/adler32.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-state-word" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

Observe the complete numeric checksum without advancing the state.

</div>
</article>

<article class="doc-entry" id="v-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sum" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

Checksum all input bytes from the standard initial state 1. Empty input yields 1.

</div>
</article>

<article class="doc-entry" id="v-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-update" title="Permalink">#</a><a href="/packages/stdlib/text/adler32/source/#L34" title="View source at line 34">Source</a></span></div>
<div class="doc-body">

Continue a finished checksum with more bytes. Empty input preserves every supplied bit.
Full segments use explicit machine-word wrapping before modular reduction.

</div>
</article>
