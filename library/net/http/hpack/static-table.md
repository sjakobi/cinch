# net/http/hpack/static-table

RFC 7541 Appendix A 61-entry HPACK Static Table with O(1) `#[no-alloc]` mapping to/from `net/http/types/known-header`, zero-allocation DMA serialization of static header names and values, fast exact `(name, value)` matching for common pseudo-headers and `accept-encoding`, and high-entropy sensitive header classification (`Authorization`, `Cookie`, `Set-Cookie`, `Proxy-Authorization`).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/hpack/static-table</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/hpack/static-table/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/hpack/static-table">Search module</a><a href="/reference-sources/net/http/hpack/static-table.cinch" download="static-table.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/core](../../../data/core.md), [data/machine](../../../data/machine.md), [net/http/types](../types.md), [prim/atomic](../../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

RFC 7541 Appendix A 61-entry HPACK Static Table with O(1) `#[no-alloc]`
mapping to/from `Net.Http.Types.KnownHeader`, zero-allocation DMA serialization
of static header names and values, fast exact `(name, value)` matching for
common pseudo-headers and `accept-encoding`, and high-entropy sensitive header
classification (`Authorization`, `Cookie`, `Set-Cookie`, `Proxy-Authorization`).

</details>

<details class="doc-synopsis" open><summary>Synopsis (17 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-StaticMatch">StaticMatch</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StaticMatch</strong></code></li><li><a class="syn-name" href="#v-classify-name-fast-dma">classify-name-fast-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">classify-name-fast-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-is-sensitive-known">is-sensitive-known</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-sensitive-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-sensitive-name-dma">is-sensitive-name-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-sensitive-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-match-dma">match-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code></li><li><a class="syn-name" href="#v-match-known-dma">match-known-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-known-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code></li><li><a class="syn-name" href="#v-match-make">match-make</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code></li><li><a class="syn-name" href="#v-match-none">match-none</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-none</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code></li><li><a class="syn-name" href="#v-static-from-known">static-from-known</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-from-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-name">static-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-static-name-len">static-name-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-name-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-table-len">static-table-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-table-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-to-known">static-to-known</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-to-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-value">static-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-static-value-len">static-value-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-value-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-write-name-dma">static-write-name-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-write-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-write-value-dma">static-write-value-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-write-value-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-StaticMatch">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StaticMatch</strong></code><span class="doc-sig-links"><a href="#t-StaticMatch" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

8-byte POD result from static table lookup:
  * `sm-index`: RFC 7541 static index (`1..61`), or `0` if not found.
  * `sm-exact`: `1` if both name and value matched, `0` if name-only or miss.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StaticMatch"><code><strong class="tok-constructor">StaticMatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">sm-index</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">sm-exact</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">sm-pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">sm-pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-classify-name-fast-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">classify-name-fast-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-classify-name-fast-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L700" title="View source at line 700">Source</a></span></div>
<div class="doc-body">

Single-pass fast lowercase header-name classifier for HPACK encoding.
Returns packed `U32`:
  bits 0..7   : `KnownHeader` ID (`0..60`, or `hdr-unknown = 255`)
  bit 8       : `1` if sensitive (`Authorization`, `Cookie`, `Set-Cookie`, `Proxy-Authorization`)
  bit 16      : `1` if guaranteed all-lowercase (eligible for HPACK static table match)

</div>
</article>

<article class="doc-entry" id="v-is-sensitive-known">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-sensitive-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-sensitive-known" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L762" title="View source at line 762">Source</a></span></div>
<div class="doc-body">

High-entropy / credential header classification for automatic RFC 7541
§6.2.3 Never-Indexed policy (`Authorization`, `Cookie`, `Set-Cookie`,
`Proxy-Authorization`).

</div>
</article>

<article class="doc-entry" id="v-is-sensitive-name-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-sensitive-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-sensitive-name-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L773" title="View source at line 773">Source</a></span></div>
<div class="doc-body">

Check whether raw DMA header name `[name-addr, name-addr + name-len)` is a
high-entropy / credential header (`Authorization`, `Cookie`, `Set-Cookie`,
`Proxy-Authorization`, case-insensitively).

</div>
</article>

<article class="doc-entry" id="v-match-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code><span class="doc-sig-links"><a href="#v-match-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L751" title="View source at line 751">Source</a></span></div>
<div class="doc-body">

O(1) `#[no-alloc]` static table lookup from raw lowercase DMA name and value.

</div>
</article>

<article class="doc-entry" id="v-match-known-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-known-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code><span class="doc-sig-links"><a href="#v-match-known-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L622" title="View source at line 622">Source</a></span></div>
<div class="doc-body">

O(1) `#[no-alloc]` static table lookup given a `KnownHeader` ID and raw
DMA header value `[val-addr, val-addr + val-len)`.
Returns exact match (`sm-exact == 1`) for `:method`, `:scheme`, `:path`,
`:status`, `accept-encoding`, and empty-value static entries; name-only
match (`sm-exact == 0`) otherwise; or `sm-index == 0` if not in HPACK static table.

</div>
</article>

<article class="doc-entry" id="v-match-make">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-make</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code><span class="doc-sig-links"><a href="#v-match-make" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L182" title="View source at line 182">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-none">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-none</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/hpack/static-table/#t-StaticMatch" title="net/http/hpack/static-table.StaticMatch">StaticMatch</a></code><span class="doc-sig-links"><a href="#v-match-none" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L177" title="View source at line 177">Source</a></span></div>
</article>

<article class="doc-entry" id="v-static-from-known">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-from-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-from-known" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L193" title="View source at line 193">Source</a></span></div>
<div class="doc-body">

Map a `Net.Http.Types.KnownHeader` ID (`0..60`) to its primary RFC 7541
HPACK static table index (`1..61`), or `0` if absent from HPACK static table.

</div>
</article>

<article class="doc-entry" id="v-static-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-static-name" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Return the exact RFC 7541 Appendix A header name for static index `1..61`
as an immortal (`rc == 0`) string literal, or `""` if out of range.

</div>
</article>

<article class="doc-entry" id="v-static-name-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-name-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-name-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Exact byte length of static entry `idx`'s name (`0` if out of range).
Lowered by LLVM to a single `.rodata` LUT load.

</div>
</article>

<article class="doc-entry" id="v-static-table-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-table-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-table-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Number of entries in the RFC 7541 Appendix A HPACK static table (`1..61`).

</div>
</article>

<article class="doc-entry" id="v-static-to-known">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-to-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-to-known" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

Map an RFC 7541 HPACK static table index (`1..61`) to its canonical
`Net.Http.Types.KnownHeader` ID (`0..59`), or `hdr-unknown` (`255`) if invalid.
Lowered by LLVM to a single `.rodata` LUT load.

</div>
</article>

<article class="doc-entry" id="v-static-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-static-value" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L282" title="View source at line 282">Source</a></span></div>
<div class="doc-body">

Return the exact RFC 7541 Appendix A header value for static index `1..61`
as an immortal (`rc == 0`) string literal (`""` for empty-value entries).

</div>
</article>

<article class="doc-entry" id="v-static-value-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-value-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-value-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Exact byte length of static entry `idx`'s value (`0` if empty or invalid).

</div>
</article>

<article class="doc-entry" id="v-static-write-name-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-write-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-write-name-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L570" title="View source at line 570">Source</a></span></div>
<div class="doc-body">

Write static entry `idx`'s wire name into DMA `[dst, dst + cap)`.
Returns bytes written on success, or `wrapping-add-u32 cap 1` on invalid index or overflow.

</div>
</article>

<article class="doc-entry" id="v-static-write-value-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-write-value-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-write-value-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/hpack/static-table/source/#L582" title="View source at line 582">Source</a></span></div>
<div class="doc-body">

Write static entry `idx`'s value into DMA `[dst, dst + cap)`.
Returns bytes written (`0` for empty-value entries) on success, or
`wrapping-add-u32 cap 1` on invalid index or overflow.

</div>
</article>
