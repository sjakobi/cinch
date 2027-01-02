# text/md5

MD5 for legacy interoperability, with persistent states, little-endian digests and checked binary checkpoints.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/md5</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/md5/source/">View source</a><a href="/packages/search/?q=%2Btext/md5">Search module</a><a href="/reference-sources/text/md5.cinch" download="md5.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [text/binary](binary.md).

<details class="doc-notes"><summary>Module notes</summary>

MD5 digests, persistent streaming states and binary checkpoints.
MD5 is broken for collision resistance: use it only to interoperate with
existing formats and protocols, never for signatures or integrity checks.
Compression loads checked 64-byte little-endian blocks directly from the input
buffer and evaluates all sixty-four sequential rounds in registers with native
rotates. Updates copy pending tails into private storage. Retaining a state
branches the computation. Digest words and the length field use little-endian
order as the algorithm defines; checkpoint fields use network order.

</details>

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#t-StateError">StateError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code></li><li><a class="syn-name" href="#v-block-size">block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-state">state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code></li><li><a class="syn-name" href="#v-state-append">state-append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-append-save">state-append-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-block-size">state-block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-state-error-message">state-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-StateError" title="text/md5.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-state-load">state-load</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-StateError" title="text/md5.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code></li><li><a class="syn-name" href="#v-state-reset">state-reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code></li><li><a class="syn-name" href="#v-state-save">state-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-size">state-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-state-sum">state-sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-state-update">state-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code></li><li><a class="syn-name" href="#v-sum">sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

An immutable wrapping byte count, copied partial block and chaining value.

</div>
</article>

<article class="doc-entry" id="t-StateError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code><span class="doc-sig-links"><a href="#t-StateError" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

A checkpoint's identifier or exact byte length is invalid.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidMd5StateIdentifier"><code><strong class="tok-constructor">InvalidMd5StateIdentifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-StateError" title="text/md5.StateError">StateError</a></code><div class="doc-child-prose">The four-byte md5/version identifier is absent or does not match.</div></li><li id="k-InvalidMd5StateSize"><code><strong class="tok-constructor">InvalidMd5StateSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-StateError" title="text/md5.StateError">StateError</a></code><div class="doc-child-prose">Expected complete checkpoint length and actual input length, in that order.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-block-size" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

Compression block size in bytes, always 64.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

Digest size in bytes, always 16.

</div>
</article>

<article class="doc-entry" id="v-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code><span class="doc-sig-links"><a href="#v-state" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Initial state with no pending bytes.

</div>
</article>

<article class="doc-entry" id="v-state-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Append the digest to a copied prefix, preserving the state and caller buffer.

</div>
</article>

<article class="doc-entry" id="v-state-append-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-append-save" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Append the complete checkpoint to a copied prefix without mutating either input.

</div>
</article>

<article class="doc-entry" id="v-state-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-state-block-size" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Compression block size in bytes, always 64.

</div>
</article>

<article class="doc-entry" id="v-state-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-StateError" title="text/md5.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-state-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Render identifier errors or complete required and actual checkpoint byte lengths.

</div>
</article>

<article class="doc-entry" id="v-state-load">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-StateError" title="text/md5.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code><span class="doc-sig-links"><a href="#v-state-load" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Restore every chaining and count bit, copying only the live partial block into private storage.
Identifier checks precede exact-size checks; unused tail bytes are ignored and saved as zeros.

</div>
</article>

<article class="doc-entry" id="v-state-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code><span class="doc-sig-links"><a href="#v-state-reset" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Return the initial state, preserving the supplied state.

</div>
</article>

<article class="doc-entry" id="v-state-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-save" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Return 92 checkpoint bytes: ASCII md5, version byte 1, chaining words, zero-padded tail and count.
Every numeric field uses network order.

</div>
</article>

<article class="doc-entry" id="v-state-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-state-size" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Digest size in bytes, always 16.

</div>
</article>

<article class="doc-entry" id="v-state-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-state-sum" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L186" title="View source at line 186">Source</a></span></div>
<div class="doc-body">

Return the digest in fresh storage without changing the state.

</div>
</article>

<article class="doc-entry" id="v-state-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/md5/#t-State" title="text/md5.State">State</a></code><span class="doc-sig-links"><a href="#v-state-update" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Consume a complete chunk without mutating any previous state or retaining the input buffer.
Empty chunks preserve the supplied state. Counts use explicit unsigned 64-bit wrapping.

</div>
</article>

<article class="doc-entry" id="v-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sum" title="Permalink">#</a><a href="/packages/stdlib/text/md5/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Compute a fresh 16-byte digest of a complete input.

</div>
</article>
