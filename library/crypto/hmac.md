# crypto/hmac

Prepared HMAC-SHA-256/SHA-512 keys, persistent messages and full-tag verification.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/hmac</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/hmac/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/hmac">Search module</a><a href="/reference-sources/crypto/hmac.cinch" download="hmac.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/bits](../algebra/bits.md), [crypto/constant-time](constant-time.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/bytes/word](../data/bytes/word.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [text/sha256](../text/sha256.md), [text/sha512](../text/sha512.md).

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Algorithm">Algorithm</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Algorithm</strong></code></li><li><a class="syn-name" href="#t-Key">Key</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Key</strong></code></li><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#v-append">append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-block-size">block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-key">key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a></code></li><li><a class="syn-name" href="#v-reset">reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a></code></li><li><a class="syn-name" href="#v-sha256-once">sha256-once</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha256-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state">state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a></code></li><li><a class="syn-name" href="#v-sum">sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tag">tag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-update">update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a></code></li><li><a class="syn-name" href="#v-verify">verify</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Algorithm">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Algorithm</strong></code><span class="doc-sig-links"><a href="#t-Algorithm" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L22" title="View source at line 22">Source</a></span></div>
<div class="doc-body">

Hash algorithm used for both inner and outer digests.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Sha256"><code><strong class="tok-constructor">Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a></code></li><li id="k-Sha512"><code><strong class="tok-constructor">Sha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Key">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Key</strong></code><span class="doc-sig-links"><a href="#t-Key" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L27" title="View source at line 27">Source</a></span></div>
<div class="doc-body">

An owned pair of block-sized inner and outer key pads.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Key"><code><strong class="tok-constructor">Key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L31" title="View source at line 31">Source</a></span></div>
<div class="doc-body">

A prepared key and privately owned message fragments, newest first.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-State"><code><strong class="tok-constructor">State</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Append the tag to a copied prefix.

</div>
</article>

<article class="doc-entry" id="v-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-block-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

Digest compression block length in bytes.

</div>
</article>

<article class="doc-entry" id="v-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a></code><span class="doc-sig-links"><a href="#v-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Normalize an arbitrary key and precompute its two pads. The caller
can mutate the original key after preparation.

</div>
</article>

<article class="doc-entry" id="v-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a></code><span class="doc-sig-links"><a href="#v-reset" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Start a new empty message while retaining the prepared key.

</div>
</article>

<article class="doc-entry" id="v-sha256-once">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha256-once</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sha256-once" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L74" title="View source at line 74">Source</a></span></div>
<div class="doc-body">

One-shot SHA-256 tag without preparing a reusable key for short inputs.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Algorithm" title="crypto/hmac.Algorithm">Algorithm</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

Full authentication tag length in bytes.

</div>
</article>

<article class="doc-entry" id="v-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a></code><span class="doc-sig-links"><a href="#v-state" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Begin a persistent message under a prepared key.

</div>
</article>

<article class="doc-entry" id="v-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sum" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

Return the full tag without consuming the state.

</div>
</article>

<article class="doc-entry" id="v-tag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tag" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Compute an independent full-width tag with a reusable prepared key.

</div>
</article>

<article class="doc-entry" id="v-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-State" title="crypto/hmac.State">State</a></code><span class="doc-sig-links"><a href="#v-update" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Append a snapshot of one message chunk without changing earlier states.

</div>
</article>

<article class="doc-entry" id="v-verify">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/hmac/#t-Key" title="crypto/hmac.Key">Key</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-verify" title="Permalink">#</a><a href="/packages/stdlib/crypto/hmac/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Verify a full tag. Unequal lengths fail; equal-length comparisons visit every byte.

</div>
</article>
