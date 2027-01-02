# crypto/ecdsa

Deterministic (RFC 6979) and hedged P-256 ECDSA signatures in raw and DER form with strict verification.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/ecdsa</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/ecdsa/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/ecdsa">Search module</a><a href="/reference-sources/crypto/ecdsa.cinch" download="ecdsa.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [algebra/bits](../algebra/bits.md), [crypto/hmac](hmac.md), [crypto/p256](p256.md), [crypto/p384](p384.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/sha512](../text/sha512.md).

<details class="doc-notes"><summary>Module notes</summary>

ECDSA signatures over P-256 and P-384 (FIPS 186-5), with deterministic nonces (RFC 6979) and DER encoding.
A signature over a message digest is the pair (r, s): r is the x-coordinate
of k * G reduced modulo n and s = (e + r * d) / k modulo n, where e is the
digest's leftmost 256 (P-256) or 384 (P-384) bits. The nonce k comes from
the RFC 6979 HMAC-DRBG over the private key and digest (HMAC-SHA-256 for
P-256, HMAC-SHA-384 for P-384), optionally hedged with extra entropy;
Effect.Crypto supplies fresh entropy for randomized signing. Verification
checks both values are in [1, n - 1] and that the x-coordinate of
(e / s) * G + (r / s) * Q matches r. Signatures are 64 (P-256) or 96 (P-384)
fixed-length bytes (r || s) or a DER SEQUENCE of two INTEGERs, parsed strictly.

</details>

<details class="doc-synopsis" open><summary>Synopsis (16 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-p384-rfc6979-nonce">p384-rfc6979-nonce</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">p384-rfc6979-nonce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-Scalar" title="crypto/p384.Scalar">Scalar</a></code></li><li><a class="syn-name" href="#v-p384-sign">p384-sign</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">p384-sign</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-p384-sign-der">p384-sign-der</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">p384-sign-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-p384-sign-der-hedged">p384-sign-der-hedged</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">p384-sign-der-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-p384-sign-hedged">p384-sign-hedged</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">p384-sign-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-p384-verify">p384-verify</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">p384-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PublicKey" title="crypto/p384.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-p384-verify-der">p384-verify-der</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">p384-verify-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PublicKey" title="crypto/p384.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rfc6979-nonce">rfc6979-nonce</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rfc6979-nonce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-Scalar" title="crypto/p256.Scalar">Scalar</a></code></li><li><a class="syn-name" href="#v-sign">sign</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sign</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-sign-der">sign-der</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sign-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-sign-der-hedged">sign-der-hedged</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sign-der-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-sign-hedged">sign-hedged</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sign-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-verify">verify</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PublicKey" title="crypto/p256.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-verify-der">verify-der</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">verify-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PublicKey" title="crypto/p256.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

A signature that cannot be produced or parsed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidSignature"><code><strong class="tok-constructor">InvalidSignature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a></code><div class="doc-child-prose">A malformed signature encoding, or a nonce that yielded a zero component.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-p384-rfc6979-nonce">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">p384-rfc6979-nonce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-Scalar" title="crypto/p384.Scalar">Scalar</a></code><span class="doc-sig-links"><a href="#v-p384-rfc6979-nonce" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L178" title="View source at line 178">Source</a></span></div>
<div class="doc-body">

The RFC 6979 nonce for a P-384 key and digest with HMAC-SHA-384, with optional extra entropy appended to the seed.

</div>
</article>

<article class="doc-entry" id="v-p384-sign">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">p384-sign</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-p384-sign" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Sign a digest with a P-384 key and a deterministic RFC 6979 (HMAC-SHA-384) nonce: 96 bytes r || s.

</div>
</article>

<article class="doc-entry" id="v-p384-sign-der">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">p384-sign-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-p384-sign-der" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Sign with a P-384 key and DER-encode: SEQUENCE { INTEGER r, INTEGER s }.

</div>
</article>

<article class="doc-entry" id="v-p384-sign-der-hedged">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">p384-sign-der-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-p384-sign-der-hedged" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Hedged P-384 signing, DER-encoded.

</div>
</article>

<article class="doc-entry" id="v-p384-sign-hedged">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">p384-sign-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PrivateKey" title="crypto/p384.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-p384-sign-hedged" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Sign with a P-384 key using the RFC 6979 nonce hedged by extra entropy; empty entropy gives ecdsa-p384-sign.

</div>
</article>

<article class="doc-entry" id="v-p384-verify">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">p384-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PublicKey" title="crypto/p384.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-p384-verify" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

Verify a 96-byte r || s P-384 signature over a digest.

</div>
</article>

<article class="doc-entry" id="v-p384-verify-der">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">p384-verify-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p384/#t-PublicKey" title="crypto/p384.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-p384-verify-der" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Verify a DER-encoded P-384 signature; any encoding that is not strict DER fails.

</div>
</article>

<article class="doc-entry" id="v-rfc6979-nonce">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rfc6979-nonce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-Scalar" title="crypto/p256.Scalar">Scalar</a></code><span class="doc-sig-links"><a href="#v-rfc6979-nonce" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

The RFC 6979 nonce for a P-256 key and digest with HMAC-SHA-256, with optional extra entropy appended to the seed.

</div>
</article>

<article class="doc-entry" id="v-sign">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sign</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sign" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Sign a digest with a deterministic RFC 6979 nonce: 64 bytes r || s.

</div>
</article>

<article class="doc-entry" id="v-sign-der">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sign-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sign-der" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Sign and DER-encode: SEQUENCE { INTEGER r, INTEGER s }.

</div>
</article>

<article class="doc-entry" id="v-sign-der-hedged">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sign-der-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sign-der-hedged" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Hedged signing, DER-encoded.

</div>
</article>

<article class="doc-entry" id="v-sign-hedged">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sign-hedged</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PrivateKey" title="crypto/p256.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/ecdsa/#t-Error" title="crypto/ecdsa.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sign-hedged" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Sign with the RFC 6979 nonce hedged by extra entropy (section 3.6); empty entropy gives ecdsa-sign.

</div>
</article>

<article class="doc-entry" id="v-verify">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PublicKey" title="crypto/p256.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-verify" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Verify a 64-byte r || s signature over a digest.

</div>
</article>

<article class="doc-entry" id="v-verify-der">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">verify-der</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/p256/#t-PublicKey" title="crypto/p256.PublicKey">PublicKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-verify-der" title="Permalink">#</a><a href="/packages/stdlib/crypto/ecdsa/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Verify a DER signature; any encoding that is not strict DER fails.

</div>
</article>
