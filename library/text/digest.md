# text/digest

Digest and HMAC operations over bytes. Availability of a legacy digest is not a recommendation for a security protocol.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/digest</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/digest/source/">View source</a><a href="/packages/search/?q=%2Btext/digest">Search module</a><a href="/reference-sources/text/digest.cinch" download="digest.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [crypto/hmac](../crypto/hmac.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/string](../data/string.md), [text/md5](md5.md), [text/sha1](sha1.md), [text/sha256](sha256.md), [text/sha512](sha512.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Digest: content identity and message authentication over the
standard library's pure digest implementations.

Module scheme (design/base-library.md): `Text.*` is conversion to and
from String/Bytes; this module is the Digest half of the Ruby surface
curated in design/stdlib-parity-ruby.md (the crypto/digest bullet:
`Digest` first, then `HMAC`), the P34 platform layer's
content-integrity family.

THE BOUNDARY: the algorithms live in Cinch. Each one is the one-shot
function of its own module (`sha256-sum`, `sha512-sum`, `sha1-sum`,
`md5-sum`), which runs on the processor's digest instructions where
it has them (`text/sha256` dispatches to SHA-NI and the ARMv8 crypto
extension) and on portable Cinch arithmetic otherwise. Nothing here
reaches into the runtime, so a caller of this module gets the same
answer on every target that runs the library.

THE CARRIER SPLIT (decision D88): the input is a `Bytes` (or a
`String`, encoded to UTF-8 and then digested); the digest is a fresh
`Bytes` of the algorithm's own width (`digest-length` names it), and
`digest-hex` renders that buffer as lower-case hex text, a `String`,
two characters per byte. So the types carry the whole distinction and
no duplicate spellings are needed.

IDENTITY versus AUTHENTICATION (the module's central line): the plain
digests are CONTENT IDENTITY. A `digest-bytes` result says which bytes
these are and nothing else; anyone can produce the bytes that hash to
any digest, so it is not evidence that the content is authentic, nor
that a sender knows a secret. HMAC-SHA-256 is AUTHENTICATION: given a
shared key it attests that the message came from a holder of the key
(RFC 2104), and it is the only primitive here that involves a key
(`hmac-sha256`, `hmac-sha256-hex`, separate from the selector). SHA-1
and MD5 are LEGACY IDENTITY ONLY: they exist to recognize bytes that
some other system already names, never to authenticate (both have
practical collisions), so no HMAC is offered over them and a caller
reaching for one of them in a security position is at the wrong door.

For repeated messages under one key, crypto/hmac provides a prepared
key, streaming state and constant-time verification with `hmac-verify`.

LAW SHAPE (the selectors and the renderer):
  digest-string d s == digest-bytes d (string-to-bytes s)
  string-byte-length (digest-hex d b) == 2 * digest-length d
  digest-hex d b == bytes-hex (digest-bytes d b)
  digest-bytes d1 b /= digest-bytes d2 b for d1 /= d2 on the same b
  hmac-sha256 k m == sha256-sum (opad ++ sha256-sum (ipad ++ m))
and every hex character is in `0`..`9`/`a`..`f` (lower case:
`digest-hex` is the canonical rendering, and two spellings of one
digest never arise here).

Named refusals (boundaries this module deliberately does not cross):
  streaming digests: this module digests a whole buffer; a caller
    who has a stream sizes the buffer first or uses the state type
    of the algorithm's own module (`Sha256State` and friends);
  secret hygiene beyond the buffer: the key crosses as an ordinary
    `Bytes` value and nothing here zeroes it after use;
  authentication over SHA-1 or MD5: refused by omission (no
    `hmac-sha1`/`hmac-md5`), because identity-only algorithms are not
    authentication;
  uppercase or truncated hex: `digest-hex` is lower-case and the full
    width, always.

</details>

<details class="doc-synopsis" open><summary>Synopsis (8 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Digest">Digest</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Digest</strong></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hex">hex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-hmac-sha256">hmac-sha256</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hmac-sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hmac-sha256-hex">hmac-sha256-hex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hmac-sha256-hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-length">length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-name">name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-string">string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Digest">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Digest</strong></code><span class="doc-sig-links"><a href="#t-Digest" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L86" title="View source at line 86">Source</a></span></div>
<div class="doc-body">

Which algorithm computes the digest. The selector is live: two
different values disagree on the same input (digest-bytes is the
algorithm's own output, the module does not normalize it).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Sha256"><code><strong class="tok-constructor">Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a></code></li><li id="k-Sha512"><code><strong class="tok-constructor">Sha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a></code></li><li id="k-Sha1"><code><strong class="tok-constructor">Sha1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a></code></li><li id="k-Md5"><code><strong class="tok-constructor">Md5</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

The digest of `b` under the named algorithm: content identity, the
algorithm's own output width (see `digest-length`).

</div>
</article>

<article class="doc-entry" id="v-hex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-hex" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

The digest of `b` as lower-case hex, two characters per byte (2N
characters for an N-byte digest).

</div>
</article>

<article class="doc-entry" id="v-hmac-sha256">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hmac-sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hmac-sha256" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L131" title="View source at line 131">Source</a></span></div>
<div class="doc-body">

HMAC-SHA-256 (RFC 2104) over `message` under `key`: AUTHENTICATION,
distinct from the plain digests above. The key's bytes are the
secret; the result is a 32-byte buffer.

</div>
</article>

<article class="doc-entry" id="v-hmac-sha256-hex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hmac-sha256-hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-hmac-sha256-hex" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

The HMAC-SHA-256 tag as lower-case hex (the same rendering as
`digest-hex`, 64 characters).

</div>
</article>

<article class="doc-entry" id="v-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-length" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

The digest's width in bytes: the length of `digest-bytes`' result
(so `2 * digest-length d` is the length of `digest-hex`'s).

</div>
</article>

<article class="doc-entry" id="v-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

The algorithm's conventional name (`"sha256"` ...), the accessor a
report or filename keys on.

</div>
</article>

<article class="doc-entry" id="v-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/digest/#t-Digest" title="text/digest.Digest">Digest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-string" title="Permalink">#</a><a href="/packages/stdlib/text/digest/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

The digest of `s`' UTF-8 encoding (the encode-then-digest law).

</div>
</article>
