# net/http/qpack/static-table

Complete RFC 9204 Appendix A QPACK 99-entry static table (0-indexed: 0..98) with O(1) `#[no-alloc]` bidirectional `net/http/types/known-header` mapping, zero-copy DMA name/value writers, and exact `(name + value)` fast matchers.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/qpack/static-table</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/qpack/static-table/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/qpack/static-table">Search module</a><a href="/reference-sources/net/http/qpack/static-table.cinch" download="static-table.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/core](../../../data/core.md), [data/machine](../../../data/machine.md), [data/string](../../../data/string.md), [net/http/types](../types.md), [prim/atomic](../../../prim/atomic.md).

<details class="doc-notes"><summary>Module notes</summary>

Complete RFC 9204 Appendix A QPACK 99-entry static table (0-indexed: 0..98)
with O(1) `#[no-alloc]` bidirectional `Net.Http.Types.KnownHeader` mapping,
zero-copy DMA name/value writers, and exact `(name + value)` fast matchers.

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-match-exact">match-exact</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-exact</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-match-name">match-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-match-none">match-none</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">match-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-count">static-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-from-known">static-from-known</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-from-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-is-sensitive">static-is-sensitive</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-is-sensitive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-static-is-sensitive-dma">static-is-sensitive-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-is-sensitive-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-static-is-valid">static-is-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-static-known-header">static-known-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-known-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-match-exact-by-name-dma">static-match-exact-by-name-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-match-exact-by-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-match-exact-fast-dma">static-match-exact-fast-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-match-exact-fast-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-match-known-exact-dma">static-match-known-exact-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-match-known-exact-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-match-name-dma">static-match-name-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-match-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-match-pair-dma">static-match-pair-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-match-pair-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-static-name">static-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-static-name-len">static-name-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-name-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-none">static-none</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-static-value">static-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-static-value-len">static-value-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-value-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-write-name-dma">static-write-name-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-write-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-static-write-value-dma">static-write-value-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">static-write-value-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-match-exact">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-exact</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-match-exact" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L195" title="View source at line 195">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-match-name" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L190" title="View source at line 190">Source</a></span></div>
</article>

<article class="doc-entry" id="v-match-none">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">match-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-match-none" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L185" title="View source at line 185">Source</a></span></div>
</article>

<article class="doc-entry" id="v-static-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-count" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L175" title="View source at line 175">Source</a></span></div>
</article>

<article class="doc-entry" id="v-static-from-known">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-from-known</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-from-known" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L736" title="View source at line 736">Source</a></span></div>
<div class="doc-body">

Map `Net.Http.Types.KnownHeader` (`0..60`) to its canonical first RFC 9204
QPACK static index (`0..98`), or `qpack-static-none` (`255`) if absent.

</div>
</article>

<article class="doc-entry" id="v-static-is-sensitive">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-is-sensitive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-static-is-sensitive" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L805" title="View source at line 805">Source</a></span></div>
<div class="doc-body">

True when QPACK static index `idx` is a high-entropy sensitive credential
header (`cookie`, `set-cookie`, `authorization`) that must use `N=1` never-indexed.

</div>
</article>

<article class="doc-entry" id="v-static-is-sensitive-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-is-sensitive-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-static-is-sensitive-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L812" title="View source at line 812">Source</a></span></div>
<div class="doc-body">

True when a header (by `KnownHeader` ID or raw DMA name) is sensitive
(`authorization`, `cookie`, `set-cookie`, `proxy-authorization`).

</div>
</article>

<article class="doc-entry" id="v-static-is-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-is-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-static-is-valid" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L200" title="View source at line 200">Source</a></span></div>
</article>

<article class="doc-entry" id="v-static-known-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-known-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-known-header" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L629" title="View source at line 629">Source</a></span></div>
<div class="doc-body">

Map RFC 9204 static table index `0..98` to `Net.Http.Types.KnownHeader` (`0..60`),
or `hdr-unknown` (`255`) for QPACK-only static headers.

</div>
</article>

<article class="doc-entry" id="v-static-match-exact-by-name-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-match-exact-by-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-match-exact-by-name-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L1552" title="View source at line 1552">Source</a></span></div>
<div class="doc-body">

Given any valid QPACK static index `name-idx` (`0..98`) identifying the
header name, match the exact case-sensitive value at `[val-addr, val-addr + val-len)`
across all 99 RFC 9204 static entries. Returns exact index `0..98` or `255`.

</div>
</article>

<article class="doc-entry" id="v-static-match-exact-fast-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-match-exact-fast-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-match-exact-fast-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L1773" title="View source at line 1773">Source</a></span></div>
<div class="doc-body">

Inline fast-path exact matcher for the hottest canonical QPACK static
header names (`:authority`, `:path`, `:method`, `:scheme`, `:status`,
`accept`, `content-length`), falling back to `qpack-static-match-exact-by-name-dma`.

</div>
</article>

<article class="doc-entry" id="v-static-match-known-exact-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-match-known-exact-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-match-known-exact-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L1808" title="View source at line 1808">Source</a></span></div>
<div class="doc-body">

Given a `Net.Http.Types.KnownHeader` ID (`0..60`) and value DMA slice,
return the exact RFC 9204 static index (`0..98`) or `255`.

</div>
</article>

<article class="doc-entry" id="v-static-match-name-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-match-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-match-name-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L1495" title="View source at line 1495">Source</a></span></div>
<div class="doc-body">

Match an ASCII header name at raw DMA `[addr, addr + len)` case-insensitively
across all 52 distinct header names in the RFC 9204 static table.
Returns the canonical first QPACK static index (`0..98`), or `255` if absent.

</div>
</article>

<article class="doc-entry" id="v-static-match-pair-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-match-pair-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-static-match-pair-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L1818" title="View source at line 1818">Source</a></span></div>
<div class="doc-body">

Match `(name, value)` DMA slices against the RFC 9204 static table in one call.
Returns packed `U16`: `(qpack-match-exact << 8) | idx` on exact match,
`(qpack-match-name << 8) | name-idx` on name-only match, or `0` on miss.

</div>
</article>

<article class="doc-entry" id="v-static-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-static-name" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

Return the canonical lowercase header name for RFC 9204 static index `0..98`,
or `""` if out of range (immortal `rc == 0` string literal).

</div>
</article>

<article class="doc-entry" id="v-static-name-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-name-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-name-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L417" title="View source at line 417">Source</a></span></div>
<div class="doc-body">

Exact byte length of the static entry name for `0..98`, or `0` if invalid.

</div>
</article>

<article class="doc-entry" id="v-static-none">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-none</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-static-none" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L180" title="View source at line 180">Source</a></span></div>
</article>

<article class="doc-entry" id="v-static-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-static-value" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L312" title="View source at line 312">Source</a></span></div>
<div class="doc-body">

Return the canonical header value for RFC 9204 static index `0..98`,
or `""` if empty or out of range (immortal `rc == 0` string literal).

</div>
</article>

<article class="doc-entry" id="v-static-value-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-value-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-value-len" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L522" title="View source at line 522">Source</a></span></div>
<div class="doc-body">

Exact byte length of the static entry value for `0..98`, or `0` if empty/invalid.

</div>
</article>

<article class="doc-entry" id="v-static-write-name-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-write-name-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-write-name-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L1149" title="View source at line 1149">Source</a></span></div>
<div class="doc-body">

Write the static header name for `idx` (`0..98`) into DMA `[base+pos, base+cap)`.
Returns new `pos`, or `cap + 1` on invalid index or buffer overflow.

</div>
</article>

<article class="doc-entry" id="v-static-write-value-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">static-write-value-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-static-write-value-dma" title="Permalink">#</a><a href="/packages/stdlib/net/http/qpack/static-table/source/#L1428" title="View source at line 1428">Source</a></span></div>
<div class="doc-body">

Write the static header value for `idx` (`0..98`) into DMA `[base+pos, base+cap)`.
Returns new `pos`, or `cap + 1` on invalid index or buffer overflow.

</div>
</article>
