# net/http/hpack/huffman

RFC 7541 Appendix B Canonical Huffman Codec & 2-Level 4-Bit Nibble DFA Decoder.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/hpack/huffman</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/hpack/huffman/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/hpack/huffman">Search module</a><a href="/reference-sources/net/http/hpack/huffman.cinch" download="huffman.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/core](../../../data/core.md), [data/machine](../../../data/machine.md), [engine/types](../../../engine/types.md), [prim/atomic](../../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

RFC 7541 Appendix B Canonical Huffman Codec & 2-Level 4-Bit Nibble DFA Decoder.

Architecture & zero-allocation contract:
  * Complete RFC 7541 Appendix B 256-symbol canonical Huffman code table
    (exact 5..30-bit codes + EOS symbol `256` = `0x3fffffff`).
  * `hpack-huffman-table-new` allocates a single 4 KiB-aligned DMA slab
    holding:
      +0     .. +2047  : 256-entry `(code :: U32, bits :: U32)` encoder table (2 KiB)
      +2048  .. +18431 : 256-state x 16-nibble `U32` DFA decode table (16 KiB)
      +18432 .. +20735 : one-time build scratch (binary trie + accept flags)
  * Hot-path encoding (`hpack-huffman-encode-len`, `hpack-huffman-encode-raw`)
    uses a 64-bit bit accumulator directly into raw DMA memory (`#[no-alloc]`).
  * Hot-path decoding (`hpack-huffman-decode-raw`) executes a 2-level 4-bit
    nibble DFA (high nibble -> low nibble per byte) directly over the flat
    16 KiB L1-resident table (`#[no-alloc]`) and strictly enforces RFC 7541 §5.2:
      - Rejects EOS (`256`) appearing anywhere in the stream (`huff-err-eos`).
      - Rejects non-1 padding bits at end of stream (`huff-err-padding`).
      - Rejects padding strictly longer than 7 bits (`huff-err-padding`).

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-HpackHuffmanResult">HpackHuffmanResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HpackHuffmanResult</strong></code></li><li><a class="syn-name" href="#t-Table">Table</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code></li><li><a class="syn-name" href="#v-huff-err-buf-overflow">huff-err-buf-overflow</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huff-err-buf-overflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huff-err-eos">huff-err-eos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huff-err-eos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huff-err-invalid-table">huff-err-invalid-table</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huff-err-invalid-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huff-err-padding">huff-err-padding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huff-err-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huff-ok">huff-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huff-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huffman-code">huffman-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huffman-decode-raw">huffman-decode-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-decode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-HpackHuffmanResult" title="net/http/hpack/huffman.HpackHuffmanResult">HpackHuffmanResult</a></code></li><li><a class="syn-name" href="#v-huffman-encode-len">huffman-encode-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-encode-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huffman-encode-len-pure">huffman-encode-len-pure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-encode-len-pure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huffman-encode-raw">huffman-encode-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-encode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-HpackHuffmanResult" title="net/http/hpack/huffman.HpackHuffmanResult">HpackHuffmanResult</a></code></li><li><a class="syn-name" href="#v-huffman-entry">huffman-entry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-huffman-eos-code">huffman-eos-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-eos-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-huffman-eos-len">huffman-eos-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-eos-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-huffman-len">huffman-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">huffman-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-table-destroy">table-destroy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-table-new">table-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a></code></li><li><a class="syn-name" href="#v-table-valid">table-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">table-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-HpackHuffmanResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">HpackHuffmanResult</strong></code><span class="doc-sig-links"><a href="#t-HpackHuffmanResult" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

8-byte POD result from `hpack-huffman-encode-raw` / `hpack-huffman-decode-raw`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-HpackHuffmanResult"><code><strong class="tok-constructor">HpackHuffmanResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-HpackHuffmanResult" title="net/http/hpack/huffman.HpackHuffmanResult">HpackHuffmanResult</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">hr-status</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">hr-len</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Table">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Table</strong></code><span class="doc-sig-links"><a href="#t-Table" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

16-byte POD handle to the precomputed 4 KiB-aligned DMA Huffman tables.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Table"><code><strong class="tok-constructor">Table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slab-addr</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">slab-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-huff-err-buf-overflow">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huff-err-buf-overflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huff-err-buf-overflow" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L66" title="View source at line 66">Source</a></span></div>
</article>

<article class="doc-entry" id="v-huff-err-eos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huff-err-eos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huff-err-eos" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L71" title="View source at line 71">Source</a></span></div>
</article>

<article class="doc-entry" id="v-huff-err-invalid-table">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huff-err-invalid-table</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huff-err-invalid-table" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L61" title="View source at line 61">Source</a></span></div>
</article>

<article class="doc-entry" id="v-huff-err-padding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huff-err-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huff-err-padding" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L76" title="View source at line 76">Source</a></span></div>
</article>

<article class="doc-entry" id="v-huff-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huff-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huff-ok" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L56" title="View source at line 56">Source</a></span></div>
</article>

<article class="doc-entry" id="v-huffman-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huffman-code" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

Return the canonical Huffman code (LSB-aligned, 5..30 bits) for byte `s`.

</div>
</article>

<article class="doc-entry" id="v-huffman-decode-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-decode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-HpackHuffmanResult" title="net/http/hpack/huffman.HpackHuffmanResult">HpackHuffmanResult</a></code><span class="doc-sig-links"><a href="#v-huffman-decode-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L838" title="View source at line 838">Source</a></span></div>
<div class="doc-body">

Decode RFC 7541 Huffman-encoded bytes `[src, src + src-len)` directly into
raw DMA `[dst, dst + dst-cap)` using the 2-level 4-bit nibble DFA (`#[no-alloc]`).
Strictly enforces RFC 7541 §5.2 (rejects EOS, non-1 padding, and padding > 7 bits).

</div>
</article>

<article class="doc-entry" id="v-huffman-encode-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-encode-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huffman-encode-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L658" title="View source at line 658">Source</a></span></div>
<div class="doc-body">

Compute the exact RFC 7541 Huffman-encoded byte length for `[src, src + len)`
using the precomputed flat DMA table (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-huffman-encode-len-pure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-encode-len-pure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huffman-encode-len-pure" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L676" title="View source at line 676">Source</a></span></div>
<div class="doc-body">

Compute the exact RFC 7541 Huffman-encoded byte length without a table handle (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-huffman-encode-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-encode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-HpackHuffmanResult" title="net/http/hpack/huffman.HpackHuffmanResult">HpackHuffmanResult</a></code><span class="doc-sig-links"><a href="#v-huffman-encode-raw" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L774" title="View source at line 774">Source</a></span></div>
<div class="doc-body">

RFC 7541 Huffman-encode raw DMA bytes `[src, src + src-len)` directly into
`[dst, dst + dst-cap)` using a 64-bit bit accumulator (`#[no-alloc]`).

</div>
</article>

<article class="doc-entry" id="v-huffman-entry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-huffman-entry" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L464" title="View source at line 464">Source</a></span></div>
<div class="doc-body">

Return packed `(bitlen << 32) | code` for RFC 7541 Appendix B symbol `s`.

</div>
</article>

<article class="doc-entry" id="v-huffman-eos-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-eos-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-huffman-eos-code" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L81" title="View source at line 81">Source</a></span></div>
</article>

<article class="doc-entry" id="v-huffman-eos-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-eos-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-huffman-eos-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L86" title="View source at line 86">Source</a></span></div>
</article>

<article class="doc-entry" id="v-huffman-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">huffman-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-huffman-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L486" title="View source at line 486">Source</a></span></div>
<div class="doc-body">

Return the canonical Huffman bit length (`5..30`) for byte `s`.

</div>
</article>

<article class="doc-entry" id="v-table-destroy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-destroy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-table-destroy" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L635" title="View source at line 635">Source</a></span></div>
<div class="doc-body">

Release the 4 KiB-aligned DMA Huffman tables.

</div>
</article>

<article class="doc-entry" id="v-table-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-new</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a></code><span class="doc-sig-links"><a href="#v-table-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L620" title="View source at line 620">Source</a></span></div>
<div class="doc-body">

Allocate and precompute the 4 KiB-aligned DMA Huffman encode + 2-level
4-bit nibble DFA decode tables (once per worker / codec).
Check validity with `hpack-huffman-table-valid`.

</div>
</article>

<article class="doc-entry" id="v-table-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">table-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/huffman/#t-Table" title="net/http/hpack/huffman.Table">Table</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-table-valid" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/huffman/source/#L159" title="View source at line 159">Source</a></span></div>
</article>
