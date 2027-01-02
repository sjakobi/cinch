# net/quic/varint

Zero-allocation RFC 9000 section 16 variable-length integer codec (`net/quic/varint`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/quic/varint</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/quic/varint/source/">View source</a><a href="/packages/search/?q=%2Bnet/quic/varint">Search module</a><a href="/reference-sources/net/quic/varint.cinch" download="varint.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/core](../../data/core.md), [data/machine](../../data/machine.md), [prim/atomic](../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Zero-allocation RFC 9000 section 16 variable-length integer codec (`Net.Quic.Varint`).

Operates directly over raw DMA buffer addresses (`I64`) with `#[no-alloc]`
and unboxed `#[repr(C, value)]` return types:
  * 1-byte (`0b00`, 0 ..= 63)
  * 2-byte (`0b01`, 0 ..= 16383)
  * 4-byte (`0b10`, 0 ..= 1073741823)
  * 8-byte (`0b11`, 0 ..= 4611686018427387903 = 2^62 - 1)

Supports both minimal-width encoding (`quic-varint-encode-raw`) and fixed-width
2-byte / 4-byte encoding (`quic-varint-encode2b`, `quic-varint-encode4b`) for
length fields, as well as decoding non-minimal wire encodings per RFC 9000 §16.

</details>

<details class="doc-synopsis" open><summary>Synopsis (10 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Decoded">Decoded</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoded</strong></code></li><li><a class="syn-name" href="#v-decoded-err">decoded-err</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-err</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/varint/#t-Decoded" title="net/quic/varint.Decoded">Decoded</a></code></li><li><a class="syn-name" href="#v-decoded-ok">decoded-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/varint/#t-Decoded" title="net/quic/varint.Decoded">Decoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-varint-decode-raw">varint-decode-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-decode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/varint/#t-Decoded" title="net/quic/varint.Decoded">Decoded</a></code></li><li><a class="syn-name" href="#v-varint-encode-raw">varint-encode-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-encode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-varint-encode2b">varint-encode2b</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-encode2b</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-varint-encode4b">varint-encode4b</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-encode4b</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-varint-encode8b">varint-encode8b</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-encode8b</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-varint-len">varint-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-varint-max">varint-max</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">varint-max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Decoded">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoded</strong></code><span class="doc-sig-links"><a href="#t-Decoded" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

16-byte `#[repr(C, value)]` POD decode result (zero heap allocation).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Decoded"><code><strong class="tok-constructor">Decoded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/varint/#t-Decoded" title="net/quic/varint.Decoded">Decoded</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">val</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">consumed</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">ok</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decoded-err">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-err</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/varint/#t-Decoded" title="net/quic/varint.Decoded">Decoded</a></code><span class="doc-sig-links"><a href="#v-decoded-err" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L55" title="View source at line 55">Source</a></span></div>
</article>

<article class="doc-entry" id="v-decoded-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/varint/#t-Decoded" title="net/quic/varint.Decoded">Decoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-decoded-ok" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L60" title="View source at line 60">Source</a></span></div>
</article>

<article class="doc-entry" id="v-varint-decode-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-decode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/quic/varint/#t-Decoded" title="net/quic/varint.Decoded">Decoded</a></code><span class="doc-sig-links"><a href="#v-varint-decode-raw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Decode an RFC 9000 §16 variable-length integer at `buf-addr + off`
within a buffer of length `len`. Accepts minimal and non-minimal encodings
(e.g. `0x4025` -> `37`). Returns `VarintDecoded` with `ok == 0` on
truncation or out-of-bounds offset.

</div>
</article>

<article class="doc-entry" id="v-varint-encode-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-encode-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-varint-encode-raw" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Encode `v` in minimal RFC 9000 §16 width at `buf-addr + off` within
buffer capacity `cap`. Returns bytes written (`1`, `2`, `4`, or `8`), or
`0` on overflow (`v > 2^62 - 1`) or insufficient buffer space.

</div>
</article>

<article class="doc-entry" id="v-varint-encode2b">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-encode2b</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-varint-encode2b" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

Encode `v` (`0 <= v <= 16383`) as a fixed 2-byte QUIC varint at
`buf-addr + off` (prefix `0b01`). Returns `2` on success, or `0` on
overflow or insufficient capacity (`cap - off < 2`).

</div>
</article>

<article class="doc-entry" id="v-varint-encode4b">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-encode4b</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-varint-encode4b" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L222" title="View source at line 222">Source</a></span></div>
<div class="doc-body">

Encode `v` (`0 <= v <= 1073741823`) as a fixed 4-byte QUIC varint at
`buf-addr + off` (prefix `0b10`). Returns `4` on success, or `0` on
overflow or insufficient capacity (`cap - off < 4`).

</div>
</article>

<article class="doc-entry" id="v-varint-encode8b">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-encode8b</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-varint-encode8b" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Encode `v` (`0 <= v <= 2^62 - 1`) as a fixed 8-byte QUIC varint at
`buf-addr + off` (prefix `0b11`). Returns `8` on success, or `0` on
overflow or insufficient capacity (`cap - off < 8`).

</div>
</article>

<article class="doc-entry" id="v-varint-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-varint-len" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Return the minimal RFC 9000 §16 encoded byte length (`1`, `2`, `4`, or `8`),
or `0` if `v > 0x3FFFFFFFFFFFFFFF`.

</div>
</article>

<article class="doc-entry" id="v-varint-max">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">varint-max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-varint-max" title="Permalink">#</a><a href="/packages/stdlib/net/quic/varint/source/#L32" title="View source at line 32">Source</a></span></div>
<div class="doc-body">

Maximum representable QUIC variable-length integer (`2^62 - 1`).

</div>
</article>
