# crypto/des

DES and Triple DES block ciphers with ECB, CBC and CTR for legacy interoperation, from a generated straight-line round kernel.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/des</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/des/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/des">Search module</a><a href="/reference-sources/crypto/des.cinch" download="des.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

DES and Triple DES (FIPS 46-3, SP 800-67) block ciphers with ECB, CBC and CTR over 64-bit blocks.
These ciphers exist for interoperation with legacy formats and protocols: DES
keys are far too short, and Triple DES has a 64-bit block, so neither should
protect new data. Each block runs a 5-step butterfly initial permutation,
sixteen Feistel rounds using combined S-box and P-permutation lookup tables,
and the inverse 5-step butterfly final permutation. Table lookups depend on
data, so timing is not constant. Triple DES is encrypt-decrypt-encrypt with
three independent keys (a 24-byte key). Every returned buffer is fresh;
inputs are never retained or mutated.

</details>

<details class="doc-synopsis" open><summary>Synopsis (13 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Cipher">Cipher</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cipher</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-block-size">block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-cbc-decrypt">cbc-decrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cbc-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cbc-encrypt">cbc-encrypt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cbc-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-cipher">cipher</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a></code></li><li><a class="syn-name" href="#v-ctr-xor">ctr-xor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ctr-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decrypt-block">decrypt-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decrypt-ecb">decrypt-ecb</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-ecb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encrypt-block">encrypt-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encrypt-ecb">encrypt-ecb</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-ecb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-triple-cipher">triple-cipher</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">triple-cipher</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Cipher">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cipher</strong></code><span class="doc-sig-links"><a href="#t-Cipher" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

A keyed cipher: one schedule for DES, three for Triple DES (applied encrypt, decrypt, encrypt).

</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

A rejected key, input or initialization vector.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidKeySize"><code><strong class="tok-constructor">InvalidKeySize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a></code><div class="doc-child-prose">DES keys are 8 bytes and Triple DES keys 24; the length given.</div></li><li id="k-InvalidInputSize"><code><strong class="tok-constructor">InvalidInputSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a></code><div class="doc-child-prose">Block modes need a whole number of 8-byte blocks (a single-block call exactly one); the length given.</div></li><li id="k-InvalidIvSize"><code><strong class="tok-constructor">InvalidIvSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a></code><div class="doc-child-prose">Initialization vectors and counters are 8 bytes; the length given.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-block-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

The block size in bytes.

</div>
</article>

<article class="doc-entry" id="v-cbc-decrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cbc-decrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cbc-decrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

CBC decryption.

</div>
</article>

<article class="doc-entry" id="v-cbc-encrypt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cbc-encrypt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-cbc-encrypt" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L257" title="View source at line 257">Source</a></span></div>
<div class="doc-body">

CBC encryption: each plaintext block is XORed with the previous ciphertext block (the IV first).

</div>
</article>

<article class="doc-entry" id="v-cipher">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a></code><span class="doc-sig-links"><a href="#v-cipher" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Key DES with an 8-byte key (parity bits are ignored).

</div>
</article>

<article class="doc-entry" id="v-ctr-xor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ctr-xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ctr-xor" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L294" title="View source at line 294">Source</a></span></div>
<div class="doc-body">

CTR mode: XOR the input (any length) with encryptions of the counter block, which increments as a
big-endian 64-bit integer. Encryption and decryption are the same operation.

</div>
</article>

<article class="doc-entry" id="v-decrypt-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decrypt-block" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L219" title="View source at line 219">Source</a></span></div>
<div class="doc-body">

Decrypt exactly one 8-byte block.

</div>
</article>

<article class="doc-entry" id="v-decrypt-ecb">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-ecb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decrypt-ecb" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Decrypt each block independently.

</div>
</article>

<article class="doc-entry" id="v-encrypt-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encrypt-block" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">

Encrypt exactly one 8-byte block.

</div>
</article>

<article class="doc-entry" id="v-encrypt-ecb">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-ecb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encrypt-ecb" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L230" title="View source at line 230">Source</a></span></div>
<div class="doc-body">

Encrypt each block independently.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-triple-cipher">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">triple-cipher</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Error" title="crypto/des.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/des/#t-Cipher" title="crypto/des.Cipher">Cipher</a></code><span class="doc-sig-links"><a href="#v-triple-cipher" title="Permalink">#</a><a href="/packages/stdlib/crypto/des/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Key Triple DES with a 24-byte key: three DES keys in order.

</div>
</article>
