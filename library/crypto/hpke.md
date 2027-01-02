# crypto/hpke

Hybrid public key encryption (RFC 9180) over DHKEM X25519 and P-256, HKDF and AES-GCM or ChaCha20-Poly1305, in all four modes.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/hpke</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/hpke/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/hpke">Search module</a><a href="/reference-sources/crypto/hpke.cinch" download="hpke.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/bits](../algebra/bits.md), [crypto/aes](aes.md), [crypto/chacha20-poly1305](chacha20-poly1305.md), [crypto/cipher](cipher.md), [crypto/hmac](hmac.md), [crypto/kdf](kdf.md), [crypto/ml-kem](ml-kem.md), [crypto/p256](p256.md), [crypto/p384](p384.md), [crypto/x25519](x25519.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/sequencing](../effect/sequencing.md), [text/sha3](../text/sha3.md), [text/sha512](../text/sha512.md).

<details class="doc-notes"><summary>Module notes</summary>

Hybrid public key encryption (RFC 9180 / draft-ietf-hpke-pq / X-Wing): a key encapsulation, a key schedule and an AEAD combined into
contexts that seal or open a sequence of messages and export secrets.

Suites combine DHKEM(X25519, HKDF-SHA256), DHKEM(P-256, HKDF-SHA256), DHKEM(P-384, HKDF-SHA384),
ML-KEM-768 (0x0041), ML-KEM-1024 (0x0042), or X-Wing MLKEM768-X25519 (0x647a); HKDF-SHA256,
HKDF-SHA384 or HKDF-SHA512; and AES-128-GCM, AES-256-GCM, ChaCha20-Poly1305 or export-only.
All four modes are supported for DHKEMs (base, PSK, auth, auth-PSK), and base/PSK modes are
supported for post-quantum ML-KEM and X-Wing KEMs. Key pairs derive deterministically from input
keying material, and the sender's ephemeral key is an explicit argument (Effect.Crypto supplies
fresh ones), so every operation here is pure and repeatable.

A context is an immutable value: sealing or opening returns the next context with the sequence number
advanced, so a retained context can never reuse a nonce by accident. Opening never releases plaintext
before the AEAD tag verifies.

</details>

<details class="doc-synopsis"><summary>Synopsis (32 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Aead">Aead</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Aead</strong></code></li><li><a class="syn-name" href="#t-Context">Context</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Context</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Kdf">Kdf</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kdf</strong></code></li><li><a class="syn-name" href="#t-Kem">Kem</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kem</strong></code></li><li><a class="syn-name" href="#t-PrivateKey">PrivateKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PrivateKey</strong></code></li><li><a class="syn-name" href="#t-PublicKey">PublicKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PublicKey</strong></code></li><li><a class="syn-name" href="#t-Suite">Suite</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Suite</strong></code></li><li><a class="syn-name" href="#v-aead-id">aead-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">aead-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-derive-key-pair">derive-key-pair</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">derive-key-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-enc-size">enc-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">enc-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-hpke-export">hpke-export</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hpke-export</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hpke-public-key-of">hpke-public-key-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hpke-public-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a></code></li><li><a class="syn-name" href="#v-kdf-id">kdf-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kdf-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-kem-id">kem-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kem-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-key-kem">key-kem</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key-kem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code></li><li><a class="syn-name" href="#v-open">open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a>)</code></li><li><a class="syn-name" href="#v-open-once">open-once</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">open-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-private-key">private-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-private-key-bytes">private-key-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-public-key">public-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a></code></li><li><a class="syn-name" href="#v-public-key-bytes">public-key-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">public-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-seal">seal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a>)</code></li><li><a class="syn-name" href="#v-seal-once">seal-once</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seal-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-sequence">sequence</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-setup-recipient">setup-recipient</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setup-recipient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a></code></li><li><a class="syn-name" href="#v-setup-sender">setup-sender</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">setup-sender</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a>)</code></li><li><a class="syn-name" href="#v-suite">suite</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a></code></li><li><a class="syn-name" href="#v-suite-aead">suite-aead</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">suite-aead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a></code></li><li><a class="syn-name" href="#v-suite-kdf">suite-kdf</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">suite-kdf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a></code></li><li><a class="syn-name" href="#v-suite-kem">suite-kem</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">suite-kem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Aead">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Aead</strong></code><span class="doc-sig-links"><a href="#t-Aead" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

An authenticated cipher.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Aes128Gcm"><code><strong class="tok-constructor">Aes128Gcm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a></code><div class="doc-child-prose">AES-128-GCM, identifier 1.</div></li><li id="k-Aes256Gcm"><code><strong class="tok-constructor">Aes256Gcm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a></code><div class="doc-child-prose">AES-256-GCM, identifier 2.</div></li><li id="k-ChaCha20Poly1305"><code><strong class="tok-constructor">ChaCha20Poly1305</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a></code><div class="doc-child-prose">ChaCha20-Poly1305, identifier 3.</div></li><li id="k-ExportOnly"><code><strong class="tok-constructor">ExportOnly</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a></code><div class="doc-child-prose">No cipher: contexts only export secrets, identifier 0xFFFF.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Context">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Context</strong></code><span class="doc-sig-links"><a href="#t-Context" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

A context: suite, AEAD key, base nonce, exporter secret and the next sequence number.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Context"><code><strong class="tok-constructor">Context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Why an HPKE operation failed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidKey"><code><strong class="tok-constructor">InvalidKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">A key's encoding is invalid for its KEM.</div></li><li id="k-InvalidEncapsulation"><code><strong class="tok-constructor">InvalidEncapsulation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">The encapsulated key is invalid, or the Diffie-Hellman result is degenerate.</div></li><li id="k-DerivationFailed"><code><strong class="tok-constructor">DerivationFailed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">Key derivation found no valid key (P-256/P-384 after 256 candidates) or the KDF refused a length.</div></li><li id="k-InconsistentPsk"><code><strong class="tok-constructor">InconsistentPsk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">A pre-shared key was given without an identifier, or the other way round.</div></li><li id="k-ExportOnlyAead"><code><strong class="tok-constructor">ExportOnlyAead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">The suite's AEAD is export-only, so it cannot seal or open.</div></li><li id="k-OpenFailed"><code><strong class="tok-constructor">OpenFailed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">The ciphertext or its additional data does not authenticate.</div></li><li id="k-MessageLimit"><code><strong class="tok-constructor">MessageLimit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">The context's sequence number is exhausted.</div></li><li id="k-ExportTooLong"><code><strong class="tok-constructor">ExportTooLong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">The requested export is longer than 255 hash outputs.</div></li><li id="k-KeyMismatch"><code><strong class="tok-constructor">KeyMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a></code><div class="doc-child-prose">A key belongs to a different KEM than the suite's, or Auth mode was requested on a non-Auth KEM.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Kdf">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kdf</strong></code><span class="doc-sig-links"><a href="#t-Kdf" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

A key derivation function.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-HkdfSha256"><code><strong class="tok-constructor">HkdfSha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a></code><div class="doc-child-prose">HKDF-SHA256, identifier 1.</div></li><li id="k-HkdfSha384"><code><strong class="tok-constructor">HkdfSha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a></code><div class="doc-child-prose">HKDF-SHA384, identifier 2.</div></li><li id="k-HkdfSha512"><code><strong class="tok-constructor">HkdfSha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a></code><div class="doc-child-prose">HKDF-SHA512, identifier 3.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Kem">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Kem</strong></code><span class="doc-sig-links"><a href="#t-Kem" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

A key encapsulation mechanism.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DhkemX25519"><code><strong class="tok-constructor">DhkemX25519</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><div class="doc-child-prose">DHKEM(X25519, HKDF-SHA256), identifier 0x0020.</div></li><li id="k-DhkemP256"><code><strong class="tok-constructor">DhkemP256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><div class="doc-child-prose">DHKEM(P-256, HKDF-SHA256), identifier 0x0010.</div></li><li id="k-DhkemP384"><code><strong class="tok-constructor">DhkemP384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><div class="doc-child-prose">DHKEM(P-384, HKDF-SHA384), identifier 0x0011 (RFC 9180).</div></li><li id="k-MlKem768"><code><strong class="tok-constructor">MlKem768</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><div class="doc-child-prose">Pure ML-KEM-768, identifier 0x0041 (draft-ietf-hpke-pq).</div></li><li id="k-MlKem1024"><code><strong class="tok-constructor">MlKem1024</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><div class="doc-child-prose">Pure ML-KEM-1024, identifier 0x0042 (draft-ietf-hpke-pq).</div></li><li id="k-MlKem768X25519"><code><strong class="tok-constructor">MlKem768X25519</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><div class="doc-child-prose">X-Wing hybrid ML-KEM-768 + X25519, identifier 0x647a (draft-connolly-cfrg-xwing-kem).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PrivateKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PrivateKey</strong></code><span class="doc-sig-links"><a href="#t-PrivateKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

A private key: its KEM and serialized form (32B for X25519/P-256/X-Wing, 48B for P-384, 64B seed for ML-KEM).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PrivateKey"><code><strong class="tok-constructor">PrivateKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a></code><div class="doc-child-prose">KEM and serialized key.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PublicKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PublicKey</strong></code><span class="doc-sig-links"><a href="#t-PublicKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

A public key: its KEM and serialized form.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PublicKey"><code><strong class="tok-constructor">PublicKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a></code><div class="doc-child-prose">KEM and serialized key.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Suite">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Suite</strong></code><span class="doc-sig-links"><a href="#t-Suite" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

A cipher suite.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Suite"><code><strong class="tok-constructor">Suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a></code><div class="doc-child-prose">KEM, KDF and AEAD.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-aead-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">aead-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-aead-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L194" title="View source at line 194">Source</a></span></div>
<div class="doc-body">

The AEAD identifier.

</div>
</article>

<article class="doc-entry" id="v-derive-key-pair">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">derive-key-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-derive-key-pair" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Derive a key pair from input keying material (DeriveKeyPair):
X25519 expands 32B via HKDF-SHA256; P-256/P-384 try up to 256 candidates;
ML-KEM-768/1024 use a 64B seed directly or derive 64B via SHAKE256;
X-Wing uses a 32B seed directly or derives 32B via SHAKE256.

</div>
</article>

<article class="doc-entry" id="v-enc-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">enc-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-enc-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L202" title="View source at line 202">Source</a></span></div>
<div class="doc-body">

The encapsulated key (ciphertext) size in bytes.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

A readable description of an error.

</div>
</article>

<article class="doc-entry" id="v-hpke-export">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hpke-export</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hpke-export" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L762" title="View source at line 762">Source</a></span></div>
<div class="doc-body">

Export a secret of a length for an exporter context (at most 255 hash outputs).

</div>
</article>

<article class="doc-entry" id="v-hpke-public-key-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hpke-public-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a></code><span class="doc-sig-links"><a href="#v-hpke-public-key-of" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L453" title="View source at line 453">Source</a></span></div>
<div class="doc-body">

The public key of a private key.

</div>
</article>

<article class="doc-entry" id="v-kdf-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kdf-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-kdf-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

The KDF identifier.

</div>
</article>

<article class="doc-entry" id="v-kem-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kem-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-kem-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

The KEM identifier.

</div>
</article>

<article class="doc-entry" id="v-key-kem">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key-kem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><span class="doc-sig-links"><a href="#v-key-kem" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L488" title="View source at line 488">Source</a></span></div>
<div class="doc-body">

The KEM a private key belongs to.

</div>
</article>

<article class="doc-entry" id="v-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a>)</code><span class="doc-sig-links"><a href="#v-open" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L735" title="View source at line 735">Source</a></span></div>
<div class="doc-body">

Open the next message: the plaintext and the context for the message after it.

</div>
</article>

<article class="doc-entry" id="v-open-once">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">open-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-open-once" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L782" title="View source at line 782">Source</a></span></div>
<div class="doc-body">

Single-shot opening: set up a recipient context and open one message.

</div>
</article>

<article class="doc-entry" id="v-private-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-private-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L426" title="View source at line 426">Source</a></span></div>
<div class="doc-body">

A private key from its serialized form.

</div>
</article>

<article class="doc-entry" id="v-private-key-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-private-key-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

The serialized private key.

</div>
</article>

<article class="doc-entry" id="v-public-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a></code><span class="doc-sig-links"><a href="#v-public-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L437" title="View source at line 437">Source</a></span></div>
<div class="doc-body">

A public key from its serialized form (P-256/P-384 keys must be uncompressed).

</div>
</article>

<article class="doc-entry" id="v-public-key-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">public-key-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-public-key-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L484" title="View source at line 484">Source</a></span></div>
<div class="doc-body">

The serialized public key.

</div>
</article>

<article class="doc-entry" id="v-seal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a>)</code><span class="doc-sig-links"><a href="#v-seal" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L726" title="View source at line 726">Source</a></span></div>
<div class="doc-body">

Seal the next message: the ciphertext (with tag) and the context for the message after it.

</div>
</article>

<article class="doc-entry" id="v-seal-once">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seal-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-seal-once" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L769" title="View source at line 769">Source</a></span></div>
<div class="doc-body">

Single-shot sealing: set up a sender context and seal one message; the encapsulated key and ciphertext.

</div>
</article>

<article class="doc-entry" id="v-sequence">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-sequence" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L693" title="View source at line 693">Source</a></span></div>
<div class="doc-body">

The sequence number of the next message.

</div>
</article>

<article class="doc-entry" id="v-setup-recipient">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setup-recipient</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a></code><span class="doc-sig-links"><a href="#v-setup-recipient" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L653" title="View source at line 653">Source</a></span></div>
<div class="doc-body">

Set up a recipient context from the encapsulated key; a sender public key selects an authenticated mode and
a (key, identifier) pair a PSK mode.

</div>
</article>

<article class="doc-entry" id="v-setup-sender">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">setup-sender</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PublicKey" title="crypto/hpke.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-PrivateKey" title="crypto/hpke.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Error" title="crypto/hpke.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Context" title="crypto/hpke.Context">Context</a>)</code><span class="doc-sig-links"><a href="#v-setup-sender" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L635" title="View source at line 635">Source</a></span></div>
<div class="doc-body">

Set up a sender context to a recipient's public key with an ephemeral private key; a sender key selects an
authenticated mode and a (key, identifier) pair a PSK mode. Returns the encapsulated key and the context.

</div>
</article>

<article class="doc-entry" id="v-suite">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a></code><span class="doc-sig-links"><a href="#v-suite" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Combine algorithms into a suite.

</div>
</article>

<article class="doc-entry" id="v-suite-aead">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">suite-aead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Aead" title="crypto/hpke.Aead">Aead</a></code><span class="doc-sig-links"><a href="#v-suite-aead" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

The suite's AEAD.

</div>
</article>

<article class="doc-entry" id="v-suite-kdf">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">suite-kdf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kdf" title="crypto/hpke.Kdf">Kdf</a></code><span class="doc-sig-links"><a href="#v-suite-kdf" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

The suite's KDF.

</div>
</article>

<article class="doc-entry" id="v-suite-kem">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">suite-kem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Suite" title="crypto/hpke.Suite">Suite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hpke/#t-Kem" title="crypto/hpke.Kem">Kem</a></code><span class="doc-sig-links"><a href="#v-suite-kem" title="Permalink">#</a><a href="/packages/stdlib/crypto/hpke/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

The suite's KEM.

</div>
</article>
