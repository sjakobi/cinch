# crypto/ml-kem

ML-KEM-768 and ML-KEM-1024 key encapsulation (FIPS 203) with branch-free SIMD lane kernels.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/ml-kem</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/ml-kem/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/ml-kem">Search module</a><a href="/reference-sources/crypto/ml-kem.cinch" download="ml-kem.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [crypto/constant-time](constant-time.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [prim/wide](../prim/wide.md), [text/sha3](../text/sha3.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

ML-KEM (FIPS 203), the module-lattice key-encapsulation mechanism, with the ML-KEM-768 and ML-KEM-1024 parameter sets.
A decapsulation key is derived from a 64-byte seed and kept as that seed (its
byte form here); the encapsulation key is its public half. Encapsulation
turns 32 bytes of fresh randomness into a 32-byte shared key and a
ciphertext; decapsulation recovers the key, and a ciphertext that does not
re-encrypt to itself yields a pseudorandom rejection key instead, selected
in constant time. Encapsulation keys from outside are checked for
coefficients outside the field. Polynomial vectors and matrices live in flat
contiguous `Bytes` buffers (`k * 512` and `k * k * 512` bytes of little-endian
16-bit coefficients, zero linked-list allocations); transforms, products,
compression, and sampling run as multi-versioned SIMD Montgomery kernels
(AVX-512BW / AVX2 / SSE2 / AArch64 512-bit SME2 / NEON) with 8-way/4-way
SIMD SHAKE128/SHAKE256 matrix and noise expansion.
Effect.Crypto draws seeds and randomness from the operating system.

</details>

<details class="doc-synopsis" open><summary>Synopsis (18 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-DecapsulationKey">DecapsulationKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecapsulationKey</strong></code></li><li><a class="syn-name" href="#t-EncapsulationKey">EncapsulationKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncapsulationKey</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Parameters">Parameters</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parameters</strong></code></li><li><a class="syn-name" href="#v-mlkem-ciphertext-size">mlkem-ciphertext-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-ciphertext-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mlkem-decapsulate">mlkem-decapsulate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mlkem-decapsulation-key">mlkem-decapsulation-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulation-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a></code></li><li><a class="syn-name" href="#v-mlkem-decapsulation-key-bytes">mlkem-decapsulation-key-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulation-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mlkem-decapsulation-key-parameters">mlkem-decapsulation-key-parameters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulation-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-mlkem-encapsulate-with">mlkem-encapsulate-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulate-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-mlkem-encapsulation-key">mlkem-encapsulation-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a></code></li><li><a class="syn-name" href="#v-mlkem-encapsulation-key-bytes">mlkem-encapsulation-key-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mlkem-encapsulation-key-of">mlkem-encapsulation-key-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a></code></li><li><a class="syn-name" href="#v-mlkem-encapsulation-key-parameters">mlkem-encapsulation-key-parameters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-mlkem-encapsulation-key-size">mlkem-encapsulation-key-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mlkem-error-message">mlkem-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-mlkem-seed-size">mlkem-seed-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-seed-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mlkem-shared-key-size">mlkem-shared-key-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mlkem-shared-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-DecapsulationKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecapsulationKey</strong></code><span class="doc-sig-links"><a href="#t-DecapsulationKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

A decapsulation key: its seed, contiguous s-hat (k * 512 B), its encapsulation key, and the rejection secret z.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DecapsulationKey"><code><strong class="tok-constructor">DecapsulationKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-EncapsulationKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncapsulationKey</strong></code><span class="doc-sig-links"><a href="#t-EncapsulationKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

An encapsulation key: parameters, its bytes, contiguous t-hat (k * 512 B), contiguous A-hat (k * k * 512 B), and H of the bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-EncapsulationKey"><code><strong class="tok-constructor">EncapsulationKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

A rejected input.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidSeedSize"><code><strong class="tok-constructor">InvalidSeedSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a></code><div class="doc-child-prose">Seeds are 64 bytes; the length given.</div></li><li id="k-InvalidEncapsulationKey"><code><strong class="tok-constructor">InvalidEncapsulationKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a></code><div class="doc-child-prose">An encapsulation key of the wrong length or with a coefficient of at least q.</div></li><li id="k-InvalidCiphertextSize"><code><strong class="tok-constructor">InvalidCiphertextSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a></code><div class="doc-child-prose">A ciphertext of the wrong length; the length given.</div></li><li id="k-InvalidRandomnessSize"><code><strong class="tok-constructor">InvalidRandomnessSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a></code><div class="doc-child-prose">Encapsulation randomness is 32 bytes; the length given.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Parameters">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parameters</strong></code><span class="doc-sig-links"><a href="#t-Parameters" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

An ML-KEM parameter set.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MlKem768"><code><strong class="tok-constructor">MlKem768</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a></code><div class="doc-child-prose">k = 3, du = 10, dv = 4 (security category 3).</div></li><li id="k-MlKem1024"><code><strong class="tok-constructor">MlKem1024</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a></code><div class="doc-child-prose">k = 4, du = 11, dv = 5 (security category 5).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-mlkem-ciphertext-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-ciphertext-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mlkem-ciphertext-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Ciphertext bytes: 1088 for ML-KEM-768 and 1568 for ML-KEM-1024.

</div>
</article>

<article class="doc-entry" id="v-mlkem-decapsulate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mlkem-decapsulate" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L473" title="View source at line 473">Source</a></span></div>
<div class="doc-body">

Decapsulate (FIPS 203 Algorithm 18): the shared key, or the rejection key J(z || c) when the ciphertext
does not re-encrypt to itself. The choice is made in constant time.

</div>
</article>

<article class="doc-entry" id="v-mlkem-decapsulation-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulation-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a></code><span class="doc-sig-links"><a href="#v-mlkem-decapsulation-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Derive a decapsulation key from a 64-byte seed d || z (FIPS 203 Algorithms 13 and 16).

</div>
</article>

<article class="doc-entry" id="v-mlkem-decapsulation-key-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulation-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mlkem-decapsulation-key-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

The decapsulation key's 64-byte seed, from which it can be rebuilt.

</div>
</article>

<article class="doc-entry" id="v-mlkem-decapsulation-key-parameters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-decapsulation-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-mlkem-decapsulation-key-parameters" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

The decapsulation key's parameter set.

</div>
</article>

<article class="doc-entry" id="v-mlkem-encapsulate-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulate-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-mlkem-encapsulate-with" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L416" title="View source at line 416">Source</a></span></div>
<div class="doc-body">

Encapsulate with explicit 32-byte randomness m (FIPS 203 Algorithm 17): the shared key and the ciphertext.
The randomness must be fresh and secret for each call; Effect.Crypto supplies it from the operating system.

</div>
</article>

<article class="doc-entry" id="v-mlkem-encapsulation-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a></code><span class="doc-sig-links"><a href="#v-mlkem-encapsulation-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Parse and check an encapsulation key: the right length, and every coefficient below q (FIPS 203 section 7.2).

</div>
</article>

<article class="doc-entry" id="v-mlkem-encapsulation-key-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mlkem-encapsulation-key-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

The encapsulation key's bytes.

</div>
</article>

<article class="doc-entry" id="v-mlkem-encapsulation-key-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-DecapsulationKey" title="crypto/ml-kem.DecapsulationKey">DecapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a></code><span class="doc-sig-links"><a href="#v-mlkem-encapsulation-key-of" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

The public encapsulation key of a decapsulation key.

</div>
</article>

<article class="doc-entry" id="v-mlkem-encapsulation-key-parameters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-EncapsulationKey" title="crypto/ml-kem.EncapsulationKey">EncapsulationKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-mlkem-encapsulation-key-parameters" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

The encapsulation key's parameter set.

</div>
</article>

<article class="doc-entry" id="v-mlkem-encapsulation-key-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-encapsulation-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Parameters" title="crypto/ml-kem.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mlkem-encapsulation-key-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Encapsulation-key bytes: 1184 for ML-KEM-768 and 1568 for ML-KEM-1024.

</div>
</article>

<article class="doc-entry" id="v-mlkem-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-kem/#t-Error" title="crypto/ml-kem.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-mlkem-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-mlkem-seed-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-seed-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mlkem-seed-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Decapsulation-key seeds are 64 bytes (d then z).

</div>
</article>

<article class="doc-entry" id="v-mlkem-shared-key-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mlkem-shared-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mlkem-shared-key-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-kem/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Shared keys are 32 bytes.

</div>
</article>
