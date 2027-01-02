# crypto/ml-dsa

FIPS 204 ML-DSA-44, ML-DSA-65, and ML-DSA-87 post-quantum digital signatures: deterministic and hedged signing, verification, and key/signature codecs.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/ml-dsa</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/ml-dsa/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/ml-dsa">Search module</a><a href="/reference-sources/crypto/ml-dsa.cinch" download="ml-dsa.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [crypto/constant-time](constant-time.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [prim/wide](../prim/wide.md), [text/sha3](../text/sha3.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

ML-DSA (FIPS 204), the module-lattice digital signature algorithm, with the ML-DSA-44, ML-DSA-65, and ML-DSA-87 parameter sets.
Key pairs are derived deterministically from a 32-byte seed or loaded from
encoded FIPS 204 private and public key bytes. Signing supports both
deterministic mode and hedged mode with 32 bytes of caller-supplied
randomness, using the pure ML-DSA domain framing (0x00 || len(ctx) || ctx || M)
with context strings up to 255 bytes. Polynomial vectors and matrices live in
flat contiguous `Bytes` buffers (`k * 1024`, `l * 1024`, and `k * l * 1024`
bytes of little-endian 32-bit coefficients reduced modulo q = 8380417, zero
linked-list allocations), accelerated by multi-versioned SIMD NTT/pointwise
kernels (AVX-512F / AVX2 / SSE2 / AArch64 512-bit SME2 / NEON) and 8-way/4-way
SIMD SHAKE128/SHAKE256 sampling.

</details>

<details class="doc-synopsis"><summary>Synopsis (20 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Parameters">Parameters</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parameters</strong></code></li><li><a class="syn-name" href="#t-PrivateKey">PrivateKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PrivateKey</strong></code></li><li><a class="syn-name" href="#t-PublicKey">PublicKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PublicKey</strong></code></li><li><a class="syn-name" href="#v-mldsa-error-message">mldsa-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-mldsa-key-from-seed">mldsa-key-from-seed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-key-from-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-mldsa-private-key">mldsa-private-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-mldsa-private-key-bytes">mldsa-private-key-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mldsa-private-key-parameters">mldsa-private-key-parameters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-mldsa-private-key-size">mldsa-private-key-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mldsa-public-key">mldsa-public-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a></code></li><li><a class="syn-name" href="#v-mldsa-public-key-bytes">mldsa-public-key-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mldsa-public-key-of">mldsa-public-key-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a></code></li><li><a class="syn-name" href="#v-mldsa-public-key-parameters">mldsa-public-key-parameters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a></code></li><li><a class="syn-name" href="#v-mldsa-public-key-size">mldsa-public-key-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mldsa-seed-size">mldsa-seed-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-seed-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mldsa-sign-deterministic">mldsa-sign-deterministic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-sign-deterministic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mldsa-sign-with">mldsa-sign-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-sign-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mldsa-signature-size">mldsa-signature-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-signature-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mldsa-verify">mldsa-verify</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mldsa-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">

A rejected ML-DSA input or signing failure.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidSeedSize"><code><strong class="tok-constructor">InvalidSeedSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a></code><div class="doc-child-prose">Key-generation seeds must be 32 bytes; carries the supplied length.</div></li><li id="k-InvalidPublicKey"><code><strong class="tok-constructor">InvalidPublicKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a></code><div class="doc-child-prose">A public key of the wrong length.</div></li><li id="k-InvalidPrivateKey"><code><strong class="tok-constructor">InvalidPrivateKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a></code><div class="doc-child-prose">A private key of the wrong length or with invalid or inconsistent components.</div></li><li id="k-InvalidSignature"><code><strong class="tok-constructor">InvalidSignature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a></code><div class="doc-child-prose">A signature of the wrong length or with malformed hint encoding.</div></li><li id="k-InvalidRandomnessSize"><code><strong class="tok-constructor">InvalidRandomnessSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a></code><div class="doc-child-prose">Signing randomness must be 32 bytes; carries the supplied length.</div></li><li id="k-ContextTooLong"><code><strong class="tok-constructor">ContextTooLong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a></code><div class="doc-child-prose">The pure ML-DSA context string exceeds 255 bytes; carries the supplied length.</div></li><li id="k-SigningFailed"><code><strong class="tok-constructor">SigningFailed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a></code><div class="doc-child-prose">Rejection sampling exhausted the 16-bit mask counter space.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Parameters">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Parameters</strong></code><span class="doc-sig-links"><a href="#t-Parameters" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

An ML-DSA parameter set from FIPS 204 Table 1.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MlDsa44"><code><strong class="tok-constructor">MlDsa44</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a></code><div class="doc-child-prose">k = 4, l = 4, eta = 2, tau = 39, beta = 78, omega = 80 (NIST security category 2).</div></li><li id="k-MlDsa65"><code><strong class="tok-constructor">MlDsa65</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a></code><div class="doc-child-prose">k = 6, l = 5, eta = 4, tau = 49, beta = 196, omega = 55 (NIST security category 3).</div></li><li id="k-MlDsa87"><code><strong class="tok-constructor">MlDsa87</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a></code><div class="doc-child-prose">k = 8, l = 7, eta = 2, tau = 60, beta = 120, omega = 75 (NIST security category 5).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PrivateKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PrivateKey</strong></code><span class="doc-sig-links"><a href="#t-PrivateKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

An ML-DSA private key: encoded sk bytes, 32-byte K, contiguous s1-hat [l*1024 B], s2-hat [k*1024 B], t0-hat [k*1024 B], and pk.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PrivateKey"><code><strong class="tok-constructor">PrivateKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PublicKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PublicKey</strong></code><span class="doc-sig-links"><a href="#t-PublicKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

An ML-DSA public key: parameters, encoded bytes, contiguous NTT(t1 * 2^13) [k*1024 B], contiguous A-hat [k*l*1024 B], and tr.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PublicKey"><code><strong class="tok-constructor">PublicKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-mldsa-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-mldsa-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Render an ML-DSA error as a diagnostic message.

</div>
</article>

<article class="doc-entry" id="v-mldsa-key-from-seed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-key-from-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-mldsa-key-from-seed" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Derive an ML-DSA key pair from a 32-byte seed xi (FIPS 204 Algorithm 6).

</div>
</article>

<article class="doc-entry" id="v-mldsa-private-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-mldsa-private-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

Parse and validate an encoded ML-DSA private key (FIPS 204 skDecode), checking secret bounds and public-key consistency.

</div>
</article>

<article class="doc-entry" id="v-mldsa-private-key-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mldsa-private-key-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Return a fresh copy of an ML-DSA private key's encoded bytes.

</div>
</article>

<article class="doc-entry" id="v-mldsa-private-key-parameters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-mldsa-private-key-parameters" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Return the parameter set of an ML-DSA private key.

</div>
</article>

<article class="doc-entry" id="v-mldsa-private-key-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-private-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mldsa-private-key-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Encoded private key size in bytes: 2560 for ML-DSA-44, 4032 for ML-DSA-65, 4896 for ML-DSA-87.

</div>
</article>

<article class="doc-entry" id="v-mldsa-public-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a></code><span class="doc-sig-links"><a href="#v-mldsa-public-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Parse and validate an encoded ML-DSA public key (FIPS 204 pkDecode).

</div>
</article>

<article class="doc-entry" id="v-mldsa-public-key-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mldsa-public-key-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Return a fresh copy of an ML-DSA public key's encoded bytes.

</div>
</article>

<article class="doc-entry" id="v-mldsa-public-key-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a></code><span class="doc-sig-links"><a href="#v-mldsa-public-key-of" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Return the public key corresponding to an ML-DSA private key.

</div>
</article>

<article class="doc-entry" id="v-mldsa-public-key-parameters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-parameters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a></code><span class="doc-sig-links"><a href="#v-mldsa-public-key-parameters" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Return the parameter set of an ML-DSA public key.

</div>
</article>

<article class="doc-entry" id="v-mldsa-public-key-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-public-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mldsa-public-key-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Encoded public key size in bytes: 1312 for ML-DSA-44, 1952 for ML-DSA-65, 2592 for ML-DSA-87.

</div>
</article>

<article class="doc-entry" id="v-mldsa-seed-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-seed-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mldsa-seed-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

Key-generation seed size in bytes (32).

</div>
</article>

<article class="doc-entry" id="v-mldsa-sign-deterministic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-sign-deterministic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mldsa-sign-deterministic" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L305" title="View source at line 305">Source</a></span></div>
<div class="doc-body">

Produce a deterministic pure ML-DSA signature (FIPS 204 Algorithms 2 and 7 with rnd = 0^32).

</div>
</article>

<article class="doc-entry" id="v-mldsa-sign-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-sign-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PrivateKey" title="crypto/ml-dsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Error" title="crypto/ml-dsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-mldsa-sign-with" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Produce a pure ML-DSA signature using 32 bytes of explicit randomness (FIPS 204 Algorithms 2 and 7).

</div>
</article>

<article class="doc-entry" id="v-mldsa-signature-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-signature-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-Parameters" title="crypto/ml-dsa.Parameters">Parameters</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mldsa-signature-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Encoded signature size in bytes: 2420 for ML-DSA-44, 3309 for ML-DSA-65, 4627 for ML-DSA-87.

</div>
</article>

<article class="doc-entry" id="v-mldsa-verify">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mldsa-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ml-dsa/#t-PublicKey" title="crypto/ml-dsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-mldsa-verify" title="Permalink">#</a><a href="/packages/stdlib/crypto/ml-dsa/source/#L384" title="View source at line 384">Source</a></span></div>
<div class="doc-body">

Verify a pure ML-DSA signature over msg and ctx (FIPS 204 Algorithms 3 and 8).

</div>
</article>
