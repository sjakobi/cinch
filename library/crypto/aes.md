# crypto/aes

AES-128/192/256 with AES-NI or ARMv8 instructions after detection and a constant-time, table-free SIMD fallback.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/aes</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/aes/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/aes">Search module</a><a href="/reference-sources/crypto/aes.cinch" download="aes.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/bits](../algebra/bits.md), [crypto/cipher](cipher.md), [data/bytes](../data/bytes.md), [data/bytes/word](../data/bytes/word.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

AES-128, AES-192 and AES-256 block encryption with hardware instructions and a constant-time portable fallback.
Keys are expanded once into immutable round-key schedules. On x86-64 the
AES-NI instructions are used after CPUID detection; on AArch64 the ARMv8
cryptography extension is used when the target profile supplies ArmAes
evidence. Otherwise every round runs in pure Cinch across all sixteen state
bytes in parallel using SIMD lane operations and bit-sliced tower-field
GF(2^8) inversion plus the affine map, so the fallback performs no table
lookups and no data-dependent branches. Blocks are U128 values with byte i in
bits 8i..8i+7; byte-buffer operations return fresh storage. aes-cipher adapts
a key to Crypto.Cipher's CTR, CBC, OFB, CFB and GCM modes.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Key">Key</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Key</strong></code></li><li><a class="syn-name" href="#t-KeyError">KeyError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">KeyError</strong></code></li><li><a class="syn-name" href="#c-ArmAes">ArmAes</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmAes</strong></code></li><li><a class="syn-name" href="#v-block-size">block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-cipher">cipher</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a></code></li><li><a class="syn-name" href="#v-decrypt-block">decrypt-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-decrypt-word">decrypt-word</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decrypt-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-encrypt-block">encrypt-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encrypt-word">encrypt-word</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encrypt-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-key">key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a></code></li><li><a class="syn-name" href="#v-key-error-message">key-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-key-hardware">key-hardware</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key-hardware</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-key-size">key-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-portable-key">portable-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">portable-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Key">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Key</strong></code><span class="doc-sig-links"><a href="#t-Key" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

An expanded key: key size in bytes, whether hardware rounds are used, and encryption and decryption schedules.
With hardware rounds the decryption schedule holds the equivalent inverse cipher's keys.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Key"><code><strong class="tok-constructor">Key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">AesSchedule</span> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">AesSchedule</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a></code><div class="doc-child-prose">Private fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-KeyError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">KeyError</strong></code><span class="doc-sig-links"><a href="#t-KeyError" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

A key or block of the wrong length.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidAesKeySize"><code><strong class="tok-constructor">InvalidAesKeySize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a></code><div class="doc-child-prose">Keys must be 16, 24 or 32 bytes; the actual length is recorded.</div></li><li id="k-InvalidAesBlockSize"><code><strong class="tok-constructor">InvalidAesBlockSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a></code><div class="doc-child-prose">Block operations take exactly 16 bytes; the actual length is recorded.</div></li></ul></div>
</div>
</article>

# Signatures

<article class="doc-entry" id="c-ArmAes">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmAes</strong></code><span class="doc-sig-links"><a href="#c-ArmAes" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Target-profile evidence that the ARMv8 AES instructions may execute.
Only profiles that guarantee the cryptography extension should name this capability.

</div>
</article>

# Values

<article class="doc-entry" id="v-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-block-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

AES block size in bytes, always 16.

</div>
</article>

<article class="doc-entry" id="v-cipher">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/cipher/#t-BlockCipher" title="crypto/cipher.BlockCipher">BlockCipher</a></code><span class="doc-sig-links"><a href="#v-cipher" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

Adapt a key to the generic block-cipher modes.

</div>
</article>

<article class="doc-entry" id="v-decrypt-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-decrypt-block" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Decrypt exactly sixteen bytes into fresh storage.

</div>
</article>

<article class="doc-entry" id="v-decrypt-word">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decrypt-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-decrypt-word" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

Decrypt one canonical block.

</div>
</article>

<article class="doc-entry" id="v-encrypt-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encrypt-block" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Encrypt exactly sixteen bytes into fresh storage.

</div>
</article>

<article class="doc-entry" id="v-encrypt-word">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encrypt-word</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-encrypt-word" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L193" title="View source at line 193">Source</a></span></div>
<div class="doc-body">

Encrypt one canonical block.

</div>
</article>

<article class="doc-entry" id="v-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a></code><span class="doc-sig-links"><a href="#v-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

Expand a 16-, 24- or 32-byte key, selecting hardware rounds when the processor supports them.

</div>
</article>

<article class="doc-entry" id="v-key-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-key-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Render a key or block size error.

</div>
</article>

<article class="doc-entry" id="v-key-hardware">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key-hardware</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-key-hardware" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Whether this key's rounds run on hardware AES instructions.

</div>
</article>

<article class="doc-entry" id="v-key-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-key-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Key size in bytes: 16, 24 or 32.

</div>
</article>

<article class="doc-entry" id="v-portable-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">portable-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-KeyError" title="crypto/aes.KeyError">KeyError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/aes/#t-Key" title="crypto/aes.Key">Key</a></code><span class="doc-sig-links"><a href="#v-portable-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/aes/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

Expand a key that always uses the constant-time portable rounds, whatever the processor supports.

</div>
</article>
