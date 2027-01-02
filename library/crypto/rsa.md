# crypto/rsa

RSA PKCS#1 v1.5 and PSS signing/verification, OAEP and PKCS#1 v1.5 encryption/decryption, PKCS#1 DER key codecs and seeded key generation.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/rsa</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/rsa/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/rsa">Search module</a><a href="/reference-sources/crypto/rsa.cinch" download="rsa.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [crypto/constant-time](constant-time.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/sequencing](../effect/sequencing.md), [text/asn1](../text/asn1.md), [text/md5](../text/md5.md), [text/sha1](../text/sha1.md), [text/sha256](../text/sha256.md), [text/sha512](../text/sha512.md).

<details class="doc-notes"><summary>Module notes</summary>

RSA public-key cryptography (RFC 8017): PKCS#1 v1.5 and RSASSA-PSS signatures,
RSAES-OAEP and RSAES-PKCS1-v1_5 encryption, PKCS#1 DER key serialization, key
validation and deterministic seeded key generation.

Private-key modular exponentiation uses Chinese Remainder Theorem (CRT)
recombination with a public-exponent consistency check against faults. Padding
checks in decryption and signature verification use constant-time comparisons
from Crypto.ConstantTime; underlying arbitrary-precision arithmetic uses Data.Nat
and is not constant-time in operand values.

</details>

<details class="doc-synopsis"><summary>Synopsis (44 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Hash">Hash</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Hash</strong></code></li><li><a class="syn-name" href="#t-PrivateKey">PrivateKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PrivateKey</strong></code></li><li><a class="syn-name" href="#t-PssSaltLength">PssSaltLength</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PssSaltLength</strong></code></li><li><a class="syn-name" href="#t-PublicKey">PublicKey</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PublicKey</strong></code></li><li><a class="syn-name" href="#v-decrypt-oaep">decrypt-oaep</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-oaep</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decrypt-oaep-mgf">decrypt-oaep-mgf</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-oaep-mgf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decrypt-pkcs1v15">decrypt-pkcs1v15</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-pkcs1v15</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decrypt-pkcs1v15-session-key">decrypt-pkcs1v15-session-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-pkcs1v15-session-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encrypt-oaep-mgf">encrypt-oaep-mgf</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-oaep-mgf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encrypt-oaep-with-seed">encrypt-oaep-with-seed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-oaep-with-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encrypt-pkcs1v15-from-seed">encrypt-pkcs1v15-from-seed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-pkcs1v15-from-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encrypt-pkcs1v15-with-pad">encrypt-pkcs1v15-with-pad</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-pkcs1v15-with-pad</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-generate-key-from-seed">generate-key-from-seed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">generate-key-from-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-hash-size">hash-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hash-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-hash-sum">hash-sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hash-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-i2osp">i2osp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">i2osp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-key-bits">key-bits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-key-size">key-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-marshal-pkcs1-private-key">marshal-pkcs1-private-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-pkcs1-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-marshal-pkcs1-public-key">marshal-pkcs1-public-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-pkcs1-public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-os2ip">os2ip</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">os2ip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-parse-pkcs1-private-key">parse-pkcs1-private-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-pkcs1-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-parse-pkcs1-public-key">parse-pkcs1-public-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-pkcs1-public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a></code></li><li><a class="syn-name" href="#v-private-d">private-d</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-d</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-private-dp">private-dp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-dp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-private-dq">private-dq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-dq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-private-key">private-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-private-key-equal">private-key-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-key-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-private-p">private-p</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-p</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-private-q">private-q</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-q</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-private-qinv">private-qinv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">private-qinv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-public-e">public-e</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">public-e</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-public-key">public-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a></code></li><li><a class="syn-name" href="#v-public-key-equal">public-key-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">public-key-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-public-n">public-n</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">public-n</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-rsa-public-key-of">rsa-public-key-of</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rsa-public-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a></code></li><li><a class="syn-name" href="#v-sign-pkcs1v15">sign-pkcs1v15</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sign-pkcs1v15</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-sign-pss">sign-pss</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sign-pss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PssSaltLength" title="crypto/rsa.PssSaltLength">PssSaltLength</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-sign-pss-deterministic">sign-pss-deterministic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sign-pss-deterministic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-validate-private-key">validate-private-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-verify-pkcs1v15">verify-pkcs1v15</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">verify-pkcs1v15</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-verify-pss">verify-pss</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">verify-pss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PssSaltLength" title="crypto/rsa.PssSaltLength">PssSaltLength</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Errors produced by RSA key handling, encoding, signing, verification and encryption.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MessageTooLong"><code><strong class="tok-constructor">MessageTooLong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">The message or digest is too long for the modulus size and padding overhead.</div></li><li id="k-DecryptionError"><code><strong class="tok-constructor">DecryptionError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">Ciphertext decryption or padding validation failed.</div></li><li id="k-VerificationError"><code><strong class="tok-constructor">VerificationError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">Signature verification failed.</div></li><li id="k-InvalidPublicKey"><code><strong class="tok-constructor">InvalidPublicKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">Public key modulus or exponent is outside valid RSA bounds.</div></li><li id="k-InvalidPrivateKey"><code><strong class="tok-constructor">InvalidPrivateKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">Private key components fail structural or mathematical invariants.</div></li><li id="k-InvalidDigestLength"><code><strong class="tok-constructor">InvalidDigestLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">The supplied digest length does not match the selected hash algorithm.</div></li><li id="k-UnsupportedHash"><code><strong class="tok-constructor">UnsupportedHash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">The selected hash algorithm cannot be used with this operation.</div></li><li id="k-InvalidParameter"><code><strong class="tok-constructor">InvalidParameter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">A key size, salt length, seed or padding parameter is invalid.</div></li><li id="k-InvalidEncoding"><code><strong class="tok-constructor">InvalidEncoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a></code><div class="doc-child-prose">PKCS#1 DER parsing failed or contained malformed fields.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Hash">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Hash</strong></code><span class="doc-sig-links"><a href="#t-Hash" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

Hash algorithm used by RSA signature and OAEP padding schemes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NoHash"><code><strong class="tok-constructor">NoHash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">No DigestInfo prefix; signs or verifies raw pre-encoded digest bytes in PKCS#1 v1.5 only.</div></li><li id="k-Md5"><code><strong class="tok-constructor">Md5</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">MD5 (16-byte digest; legacy interoperability only).</div></li><li id="k-Sha1"><code><strong class="tok-constructor">Sha1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">SHA-1 (20-byte digest; legacy interoperability only).</div></li><li id="k-Sha224"><code><strong class="tok-constructor">Sha224</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">SHA-224 (28-byte digest).</div></li><li id="k-Sha256"><code><strong class="tok-constructor">Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">SHA-256 (32-byte digest).</div></li><li id="k-Sha384"><code><strong class="tok-constructor">Sha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">SHA-384 (48-byte digest).</div></li><li id="k-Sha512"><code><strong class="tok-constructor">Sha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">SHA-512 (64-byte digest).</div></li><li id="k-Sha512t224"><code><strong class="tok-constructor">Sha512t224</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">SHA-512/224 (28-byte digest).</div></li><li id="k-Sha512t256"><code><strong class="tok-constructor">Sha512t256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a></code><div class="doc-child-prose">SHA-512/256 (32-byte digest).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PrivateKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PrivateKey</strong></code><span class="doc-sig-links"><a href="#t-PrivateKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

A validated two-prime RSA private key with precomputed CRT values.

</div>
</article>

<article class="doc-entry" id="t-PssSaltLength">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PssSaltLength</strong></code><span class="doc-sig-links"><a href="#t-PssSaltLength" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Salt length policy for RSASSA-PSS signing and verification.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SaltAuto"><code><strong class="tok-constructor">SaltAuto</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PssSaltLength" title="crypto/rsa.PssSaltLength">PssSaltLength</a></code><div class="doc-child-prose">For signing, use the largest salt that fits; for verification, detect the salt length from the padding.</div></li><li id="k-SaltEqualsHash"><code><strong class="tok-constructor">SaltEqualsHash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PssSaltLength" title="crypto/rsa.PssSaltLength">PssSaltLength</a></code><div class="doc-child-prose">Use a salt length equal to the hash digest length.</div></li><li id="k-SaltExact"><code><strong class="tok-constructor">SaltExact</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PssSaltLength" title="crypto/rsa.PssSaltLength">PssSaltLength</a></code><div class="doc-child-prose">Use an explicit fixed salt length in bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PublicKey">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PublicKey</strong></code><span class="doc-sig-links"><a href="#t-PublicKey" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

A validated RSA public key holding modulus n and public exponent e.

</div>
</article>

# Values

<article class="doc-entry" id="v-decrypt-oaep">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-oaep</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decrypt-oaep" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L959" title="View source at line 959">Source</a></span></div>
<div class="doc-body">

Decrypt an RSAES-OAEP ciphertext using the same hash for the label and MGF1, with constant-time padding checks.

</div>
</article>

<article class="doc-entry" id="v-decrypt-oaep-mgf">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-oaep-mgf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decrypt-oaep-mgf" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L963" title="View source at line 963">Source</a></span></div>
<div class="doc-body">

Decrypt an RSAES-OAEP ciphertext with separate label and MGF1 hashes and constant-time padding validation.

</div>
</article>

<article class="doc-entry" id="v-decrypt-pkcs1v15">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-pkcs1v15</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decrypt-pkcs1v15" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L1063" title="View source at line 1063">Source</a></span></div>
<div class="doc-body">

Decrypt an RSAES-PKCS1-v1_5 ciphertext with constant-time padding validation.

</div>
</article>

<article class="doc-entry" id="v-decrypt-pkcs1v15-session-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-pkcs1v15-session-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decrypt-pkcs1v15-session-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L1078" title="View source at line 1078">Source</a></span></div>
<div class="doc-body">

Decrypt an RSAES-PKCS1-v1_5 session key of fixed length, returning fallback if padding or length is invalid.

</div>
</article>

<article class="doc-entry" id="v-encrypt-oaep-mgf">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-oaep-mgf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encrypt-oaep-mgf" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L930" title="View source at line 930">Source</a></span></div>
<div class="doc-body">

Encrypt a message with RSAES-OAEP using separate label and MGF1 hashes, and explicit seed bytes.

</div>
</article>

<article class="doc-entry" id="v-encrypt-oaep-with-seed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-oaep-with-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encrypt-oaep-with-seed" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L926" title="View source at line 926">Source</a></span></div>
<div class="doc-body">

Encrypt a message with RSAES-OAEP using the same hash for the label and MGF1, and explicit seed bytes.

</div>
</article>

<article class="doc-entry" id="v-encrypt-pkcs1v15-from-seed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-pkcs1v15-from-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encrypt-pkcs1v15-from-seed" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L1044" title="View source at line 1044">Source</a></span></div>
<div class="doc-body">

Encrypt a message with RSAES-PKCS1-v1_5, deriving non-zero padding bytes deterministically from seed.

</div>
</article>

<article class="doc-entry" id="v-encrypt-pkcs1v15-with-pad">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-pkcs1v15-with-pad</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encrypt-pkcs1v15-with-pad" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L1025" title="View source at line 1025">Source</a></span></div>
<div class="doc-body">

Encrypt a message with RSAES-PKCS1-v1_5 using explicit non-zero padding bytes of length k - len(msg) - 3.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

Render an RSA error as a human-readable message.

</div>
</article>

<article class="doc-entry" id="v-generate-key-from-seed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">generate-key-from-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-generate-key-from-seed" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L1202" title="View source at line 1202">Source</a></span></div>
<div class="doc-body">

Generate a validated two-prime RSA private key of the requested bit size (64..8192) deterministically from seed.

</div>
</article>

<article class="doc-entry" id="v-hash-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hash-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-hash-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

Output digest length in bytes for an RSA hash algorithm (0 for RsaNoHash).

</div>
</article>

<article class="doc-entry" id="v-hash-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hash-sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hash-sum" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L455" title="View source at line 455">Source</a></span></div>
<div class="doc-body">

Compute a hash digest of a message using the specified RSA hash algorithm.

</div>
</article>

<article class="doc-entry" id="v-i2osp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">i2osp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-i2osp" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L272" title="View source at line 272">Source</a></span></div>
<div class="doc-body">

Convert a Nat to a fixed-length big-endian byte string, zero-padded on the left (RFC 8017 I2OSP).

</div>
</article>

<article class="doc-entry" id="v-key-bits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-key-bits" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L553" title="View source at line 553">Source</a></span></div>
<div class="doc-body">

Length of the RSA modulus in bits.

</div>
</article>

<article class="doc-entry" id="v-key-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-key-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L549" title="View source at line 549">Source</a></span></div>
<div class="doc-body">

Length of the RSA modulus in bytes.

</div>
</article>

<article class="doc-entry" id="v-marshal-pkcs1-private-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-pkcs1-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-pkcs1-private-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L612" title="View source at line 612">Source</a></span></div>
<div class="doc-body">

Marshal an RSA private key to PKCS#1 ASN.1 DER (RFC 8017 Appendix A.1.2).

</div>
</article>

<article class="doc-entry" id="v-marshal-pkcs1-public-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-pkcs1-public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-pkcs1-public-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L595" title="View source at line 595">Source</a></span></div>
<div class="doc-body">

Marshal an RSA public key to PKCS#1 ASN.1 DER (RFC 8017 Appendix A.1.1).

</div>
</article>

<article class="doc-entry" id="v-os2ip">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">os2ip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-os2ip" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Convert an unsigned big-endian byte string to a Nat (RFC 8017 OS2IP).

</div>
</article>

<article class="doc-entry" id="v-parse-pkcs1-private-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-pkcs1-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-parse-pkcs1-private-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L628" title="View source at line 628">Source</a></span></div>
<div class="doc-body">

Parse a two-prime RSA private key from PKCS#1 ASN.1 DER.

</div>
</article>

<article class="doc-entry" id="v-parse-pkcs1-public-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-pkcs1-public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a></code><span class="doc-sig-links"><a href="#v-parse-pkcs1-public-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L600" title="View source at line 600">Source</a></span></div>
<div class="doc-body">

Parse an RSA public key from PKCS#1 ASN.1 DER.

</div>
</article>

<article class="doc-entry" id="v-private-d">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-d</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-private-d" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L525" title="View source at line 525">Source</a></span></div>
<div class="doc-body">

Private exponent d of an RSA private key.

</div>
</article>

<article class="doc-entry" id="v-private-dp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-dp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-private-dp" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L537" title="View source at line 537">Source</a></span></div>
<div class="doc-body">

Precomputed CRT exponent dp = d mod (p - 1).

</div>
</article>

<article class="doc-entry" id="v-private-dq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-dq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-private-dq" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L541" title="View source at line 541">Source</a></span></div>
<div class="doc-body">

Precomputed CRT exponent dq = d mod (q - 1).

</div>
</article>

<article class="doc-entry" id="v-private-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-private-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L493" title="View source at line 493">Source</a></span></div>
<div class="doc-body">

Construct, validate and precompute CRT parameters for a two-prime RSA private key.

</div>
</article>

<article class="doc-entry" id="v-private-key-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-key-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-private-key-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L577" title="View source at line 577">Source</a></span></div>
<div class="doc-body">

Compare two RSA private keys for equality.

</div>
</article>

<article class="doc-entry" id="v-private-p">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-p</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-private-p" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L529" title="View source at line 529">Source</a></span></div>
<div class="doc-body">

First prime factor p of an RSA private key.

</div>
</article>

<article class="doc-entry" id="v-private-q">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-q</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-private-q" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L533" title="View source at line 533">Source</a></span></div>
<div class="doc-body">

Second prime factor q of an RSA private key.

</div>
</article>

<article class="doc-entry" id="v-private-qinv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">private-qinv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-private-qinv" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L545" title="View source at line 545">Source</a></span></div>
<div class="doc-body">

Precomputed CRT coefficient qinv = q^(-1) mod p.

</div>
</article>

<article class="doc-entry" id="v-public-e">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">public-e</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-public-e" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L521" title="View source at line 521">Source</a></span></div>
<div class="doc-body">

Public exponent e of an RSA public key.

</div>
</article>

<article class="doc-entry" id="v-public-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">public-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a></code><span class="doc-sig-links"><a href="#v-public-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L485" title="View source at line 485">Source</a></span></div>
<div class="doc-body">

Construct and validate an RSA public key from modulus n and public exponent e.

</div>
</article>

<article class="doc-entry" id="v-public-key-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">public-key-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-public-key-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L573" title="View source at line 573">Source</a></span></div>
<div class="doc-body">

Compare two RSA public keys for equality.

</div>
</article>

<article class="doc-entry" id="v-public-n">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">public-n</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-public-n" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L517" title="View source at line 517">Source</a></span></div>
<div class="doc-body">

Modulus n of an RSA public key.

</div>
</article>

<article class="doc-entry" id="v-rsa-public-key-of">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rsa-public-key-of</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a></code><span class="doc-sig-links"><a href="#v-rsa-public-key-of" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L513" title="View source at line 513">Source</a></span></div>
<div class="doc-body">

Extract the public key corresponding to an RSA private key.

</div>
</article>

<article class="doc-entry" id="v-sign-pkcs1v15">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sign-pkcs1v15</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sign-pkcs1v15" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L743" title="View source at line 743">Source</a></span></div>
<div class="doc-body">

Sign a pre-computed message digest with RSASSA-PKCS1-v1_5.

</div>
</article>

<article class="doc-entry" id="v-sign-pss">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sign-pss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PssSaltLength" title="crypto/rsa.PssSaltLength">PssSaltLength</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sign-pss" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L812" title="View source at line 812">Source</a></span></div>
<div class="doc-body">

Sign a pre-computed message digest with RSASSA-PSS, deriving salt bytes deterministically from seed.

</div>
</article>

<article class="doc-entry" id="v-sign-pss-deterministic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sign-pss-deterministic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sign-pss-deterministic" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L805" title="View source at line 805">Source</a></span></div>
<div class="doc-body">

Sign a pre-computed message digest with RSASSA-PSS using explicit salt bytes.

</div>
</article>

<article class="doc-entry" id="v-validate-private-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-private-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PrivateKey" title="crypto/rsa.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-validate-private-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L557" title="View source at line 557">Source</a></span></div>
<div class="doc-body">

Re-validate all structural and mathematical invariants of an RSA private key.

</div>
</article>

<article class="doc-entry" id="v-verify-pkcs1v15">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">verify-pkcs1v15</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-verify-pkcs1v15" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L749" title="View source at line 749">Source</a></span></div>
<div class="doc-body">

Verify an RSASSA-PKCS1-v1_5 signature over a pre-computed message digest.

</div>
</article>

<article class="doc-entry" id="v-verify-pss">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">verify-pss</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PublicKey" title="crypto/rsa.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Hash" title="crypto/rsa.Hash">Hash</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-PssSaltLength" title="crypto/rsa.PssSaltLength">PssSaltLength</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rsa/#t-Error" title="crypto/rsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-verify-pss" title="Permalink">#</a><a href="/packages/stdlib/crypto/rsa/source/#L844" title="View source at line 844">Source</a></span></div>
<div class="doc-body">

Verify an RSASSA-PSS signature over a pre-computed message digest.

</div>
</article>
