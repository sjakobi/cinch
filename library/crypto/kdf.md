# crypto/kdf

HKDF and PBKDF2 key derivation with checked lengths, binary inputs and HMAC-SHA-256.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/kdf</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/kdf/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/kdf">Search module</a><a href="/reference-sources/crypto/kdf.cinch" download="kdf.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [text/digest](../text/digest.md).

<details class="doc-synopsis" open><summary>Synopsis (8 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Prf">Prf</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Prf</strong></code></li><li><a class="syn-name" href="#v-hkdf-expand">hkdf-expand</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hkdf-expand</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hkdf-extract">hkdf-extract</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hkdf-extract</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hkdf-key">hkdf-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hkdf-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hmac-sha256">hmac-sha256</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hmac-sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a></code></li><li><a class="syn-name" href="#v-pbkdf2-key">pbkdf2-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pbkdf2-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-prf">prf</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Parameter and callback failures. No partially derived key is returned.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidLength"><code><strong class="tok-constructor">InvalidLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a></code></li><li id="k-InvalidIterations"><code><strong class="tok-constructor">InvalidIterations</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a></code></li><li id="k-ShortKey"><code><strong class="tok-constructor">ShortKey</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a></code></li><li id="k-DigestSize"><code><strong class="tok-constructor">DigestSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Prf">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Prf</strong></code><span class="doc-sig-links"><a href="#t-Prf" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L20" title="View source at line 20">Source</a></span></div>
<div class="doc-body">

A deterministic keyed function with a nonzero, fixed output width.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Prf"><code><strong class="tok-constructor">Prf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-hkdf-expand">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hkdf-expand</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hkdf-expand" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Expand an extracted key using arbitrary context bytes. Output is limited
to 255 digest blocks; a zero-byte request returns a fresh empty buffer.

</div>
</article>

<article class="doc-entry" id="v-hkdf-extract">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hkdf-extract</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hkdf-extract" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Extract a pseudorandom key from secret input material. An empty salt
selects the RFC default of one digest-width block of zero bytes.

</div>
</article>

<article class="doc-entry" id="v-hkdf-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hkdf-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hkdf-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Extract then expand. Reject excessive output before invoking the PRF.

</div>
</article>

<article class="doc-entry" id="v-hmac-sha256">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hmac-sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a></code><span class="doc-sig-links"><a href="#v-hmac-sha256" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

RFC 2104 HMAC with SHA-256.

</div>
</article>

<article class="doc-entry" id="v-pbkdf2-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pbkdf2-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Error" title="crypto/kdf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-pbkdf2-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Derive a positive-length key with at least one iteration. At most
2^32-1 digest blocks can be numbered by PBKDF2's big-endian counter.

</div>
</article>

<article class="doc-entry" id="v-prf">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/kdf/#t-Prf" title="crypto/kdf.Prf">Prf</a></code><span class="doc-sig-links"><a href="#v-prf" title="Permalink">#</a><a href="/packages/stdlib/crypto/kdf/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

The callback takes key then message and must return a fresh digest while
preserving its inputs. A zero output width is rejected at construction.

</div>
</article>
