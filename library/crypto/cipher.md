# crypto/cipher

CTR, OFB, CFB, CBC and GCM over any 128-bit block cipher, with constant-time or carry-less-instruction GHASH and constant-time tag checks.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/cipher</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/cipher/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/cipher">Search module</a><a href="/reference-sources/crypto/cipher.cinch" download="cipher.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Block-cipher modes over any 128-bit block cipher: CTR, OFB and CFB keystreams, CBC, and GCM authenticated encryption.
A BlockCipher packages a cipher's forward and inverse block functions over
U128 blocks whose byte i occupies bits 8i..8i+7 (memory order). Keystream
modes share one explicit state machine, XorStream, whose register, buffered
keystream and consumption count persist across calls of any length; retaining
a stream branches it. CBC processes whole blocks and carries its chaining
value explicitly. GCM follows NIST SP 800-38D: GHASH uses a constant-time
portable multiplication or PCLMULQDQ after CPU feature detection, tags are
compared in constant time, and no plaintext is released before the tag
verifies. Every returned buffer is fresh; inputs are never retained or mutated.

</details>

<details class="doc-synopsis"><summary>Synopsis (35 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BlockCipher">BlockCipher</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockCipher</strong></code></li><li><a class="syn-name" href="#t-CbcState">CbcState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CbcState</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Gcm">Gcm</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Gcm</strong></code></li><li><a class="syn-name" href="#t-XorStream">XorStream</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XorStream</strong></code></li><li><a class="syn-name" href="#v-block-cipher">block-cipher</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-cipher</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a></code></li><li><a class="syn-name" href="#v-block-decrypt">block-decrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-block-encrypt">block-encrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-block-from-bytes">block-from-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-block-size">block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-block-to-bytes">block-to-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cbc-crypt-blocks">cbc-crypt-blocks</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cbc-crypt-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a>)</code></li><li><a class="syn-name" href="#v-cbc-decrypt">cbc-decrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cbc-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cbc-decrypter">cbc-decrypter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cbc-decrypter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a></code></li><li><a class="syn-name" href="#v-cbc-encrypt">cbc-encrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cbc-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cbc-encrypter">cbc-encrypter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cbc-encrypter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a></code></li><li><a class="syn-name" href="#v-cfb-decrypt">cfb-decrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cfb-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cfb-decrypt-stream">cfb-decrypt-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cfb-decrypt-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code></li><li><a class="syn-name" href="#v-cfb-encrypt">cfb-encrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cfb-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cfb-encrypt-stream">cfb-encrypt-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cfb-encrypt-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code></li><li><a class="syn-name" href="#v-ctr-stream">ctr-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctr-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code></li><li><a class="syn-name" href="#v-ctr-xor">ctr-xor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctr-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-gcm">gcm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a></code></li><li><a class="syn-name" href="#v-gcm-hardware">gcm-hardware</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-hardware</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-gcm-nonce-size">gcm-nonce-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-gcm-open">gcm-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-gcm-overhead">gcm-overhead</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-overhead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-gcm-seal">gcm-seal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-gcm-tag-size">gcm-tag-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-tag-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-gcm-with-nonce-size">gcm-with-nonce-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-with-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a></code></li><li><a class="syn-name" href="#v-gcm-with-tag-size">gcm-with-tag-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gcm-with-tag-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a></code></li><li><a class="syn-name" href="#v-ofb-stream">ofb-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ofb-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code></li><li><a class="syn-name" href="#v-ofb-xor">ofb-xor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ofb-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-stream-xor">stream-xor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stream-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BlockCipher">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BlockCipher</strong></code><span class="doc-sig-links"><a href="#t-BlockCipher" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

A 128-bit block cipher as its forward and inverse block permutations.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BlockCipher"><code><strong class="tok-constructor">BlockCipher</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a></code><div class="doc-child-prose">Encrypt and decrypt functions over canonical U128 blocks.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-CbcState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CbcState</strong></code><span class="doc-sig-links"><a href="#t-CbcState" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

CBC state: cipher, direction (True encrypts) and the chaining value for the next block.

</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

A cipher misuse or authentication failure; every operation reports one before producing output.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidIvSize"><code><strong class="tok-constructor">InvalidIvSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a></code><div class="doc-child-prose">The initialization vector must be exactly the given size; the actual size follows.</div></li><li id="k-InvalidInputSize"><code><strong class="tok-constructor">InvalidInputSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a></code><div class="doc-child-prose">A block mode received input that is not a whole number of blocks.</div></li><li id="k-InvalidNonceSize"><code><strong class="tok-constructor">InvalidNonceSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a></code><div class="doc-child-prose">A GCM nonce has the wrong size (expected, actual), or a zero size was requested.</div></li><li id="k-InvalidTagSize"><code><strong class="tok-constructor">InvalidTagSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a></code><div class="doc-child-prose">A GCM tag size outside 12 to 16 bytes was requested.</div></li><li id="k-MessageTooLarge"><code><strong class="tok-constructor">MessageTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a></code><div class="doc-child-prose">The message exceeds the mode's limit on processed data.</div></li><li id="k-AuthenticationFailed"><code><strong class="tok-constructor">AuthenticationFailed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a></code><div class="doc-child-prose">The GCM tag did not verify; no plaintext is released.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Gcm">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Gcm</strong></code><span class="doc-sig-links"><a href="#t-Gcm" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L320" title="View source at line 320">Source</a></span></div>
<div class="doc-body">

A GCM instance: cipher, hash key H, nonce size, tag size and whether GHASH uses carry-less instructions.

</div>
</article>

<article class="doc-entry" id="t-XorStream">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XorStream</strong></code><span class="doc-sig-links"><a href="#t-XorStream" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

A keystream mode's state: cipher, mode (1 CTR, 2 OFB, 3 CFB encrypt, 4 CFB decrypt), register,
current keystream block, bytes of it already used (0 to 16), and the CFB ciphertext feedback gathered so far.

</div>
</article>

# Values

<article class="doc-entry" id="v-block-cipher">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-cipher</strong>: (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a></code><span class="doc-sig-links"><a href="#v-block-cipher" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Package forward and inverse block functions; decrypt must invert encrypt.

</div>
</article>

<article class="doc-entry" id="v-block-decrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-block-decrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Apply the inverse permutation to one block.

</div>
</article>

<article class="doc-entry" id="v-block-encrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-block-encrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Apply the forward permutation to one block.

</div>
</article>

<article class="doc-entry" id="v-block-from-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-block-from-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Read sixteen bytes at a position as a canonical block, or None when they are not all present.

</div>
</article>

<article class="doc-entry" id="v-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-block-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Block size in bytes, always 16.

</div>
</article>

<article class="doc-entry" id="v-block-to-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-block-to-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Return a block's sixteen bytes in fresh storage.

</div>
</article>

<article class="doc-entry" id="v-cbc-crypt-blocks">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cbc-crypt-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a>)</code><span class="doc-sig-links"><a href="#v-cbc-crypt-blocks" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

Encrypt or decrypt whole blocks, returning fresh output and the state chained to the last block.
Input that is not a multiple of sixteen bytes is rejected before any work; CBC applies no padding.

</div>
</article>

<article class="doc-entry" id="v-cbc-decrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cbc-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cbc-decrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

One-shot CBC decryption of whole blocks.

</div>
</article>

<article class="doc-entry" id="v-cbc-decrypter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cbc-decrypter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a></code><span class="doc-sig-links"><a href="#v-cbc-decrypter" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Start CBC decryption from a sixteen-byte IV.

</div>
</article>

<article class="doc-entry" id="v-cbc-encrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cbc-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cbc-encrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L312" title="View source at line 312">Source</a></span></div>
<div class="doc-body">

One-shot CBC encryption of whole blocks.

</div>
</article>

<article class="doc-entry" id="v-cbc-encrypter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cbc-encrypter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-CbcState" title="crypto/cipher.CbcState">CbcState</a></code><span class="doc-sig-links"><a href="#v-cbc-encrypter" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L269" title="View source at line 269">Source</a></span></div>
<div class="doc-body">

Start CBC encryption from a sixteen-byte IV.

</div>
</article>

<article class="doc-entry" id="v-cfb-decrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cfb-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cfb-decrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

One-shot cipher-feedback decryption from an IV.

</div>
</article>

<article class="doc-entry" id="v-cfb-decrypt-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cfb-decrypt-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code><span class="doc-sig-links"><a href="#v-cfb-decrypt-stream" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Full-block cipher feedback decryption, the inverse of cfb-encrypt-stream for the same IV.

</div>
</article>

<article class="doc-entry" id="v-cfb-encrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cfb-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cfb-encrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

One-shot cipher-feedback encryption from an IV.

</div>
</article>

<article class="doc-entry" id="v-cfb-encrypt-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cfb-encrypt-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code><span class="doc-sig-links"><a href="#v-cfb-encrypt-stream" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

Full-block cipher feedback encryption: each keystream block encrypts the previous ciphertext block.

</div>
</article>

<article class="doc-entry" id="v-ctr-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctr-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code><span class="doc-sig-links"><a href="#v-ctr-stream" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Counter mode: the IV is a 128-bit big-endian counter incremented once per block, wrapping.

</div>
</article>

<article class="doc-entry" id="v-ctr-xor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctr-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ctr-xor" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

One-shot counter-mode XOR from an IV.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Render a cipher error.

</div>
</article>

<article class="doc-entry" id="v-gcm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a></code><span class="doc-sig-links"><a href="#v-gcm" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L325" title="View source at line 325">Source</a></span></div>
<div class="doc-body">

GCM with the standard 12-byte nonce and 16-byte tag.

</div>
</article>

<article class="doc-entry" id="v-gcm-hardware">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-hardware</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-gcm-hardware" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L352" title="View source at line 352">Source</a></span></div>
<div class="doc-body">

Whether GHASH runs on carry-less multiplication instructions.

</div>
</article>

<article class="doc-entry" id="v-gcm-nonce-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-gcm-nonce-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L340" title="View source at line 340">Source</a></span></div>
<div class="doc-body">

Required nonce size in bytes.

</div>
</article>

<article class="doc-entry" id="v-gcm-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-gcm-open" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L437" title="View source at line 437">Source</a></span></div>
<div class="doc-body">

Verify and decrypt ciphertext followed by its tag. Verification is constant time, and
AuthenticationFailed is returned without any plaintext when the tag does not match.

</div>
</article>

<article class="doc-entry" id="v-gcm-overhead">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-overhead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-gcm-overhead" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L348" title="View source at line 348">Source</a></span></div>
<div class="doc-body">

Bytes a sealed message adds to its plaintext: the tag size.

</div>
</article>

<article class="doc-entry" id="v-gcm-seal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-gcm-seal" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L418" title="View source at line 418">Source</a></span></div>
<div class="doc-body">

Encrypt and authenticate: returns ciphertext followed by the tag in fresh storage.
Nonces must never repeat under one key; repetition destroys both confidentiality and authenticity.

</div>
</article>

<article class="doc-entry" id="v-gcm-tag-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-tag-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-gcm-tag-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L344" title="View source at line 344">Source</a></span></div>
<div class="doc-body">

Tag size in bytes.

</div>
</article>

<article class="doc-entry" id="v-gcm-with-nonce-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-with-nonce-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a></code><span class="doc-sig-links"><a href="#v-gcm-with-nonce-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

GCM with a non-standard nonce size; sizes other than 12 derive the initial counter through GHASH.

</div>
</article>

<article class="doc-entry" id="v-gcm-with-tag-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gcm-with-tag-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Gcm" title="crypto/cipher.Gcm">Gcm</a></code><span class="doc-sig-links"><a href="#v-gcm-with-tag-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L334" title="View source at line 334">Source</a></span></div>
<div class="doc-body">

GCM with a truncated tag of 12 to 16 bytes.

</div>
</article>

<article class="doc-entry" id="v-ofb-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ofb-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a></code><span class="doc-sig-links"><a href="#v-ofb-stream" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Output feedback mode: each keystream block encrypts the previous one, starting from the IV.

</div>
</article>

<article class="doc-entry" id="v-ofb-xor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ofb-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-Error" title="crypto/cipher.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ofb-xor" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

One-shot output-feedback XOR from an IV.

</div>
</article>

<article class="doc-entry" id="v-stream-xor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stream-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-XorStream" title="crypto/cipher.XorStream">XorStream</a>)</code><span class="doc-sig-links"><a href="#v-stream-xor" title="Permalink">#</a><a href="/packages/stdlib/crypto/cipher/source/#L186" title="View source at line 186">Source</a></span></div>
<div class="doc-body">

XOR an input of any length with the keystream, returning fresh output and the advanced stream.
Applying the same stream to the output reverses it for CTR and OFB; CFB uses its matching decrypt stream.

</div>
</article>
