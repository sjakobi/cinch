# crypto/rc4

The RC4 stream cipher as a persistent keystream state, for legacy data only.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/rc4</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/rc4/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/rc4">Search module</a><a href="/reference-sources/crypto/rc4.cinch" download="rc4.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/bits](../algebra/bits.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

The RC4 stream cipher, for interoperation with legacy formats only.
RC4's keystream is biased and the cipher is broken for confidentiality
(RFC 7465 prohibits it in TLS); it is provided to read and write old data.
A stream is an explicit state machine: the 256-byte permutation and the two
indices. Every call returns the advanced stream with its own copy of the
permutation, so earlier streams remain usable and replay the same keystream.

</details>

<details class="doc-synopsis" open><summary>Synopsis (5 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Rc4">Rc4</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rc4</strong></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Error" title="crypto/rc4.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Error" title="crypto/rc4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Rc4" title="crypto/rc4.Rc4">Rc4</a></code></li><li><a class="syn-name" href="#v-xor">xor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Rc4" title="crypto/rc4.Rc4">Rc4</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Rc4" title="crypto/rc4.Rc4">Rc4</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/rc4/source/#L23" title="View source at line 23">Source</a></span></div>
<div class="doc-body">

A key outside 1 to 256 bytes; its length.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidKeySize"><code><strong class="tok-constructor">InvalidKeySize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Error" title="crypto/rc4.Error">Error</a></code><div class="doc-child-prose">The key length given.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Rc4">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rc4</strong></code><span class="doc-sig-links"><a href="#t-Rc4" title="Permalink">#</a><a href="/packages/stdlib/crypto/rc4/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">

Stream state: the permutation and the indices i and j.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rc4"><code><strong class="tok-constructor">Rc4</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Rc4" title="crypto/rc4.Rc4">Rc4</a></code><div class="doc-child-prose">Private fields in the order listed above.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Error" title="crypto/rc4.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/rc4/source/#L28" title="View source at line 28">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Error" title="crypto/rc4.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Rc4" title="crypto/rc4.Rc4">Rc4</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/crypto/rc4/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

Key a stream with 1 to 256 key bytes (the key-scheduling algorithm).

</div>
</article>

<article class="doc-entry" id="v-xor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Rc4" title="crypto/rc4.Rc4">Rc4</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/rc4/#t-Rc4" title="crypto/rc4.Rc4">Rc4</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-xor" title="Permalink">#</a><a href="/packages/stdlib/crypto/rc4/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

XOR the input with the next keystream bytes, returning the advanced stream and the output.

</div>
</article>
