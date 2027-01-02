# data/rand

Pseudorandom sources as values (PCG and ChaCha8) and their distributions: bounded integers, floats, permutations, ziggurat normal and exponential variates, and Zipf.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/rand</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/rand/source/">View source</a><a href="/packages/search/?q=%2Bdata/rand">Search module</a><a href="/reference-sources/data/rand.cinch" download="rand.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/array](array.md), [data/bool](bool.md), [data/bytes](bytes.md), [data/bytes/word](bytes/word.md), [data/chacha8](chacha8.md), [data/float](float.md), [data/list](list.md), [data/nat](nat.md), [data/option](option.md), [data/result](result.md), [data/wide](wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Pseudorandom generation over explicit sources: the PCG and ChaCha8 generators, and every distribution a
program needs from them (uniform integers in a range, floats in [0, 1), permutations and shuffles, standard
normal and exponential variates, and Zipf-distributed integers).

A source is any value that yields a 64-bit draw together with the source to draw from next (the Source
signature); PCG and ChaCha8 are instances. Every function takes a source and returns its result with the next
source, so generation is deterministic and replayable, and different parts of a program can hold independent
streams. Seed sources from Effect.Random when unpredictability matters; ChaCha8 is the one to use when the
outputs must also be hard to predict from earlier outputs.

PCG is the 128-bit linear congruential generator with the DXSM ("double xorshift multiply") output function:
one 128-bit multiply-add per draw and the reference generator's constants and encoding. Bounded integers use
Lemire's multiply-and-reject method (an unbiased result from one 64x64-bit product, redrawing only when the
low half lands in the biased sliver), with a mask for powers of two; results are those of a 64-bit host.
Normal and exponential variates use the Marsaglia-Tsang ziggurat with 128 and 256 strips; the tables are
constant lookup functions over the strip index. Zipf variates use rejection-inversion. Outputs match the
reference generators draw for draw.

Cost: each draw returns a new source value, and the current compiler boxes it (a single-field wrapper, or a
pair holding a 128-bit word, is a small heap object), so a draw costs one allocation: about 25 ns per raw
PCG draw on amd64, where the reference's mutable generator takes about 2 ns. The arithmetic itself is one
128-bit multiply-add and the DXSM fold.

</details>

<details class="doc-synopsis"><summary>Synopsis (27 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Pcg">Pcg</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pcg</strong></code></li><li><a class="syn-name" href="#t-PcgError">PcgError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PcgError</strong></code></li><li><a class="syn-name" href="#t-Zipf">Zipf</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Zipf</strong></code></li><li><a class="syn-name" href="#c-Source">Source</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Source</strong> <span class="tok-variable">s</span></code></li><li class="syn-sub"><a class="syn-name" href="#m-Source-source-uint64">source-uint64</a><code class="syn-sig"><strong class="tok-variable">source-uint64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">dict</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-exp-float64">exp-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">exp-float64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-float32">float32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">float32</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-float64">float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">float64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-int32">int32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int32</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-int32-n">int32-n</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int32-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-int64">int64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-int64-n">int64-n</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int64-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-norm-float64">norm-float64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">norm-float64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-pcg-error-message">pcg-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pcg-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-PcgError" title="data/rand.PcgError">PcgError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-pcg-marshal">pcg-marshal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pcg-marshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-pcg-new">pcg-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pcg-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code></li><li><a class="syn-name" href="#v-pcg-seed">pcg-seed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pcg-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code></li><li><a class="syn-name" href="#v-pcg-uint64">pcg-uint64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pcg-uint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a>)</code></li><li><a class="syn-name" href="#v-pcg-unmarshal">pcg-unmarshal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pcg-unmarshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-PcgError" title="data/rand.PcgError">PcgError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code></li><li><a class="syn-name" href="#v-perm">perm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">perm</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-shuffle">shuffle</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shuffle</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-uint32">uint32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint32</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-uint32-n">uint32-n</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint32-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-uint64">uint64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-uint64-n">uint64-n</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint64-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code></li><li><a class="syn-name" href="#v-zipf-new">zipf-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zipf-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Zipf" title="data/rand.Zipf">Zipf</a></code></li><li><a class="syn-name" href="#v-zipf-uint64">zipf-uint64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zipf-uint64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Zipf" title="data/rand.Zipf">Zipf</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Pcg">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Pcg</strong></code><span class="doc-sig-links"><a href="#t-Pcg" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

The PCG generator's 128-bit state.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Pcg"><code><strong class="tok-constructor">Pcg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code><div class="doc-child-prose">The state, high word first.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/rand/#instances">data/rand</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-PcgError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PcgError</strong></code><span class="doc-sig-links"><a href="#t-PcgError" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

Why a PCG encoding was refused.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BadEncoding"><code><strong class="tok-constructor">BadEncoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-PcgError" title="data/rand.PcgError">PcgError</a></code><div class="doc-child-prose">Not 20 bytes beginning &quot;pcg:&quot;.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Zipf">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Zipf</strong></code><span class="doc-sig-links"><a href="#t-Zipf" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L389" title="View source at line 389">Source</a></span></div>
<div class="doc-body">

A Zipf distribution over [0, imax] with P(k) proportional to (v + k)^-s: imax, v, s, the acceptance
slack, 1 - s, its reciprocal, H(imax + 1/2) and H(1/2) - v^-s - H(imax + 1/2).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Zipf"><code><strong class="tok-constructor">Zipf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Zipf" title="data/rand.Zipf">Zipf</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

# Signatures

<article class="doc-entry" id="c-Source">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Source</strong> <span class="tok-variable">s</span></code><span class="doc-sig-links"><a href="#c-Source" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

A source of uniformly distributed 64-bit values: a draw and the source to draw from next.

<div class="doc-children"><h4>Methods</h4><ul><li id="m-Source-source-uint64"><div class="doc-method-row"><code><strong class="tok-variable">source-uint64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">dict</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#m-Source-source-uint64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L54">Source</a></span></div><div class="doc-child-prose">The next uniform 64-bit value and the source after it.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (2)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/rand/#instances">data/rand</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/rand/#instances">data/rand</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-exp-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">exp-float64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-exp-float64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

A standard exponential variate (rate 1).

</div>
</article>

<article class="doc-entry" id="v-float32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">float32</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-float32" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

A uniform binary32 value in [0, 1) with 24 random bits.

</div>
</article>

<article class="doc-entry" id="v-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">float64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-float64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

A uniform value in [0, 1) with 53 random bits.

</div>
</article>

<article class="doc-entry" id="v-int32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int32</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-int32" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

A uniform non-negative 32-bit integer (31 random bits).

</div>
</article>

<article class="doc-entry" id="v-int32-n">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int32-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-int32-n" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

A uniform 32-bit integer in [0, n), or None when n is not positive.

</div>
</article>

<article class="doc-entry" id="v-int64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-int64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

A uniform non-negative 64-bit integer (63 random bits).

</div>
</article>

<article class="doc-entry" id="v-int64-n">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int64-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-int64-n" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

A uniform integer in [0, n), or None when n is not positive.

</div>
</article>

<article class="doc-entry" id="v-norm-float64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">norm-float64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-norm-float64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L323" title="View source at line 323">Source</a></span></div>
<div class="doc-body">

A standard normal variate (mean 0, standard deviation 1).

</div>
</article>

<article class="doc-entry" id="v-pcg-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pcg-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-PcgError" title="data/rand.PcgError">PcgError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-pcg-error-message" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

A readable description of an error.

</div>
</article>

<article class="doc-entry" id="v-pcg-marshal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pcg-marshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-pcg-marshal" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

The state encoding: "pcg:" and the two halves big-endian (20 bytes).

</div>
</article>

<article class="doc-entry" id="v-pcg-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pcg-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code><span class="doc-sig-links"><a href="#v-pcg-new" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

A PCG generator from two seed words (the state's high and low halves).

</div>
</article>

<article class="doc-entry" id="v-pcg-seed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pcg-seed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code><span class="doc-sig-links"><a href="#v-pcg-seed" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

The generator reseeded with two words (the same as a new generator).

</div>
</article>

<article class="doc-entry" id="v-pcg-uint64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pcg-uint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a>)</code><span class="doc-sig-links"><a href="#v-pcg-uint64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

The next 64-bit value and generator.

</div>
</article>

<article class="doc-entry" id="v-pcg-unmarshal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pcg-unmarshal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-PcgError" title="data/rand.PcgError">PcgError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code><span class="doc-sig-links"><a href="#v-pcg-unmarshal" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

A generator from its encoding.

</div>
</article>

<article class="doc-entry" id="v-perm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">perm</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-perm" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

A random permutation of 0 .. n-1.

</div>
</article>

<article class="doc-entry" id="v-shuffle">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shuffle</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-shuffle" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

The list's elements in a uniformly random order (the same order rand-perm's indices give).

</div>
</article>

<article class="doc-entry" id="v-uint32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint32</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-uint32" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

A uniform 32-bit value (the draw's high half).

</div>
</article>

<article class="doc-entry" id="v-uint32-n">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint32-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-uint32-n" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

A uniform 32-bit value in [0, n), or None when n is 0.

</div>
</article>

<article class="doc-entry" id="v-uint64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-uint64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

A uniform 64-bit value.

</div>
</article>

<article class="doc-entry" id="v-uint64-n">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint64-n</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-uint64-n" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

A uniform value in [0, n), or None when n is 0.

</div>
</article>

<article class="doc-entry" id="v-zipf-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zipf-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Zipf" title="data/rand.Zipf">Zipf</a></code><span class="doc-sig-links"><a href="#v-zipf-new" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L402" title="View source at line 402">Source</a></span></div>
<div class="doc-body">

The distribution for s > 1 and v >= 1 (None otherwise) over [0, imax].

</div>
</article>

<article class="doc-entry" id="v-zipf-uint64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zipf-uint64</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">s</span>. (<span class="tok-variable">src</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <span class="tok-variable">s</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Zipf" title="data/rand.Zipf">Zipf</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">s</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <span class="tok-variable">s</span>)</code><span class="doc-sig-links"><a href="#v-zipf-uint64" title="Permalink">#</a><a href="/packages/stdlib/data/rand/source/#L417" title="View source at line 417">Source</a></span></div>
<div class="doc-body">

A Zipf-distributed integer, by rejection-inversion.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Source_ChaCha8"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/chacha8/#t-ChaCha8" title="data/chacha8.ChaCha8">ChaCha8</a></code> <span class="doc-inst-meta">Implicit · <code>data/rand.Source_ChaCha8</code></span><div class="doc-child-prose">ChaCha8 as a source.</div></li>
<li id="i-Source_Pcg"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#c-Source" title="data/rand.Source">Source</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/rand/#t-Pcg" title="data/rand.Pcg">Pcg</a></code> <span class="doc-inst-meta">Implicit · <code>data/rand.Source_Pcg</code></span><div class="doc-child-prose">PCG as a source.</div></li>
</ul>
