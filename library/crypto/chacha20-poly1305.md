# crypto/chacha20-poly1305

ChaCha20 and XChaCha20 streams, Poly1305 and the ChaCha20-Poly1305 and XChaCha20-Poly1305 AEADs with vector row kernels.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/chacha20-poly1305</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/chacha20-poly1305/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/chacha20-poly1305">Search module</a><a href="/reference-sources/crypto/chacha20-poly1305.cinch" download="chacha20-poly1305.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [crypto/constant-time](constant-time.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

ChaCha20 and XChaCha20 stream encryption, the Poly1305 one-time authenticator, and the
ChaCha20-Poly1305 and XChaCha20-Poly1305 authenticated ciphers (RFC 8439 and the extended-nonce
construction through HChaCha20).

A ChaCha20 keystream block is the state after twenty rounds plus the initial state, computed in a single
pass as four <4 x i32> SIMD rows via Data.Wide: column rounds are vector quarter rounds and diagonal rounds
rotate rows one, two and three lanes with endian-portable 128-bit rotations. Poly1305 keeps its accumulator
in radix-2^64 limbs (h0, h1, h2 <= 4), multiplies via 64x64->128-bit Data.Wide products, reduces modulo
2^130 - 5 once per block and fully at the end in constant time with no data-dependent branches. Tags are
compared in constant time and nothing is decrypted before the tag verifies. Every returned buffer is fresh.

</details>

<details class="doc-synopsis" open><summary>Synopsis (15 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-ChaChaError">ChaChaError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ChaChaError</strong></code></li><li><a class="syn-name" href="#v-chacha-error-message">chacha-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chacha-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-chacha-key-size">chacha-key-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chacha-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-chacha-nonce-size">chacha-nonce-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chacha-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-chacha20-xor">chacha20-xor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chacha20-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-chacha20poly1305-open">chacha20poly1305-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chacha20poly1305-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-chacha20poly1305-seal">chacha20poly1305-seal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">chacha20poly1305-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hchacha20">hchacha20</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hchacha20</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-poly1305-mac">poly1305-mac</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">poly1305-mac</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-poly1305-tag-size">poly1305-tag-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">poly1305-tag-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-poly1305-verify">poly1305-verify</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">poly1305-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-xchacha-nonce-size">xchacha-nonce-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xchacha-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-xchacha20-xor">xchacha20-xor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xchacha20-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-xchacha20poly1305-open">xchacha20poly1305-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xchacha20poly1305-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-xchacha20poly1305-seal">xchacha20poly1305-seal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xchacha20poly1305-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-ChaChaError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ChaChaError</strong></code><span class="doc-sig-links"><a href="#t-ChaChaError" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

Why a ChaCha20 or Poly1305 operation was refused.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ChaKeySize"><code><strong class="tok-constructor">ChaKeySize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a></code><div class="doc-child-prose">The key is not 32 bytes (its length is given).</div></li><li id="k-ChaNonceSize"><code><strong class="tok-constructor">ChaNonceSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a></code><div class="doc-child-prose">The nonce has the wrong length (its length is given).</div></li><li id="k-ChaTooLarge"><code><strong class="tok-constructor">ChaTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a></code><div class="doc-child-prose">The message would run the 32-bit block counter past its end.</div></li><li id="k-ChaAuthentication"><code><strong class="tok-constructor">ChaAuthentication</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a></code><div class="doc-child-prose">The tag does not authenticate the ciphertext and additional data.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-chacha-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chacha-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-chacha-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

A readable description of an error.

</div>
</article>

<article class="doc-entry" id="v-chacha-key-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chacha-key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-chacha-key-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Key bytes.

</div>
</article>

<article class="doc-entry" id="v-chacha-nonce-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chacha-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-chacha-nonce-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

ChaCha20 and ChaCha20-Poly1305 nonce bytes.

</div>
</article>

<article class="doc-entry" id="v-chacha20-xor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chacha20-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-chacha20-xor" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

XOR a message with the ChaCha20 keystream for a 32-byte key and 12-byte nonce, starting at a block counter.

</div>
</article>

<article class="doc-entry" id="v-chacha20poly1305-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chacha20poly1305-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-chacha20poly1305-open" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L1228" title="View source at line 1228">Source</a></span></div>
<div class="doc-body">

Verify and decrypt a sealed message; nothing is decrypted unless the tag verifies.

</div>
</article>

<article class="doc-entry" id="v-chacha20poly1305-seal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">chacha20poly1305-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-chacha20poly1305-seal" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L1210" title="View source at line 1210">Source</a></span></div>
<div class="doc-body">

Encrypt and authenticate: the ciphertext followed by the sixteen-byte tag.

</div>
</article>

<article class="doc-entry" id="v-hchacha20">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hchacha20</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hchacha20" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L661" title="View source at line 661">Source</a></span></div>
<div class="doc-body">

HChaCha20 of a 32-byte key and the first 16 bytes of a nonce: rows 0 and 3 of the state after twenty
rounds without the final addition, as a 32-byte subkey.

</div>
</article>

<article class="doc-entry" id="v-poly1305-mac">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">poly1305-mac</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-poly1305-mac" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L727" title="View source at line 727">Source</a></span></div>
<div class="doc-body">

The Poly1305 tag of a message under a 32-byte one-time key.

</div>
</article>

<article class="doc-entry" id="v-poly1305-tag-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">poly1305-tag-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-poly1305-tag-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Poly1305 tag bytes.

</div>
</article>

<article class="doc-entry" id="v-poly1305-verify">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">poly1305-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-poly1305-verify" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L733" title="View source at line 733">Source</a></span></div>
<div class="doc-body">

Whether a tag authenticates a message under a one-time key, compared in constant time.

</div>
</article>

<article class="doc-entry" id="v-xchacha-nonce-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xchacha-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-xchacha-nonce-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

XChaCha20 and XChaCha20-Poly1305 nonce bytes.

</div>
</article>

<article class="doc-entry" id="v-xchacha20-xor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xchacha20-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-xchacha20-xor" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L709" title="View source at line 709">Source</a></span></div>
<div class="doc-body">

XOR with the XChaCha20 keystream of a 32-byte key and 24-byte nonce: ChaCha20 under the HChaCha20 subkey of
the first sixteen nonce bytes, with four zero bytes and the last eight nonce bytes as its nonce.

</div>
</article>

<article class="doc-entry" id="v-xchacha20poly1305-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xchacha20poly1305-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-xchacha20poly1305-open" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L1253" title="View source at line 1253">Source</a></span></div>
<div class="doc-body">

XChaCha20-Poly1305 opening with a 24-byte nonce.

</div>
</article>

<article class="doc-entry" id="v-xchacha20poly1305-seal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xchacha20poly1305-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/chacha20-poly1305/#t-ChaChaError" title="crypto/chacha20-poly1305.ChaChaError">ChaChaError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-xchacha20poly1305-seal" title="Permalink">#</a><a href="/packages/stdlib/crypto/chacha20-poly1305/source/#L1246" title="View source at line 1246">Source</a></span></div>
<div class="doc-body">

XChaCha20-Poly1305 sealing with a 24-byte nonce.

</div>
</article>
