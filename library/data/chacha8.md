# data/chacha8

The ChaCha8 pseudorandom generator: four interleaved eight-round blocks per vector kernel call, byte reads and state encoding.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/chacha8</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/chacha8/source/">View source</a><a href="/packages/search/?q=%2Bdata/chacha8">Search module</a><a href="/reference-sources/data/chacha8.cinch" download="chacha8.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bool](bool.md), [data/bytes](bytes.md), [data/bytes/build](bytes/build.md), [data/machine](machine.md), [data/nat](nat.md), [data/result](result.md), [data/string](string.md), [data/wide](wide.md).

<details class="doc-notes"><summary>Module notes</summary>

ChaCha8: a fast, seekable-by-state, cryptographically strong pseudorandom generator producing 64-bit
values from a 32-byte seed, with byte reads and a compact binary encoding of its state.

The generator runs four ChaCha blocks with eight rounds at a time, word-interleaved so every quarter
round is one <4 x i32> vector operation per word via Data.Wide SIMD; one block call computes all sixteen
output vectors in a single pass and yields thirty-two 64-bit outputs. After four calls the last four
outputs of the fourth become the next seed instead of being returned, so earlier outputs cannot be
recovered from a captured state. A state is an immutable value: drawing returns the value and the next
state, so a retained state replays exactly. The encoding records the seed and the number of outputs used
within the current reseed period, plus any bytes a partial read left unread.

</details>

<details class="doc-synopsis" open><summary>Synopsis (9 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Cha8Error">Cha8Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cha8Error</strong></code></li><li><a class="syn-name" href="#t-ChaCha8">ChaCha8</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ChaCha8</strong></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-marshal">marshal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a>)</code></li><li><a class="syn-name" href="#v-reseed">reseed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reseed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code></li><li><a class="syn-name" href="#v-uint64">uint64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a>)</code></li><li><a class="syn-name" href="#v-unmarshal">unmarshal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unmarshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Cha8Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cha8Error</strong></code><span class="doc-sig-links"><a href="#t-Cha8Error" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

Why a seed or an encoding was refused.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Cha8SeedSize"><code><strong class="tok-constructor">Cha8SeedSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a></code><div class="doc-child-prose">The seed is not 32 bytes (its length is given).</div></li><li id="k-Cha8BadEncoding"><code><strong class="tok-constructor">Cha8BadEncoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a></code><div class="doc-child-prose">The state encoding is malformed.</div></li><li id="k-Cha8BadReadBuffer"><code><strong class="tok-constructor">Cha8BadReadBuffer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a></code><div class="doc-child-prose">The encoding's unread-byte section is malformed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ChaCha8">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ChaCha8</strong></code><span class="doc-sig-links"><a href="#t-ChaCha8" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

A generator state: the current block's thirty-two outputs, the seed (as two U128 halves), the next output
index, how many outputs the block offers (28 in the last block of a period), the block counter (0, 4, 8 or
12) and the bytes a partial read left unread.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ChaCha8"><code><strong class="tok-constructor">ChaCha8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/rand/#instances">data/rand</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

A readable description of an error.

</div>
</article>

<article class="doc-entry" id="v-marshal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L321" title="View source at line 321">Source</a></span></div>
<div class="doc-body">

The state's encoding: "readbuf:", a length byte and the unread bytes when there are any, then "chacha8:",
the outputs used in this reseed period (big-endian 64-bit) and the seed (four little-endian 64-bit words).

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

A generator from a 32-byte seed (four little-endian 64-bit words).

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a>)</code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L265" title="View source at line 265">Source</a></span></div>
<div class="doc-body">

Read n pseudorandom bytes: unread bytes first, then whole values little-endian; a final partial value keeps
its remaining bytes for the next read.

</div>
</article>

<article class="doc-entry" id="v-reseed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reseed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code><span class="doc-sig-links"><a href="#v-reseed" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L240" title="View source at line 240">Source</a></span></div>
<div class="doc-body">

Start over from a new 32-byte seed, dropping unread bytes.

</div>
</article>

<article class="doc-entry" id="v-uint64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a>)</code><span class="doc-sig-links"><a href="#v-uint64" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

The next 64-bit value and the following state.

</div>
</article>

<article class="doc-entry" id="v-unmarshal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unmarshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-Cha8Error" title="data/chacha8.Cha8Error">Cha8Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code><span class="doc-sig-links"><a href="#v-unmarshal" title="Permalink">#</a><a href="/packages/stdlib/data/chacha8/source/#L390" title="View source at line 390">Source</a></span></div>
<div class="doc-body">

Restore a state from its encoding.

</div>
</article>
