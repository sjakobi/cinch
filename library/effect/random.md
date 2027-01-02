# effect/random

Runtime entropy/random utilities with explicit effectful access.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/random</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/random/source/">View source</a><a href="/packages/search/?q=%2Beffect/random">Search module</a><a href="/reference-sources/effect/random.cinch" download="random.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md).

<details class="doc-notes"><summary>Module notes</summary>

Cryptographic random bytes, uniform integer draws, and hexadecimal tokens.

Every public draw requires an explicit `[IO]`. Successful byte
requests return a fresh owned buffer of exactly the requested length.
Independent draws may have equal contents; buffer ownership is independent.

Nonempty Linux draws use the initialized kernel generator, with the device
provider retained for kernels without that interface. Empty draws preserve
the device-open check. Other hosted platforms retain their device provider.
Provider and allocation failures belong to the runtime boundary; they are
not represented by `RandomError`, including for an empty byte request.

Bounded draws reject excess values before taking a remainder, avoiding
modulo bias. An empty bound returns `Err EmptyBound`; an empty or inverted
interval returns `Err EmptyRange`. Bound one returns zero after an empty draw.
`random-u64` draws one full 64-bit word. Hexadecimal output uses lowercase.

This module has no seed or replay state. Deterministic generators belong
to separate APIs; draws use the operating-system provider.

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hex">hex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-hex-of-bytes">hex-of-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hex-of-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-u64">u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">u64</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-u64-below">u64-below</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">u64-below</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/random/#t-Error" title="effect/random.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-u64-in-range">u64-in-range</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">u64-in-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/random/#t-Error" title="effect/random.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/effect/random/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

Invalid bounds and intervals for otherwise well-formed random draws.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-EmptyBound"><code><strong class="tok-constructor">EmptyBound</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/random/#t-Error" title="effect/random.Error">Error</a></code></li><li id="k-EmptyRange"><code><strong class="tok-constructor">EmptyRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/random/#t-Error" title="effect/random.Error">Error</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/random/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Request exactly `n` owned bytes from the operating-system entropy source.
`n = 0` is the
legal empty request. Every draw here names this call; nothing holds
state between calls.

</div>
</article>

<article class="doc-entry" id="v-hex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-hex" title="Permalink">#</a><a href="/packages/stdlib/effect/random/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

Request `n` entropy bytes and render them as `2 * n` lowercase hex characters.

</div>
</article>

<article class="doc-entry" id="v-hex-of-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hex-of-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-hex-of-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/random/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Render two lowercase hexadecimal characters per input byte.
Digits are `0`..`9` then `a`..`f`: the
rendering a token, a digest echo or a temp name reads. A `String` is
UTF-8 over `Bytes`, and every hex character is ASCII, so the
conversion cannot fail (the `None` arm is unreachable and only keeps
it total, the `Data.Symbol`/`Data.Complex` convention).

</div>
</article>

<article class="doc-entry" id="v-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">u64</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-u64" title="Permalink">#</a><a href="/packages/stdlib/effect/random/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Draw one full machine word of entropy as a `U64`, uniform over
`0 .. 2^64 - 1` (eight bytes, so no acceptance region is needed).
The draw is bound before it is read (the `draw-below-u64` shape below):
one binding keeps the value read identical to the value drawn, and
it preserves the explicit lifetime of the buffer during decoding.

</div>
</article>

<article class="doc-entry" id="v-u64-below">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">u64-below</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/random/#t-Error" title="effect/random.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-u64-below" title="Permalink">#</a><a href="/packages/stdlib/effect/random/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Draw a uniform value below `bound` by rejection sampling over
`byte-width-u64 bound` bytes, accepting only a whole multiple of the bound.
`bound = 0` is `Err EmptyBound`; bound one makes an empty provider
request and returns zero.

</div>
</article>

<article class="doc-entry" id="v-u64-in-range">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">u64-in-range</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/random/#t-Error" title="effect/random.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-u64-in-range" title="Permalink">#</a><a href="/packages/stdlib/effect/random/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Draw a uniform value in `lo .. hi - 1` (inclusive lower, exclusive
upper): the offset draw shifted by `lo`. An empty range (`hi <= lo`,
which also covers an inverted one) is `Err EmptyRange`; `hi - lo` is
only formed after that guard, so the subtraction cannot underflow.

</div>
</article>
