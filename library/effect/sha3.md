# effect/sha3

Inspectable SHA-3/SHAKE states, generic digest sinks, bounded reader-to-hash copying and SHAKE output as a generic reader.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/sha3</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/sha3/source/">View source</a><a href="/packages/search/?q=%2Beffect/sha3">Search module</a><a href="/reference-sources/effect/sha3.cinch" download="sha3.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/option](../data/option.md), [data/result](../data/result.md), [effect/stream](stream.md), [text/sha3](../text/sha3.md).

<details class="doc-notes"><summary>Module notes</summary>

Inspectable SHA-3 and SHAKE hashing sinks and bounded reader-to-digest copying.
The immutable digest state is the sink handle. Writes accept every byte and
never retain input buffers. Copying returns the advanced reader and the last
valid digest on failure, and never closes a borrowed source. Extendable-output
readers adapt to the generic reader protocol as unbounded sources.

</details>

<details class="doc-synopsis" open><summary>Synopsis (4 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-copy">copy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">copy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a>))</code></li><li><a class="syn-name" href="#v-hashing-writer">hashing-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hashing-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li><li><a class="syn-name" href="#v-shake-byte-reader">shake-byte-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shake-byte-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-ShakeReader" title="text/sha3.ShakeReader">ShakeReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a>)</code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-copy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">copy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a>))</code><span class="doc-sig-links"><a href="#v-copy" title="Permalink">#</a><a href="/packages/stdlib/effect/sha3/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

Hash successful reader chunks through EOF, preserving both advanced handles on errors.
A zero chunk size is rejected before reading. Invalid source counts do not enter the digest.

</div>
</article>

<article class="doc-entry" id="v-hashing-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hashing-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-hashing-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/sha3/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

Adapt a digest state to the generic byte-writer protocol.
Use the explicit state or sha3-copy when the advanced digest must be inspected.

</div>
</article>

<article class="doc-entry" id="v-shake-byte-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shake-byte-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-ShakeReader" title="text/sha3.ShakeReader">ShakeReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-shake-byte-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/sha3/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Adapt a squeezing sponge to the generic reader protocol: every read returns exactly the
requested number of output bytes, so the source never reaches end of input. Bound it with
reader-limit when a finite stream is required.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/sha3/#t-State" title="text/sha3.State">State</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/sha3/source/#L24" title="View source at line 24">Source</a></span></div>
<div class="doc-body">

Hash a whole chunk, returning its accepted count and the advanced immutable state.

</div>
</article>
