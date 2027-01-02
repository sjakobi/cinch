# text/utf8

Raw UTF-8 and immutable-text decoding, validation, scalar counts, replacement encoding and checked atomic buffer writes.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/utf8</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/utf8/source/">View source</a><a href="/packages/search/?q=%2Btext/utf8">Search module</a><a href="/reference-sources/text/utf8.cinch" download="utf8.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes/utf8](../data/bytes/utf8.md), [data/char](../data/char.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/string](../data/string.md).

<details class="doc-synopsis"><summary>Synopsis (35 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Status">Status</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Status</strong></code></li><li><a class="syn-name" href="#t-Step">Step</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Step</strong></code></li><li><a class="syn-name" href="#v-append-rune">append-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-count">count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-count-between">count-between</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count-between</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-count-text">count-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">count-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decode-at">decode-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-decode-between">decode-between</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-between</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-encode-into">encode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encode-rune">encode-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-end-step">end-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">end-step</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-first">first</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-first-invalid">first-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">first-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-first-text">first-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">first-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-full-rune">full-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">full-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-full-rune-text">full-rune-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">full-rune-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-last">last</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-last-before">last-before</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">last-before</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-last-text">last-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">last-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-max-rune">max-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-max-width">max-width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-repair">repair</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">repair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-repair-each">repair-each</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">repair-each</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-replace-invalid">replace-invalid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">replace-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-rune-error">rune-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rune-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-rune-length">rune-length</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rune-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-rune-self">rune-self</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rune-self</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rune-start">rune-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rune-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-scalar-step">scalar-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scalar-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code></li><li><a class="syn-name" href="#v-step-char">step-char</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-step-status">step-status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Status" title="data/bytes/utf8.Status">Status</a></code></li><li><a class="syn-name" href="#v-step-width">step-width</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-valid">valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-valid-rune">valid-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">valid-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-valid-text">valid-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">valid-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Status">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Status</strong></code><span class="doc-sig-links"><a href="#t-Status" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

Whether a decoding position is valid, malformed, exactly at the end, or beyond the buffer.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-End"><code><strong class="tok-constructor">End</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Status" title="data/bytes/utf8.Status">Status</a></code><div class="doc-child-prose">Exactly the empty suffix; no input was consumed.</div></li><li id="k-Valid"><code><strong class="tok-constructor">Valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Status" title="data/bytes/utf8.Status">Status</a></code><div class="doc-child-prose">One shortest-form scalar encoding was consumed.</div></li><li id="k-Invalid"><code><strong class="tok-constructor">Invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Status" title="data/bytes/utf8.Status">Status</a></code><div class="doc-child-prose">One malformed byte was consumed as U+FFFD, including a truncated encoding.</div></li><li id="k-OutOfBounds"><code><strong class="tok-constructor">OutOfBounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Status" title="data/bytes/utf8.Status">Status</a></code><div class="doc-child-prose">The requested offset is greater than the byte length; no input was consumed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Step">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Step</strong></code><span class="doc-sig-links"><a href="#t-Step" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

A decoded scalar, exact consumed byte width and explicit position status.

</div>
</article>

# Values

<article class="doc-entry" id="v-append-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-rune" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L523" title="View source at line 523">Source</a></span></div>
<div class="doc-body">

Append one encoded numeric rune to a fresh copy of arbitrary source bytes.

</div>
</article>

<article class="doc-entry" id="v-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-count" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L443" title="View source at line 443">Source</a></span></div>
<div class="doc-body">

Count scalars with exact one-byte progress on all malformed input and 16-byte SIMD ASCII blocks.

</div>
</article>

<article class="doc-entry" id="v-count-between">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count-between</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-count-between" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L453" title="View source at line 453">Source</a></span></div>
<div class="doc-body">

Count decoded scalars in the half-open byte span [start,end), without copying.
Bounds are absolute owner offsets. Return None if start > end or end exceeds
buffer length; valid empty spans return Some 0. Each malformed or truncated
byte counts as one replacement scalar, including a continuation at start.
SIMD/SWAR ASCII blocks and exact scalar fringes never read outside the span.

</div>
</article>

<article class="doc-entry" id="v-count-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">count-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-count-text" title="Permalink">#</a><a href="/packages/stdlib/text/utf8/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

Count scalars using the sealed-valid text counter without copying its UTF-8 backing.

</div>
</article>

<article class="doc-entry" id="v-decode-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-decode-at" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Decode at a byte offset; a malformed nonempty suffix always consumes exactly one byte.

</div>
</article>

<article class="doc-entry" id="v-decode-between">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-between</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-decode-between" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L263" title="View source at line 263">Source</a></span></div>
<div class="doc-body">

Decode at an absolute owner offset within the half-open byte span [start,end).
Invalid bounds (start > end or end > buffer length), positions before start,
and positions beyond end return Utf8OutOfBounds with zero width and U+FFFD.
A valid at == end returns Utf8End, including an empty span. The span is decoded
independently: a leading continuation or encoding truncated by end consumes
exactly one byte as Utf8Invalid. No byte outside the span is read or copied.

</div>
</article>

<article class="doc-entry" id="v-encode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encode-into" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L513" title="View source at line 513">Source</a></span></div>
<div class="doc-body">

Encode into an existing buffer, returning written width; insufficient capacity or an invalid offset writes nothing.

</div>
</article>

<article class="doc-entry" id="v-encode-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-rune" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L518" title="View source at line 518">Source</a></span></div>
<div class="doc-body">

Encode a numeric rune into fresh bytes, replacing invalid scalar inputs with U+FFFD.

</div>
</article>

<article class="doc-entry" id="v-end-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">end-step</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-end-step" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L599" title="View source at line 599">Source</a></span></div>
<div class="doc-body">

Construct the empty-suffix observation without allocating or exposing a byte buffer.

</div>
</article>

<article class="doc-entry" id="v-first">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">first</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-first" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L271" title="View source at line 271">Source</a></span></div>
<div class="doc-body">

Decode the first scalar or one malformed byte; an empty buffer has Utf8End status.

</div>
</article>

<article class="doc-entry" id="v-first-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">first-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-first-invalid" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L361" title="View source at line 361">Source</a></span></div>
<div class="doc-body">

Locate the first malformed byte, preserving end as None and never copying input.

</div>
</article>

<article class="doc-entry" id="v-first-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">first-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-first-text" title="Permalink">#</a><a href="/packages/stdlib/text/utf8/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

Observe the first scalar and exact encoded width; empty text returns Utf8End with zero width.

</div>
</article>

<article class="doc-entry" id="v-full-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">full-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-full-rune" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L462" title="View source at line 462">Source</a></span></div>
<div class="doc-body">

Whether a nonempty prefix already determines a decoding step, valid or malformed.
A potentially valid but incomplete sequence is false; an already invalid prefix is true.

</div>
</article>

<article class="doc-entry" id="v-full-rune-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">full-rune-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-full-rune-text" title="Permalink">#</a><a href="/packages/stdlib/text/utf8/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Whether valid immutable text contains a complete first scalar; this is exactly nonemptiness.

</div>
</article>

<article class="doc-entry" id="v-last">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-last" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

Decode the final scalar or one final malformed byte; empty input has Utf8End status.

</div>
</article>

<article class="doc-entry" id="v-last-before">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">last-before</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-last-before" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

Decode immediately before a byte offset; malformed endings consume exactly the final byte.

</div>
</article>

<article class="doc-entry" id="v-last-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">last-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-last-text" title="Permalink">#</a><a href="/packages/stdlib/text/utf8/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Observe the last scalar with a bounded reverse scan; empty text returns Utf8End with zero width.

</div>
</article>

<article class="doc-entry" id="v-max-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-rune" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

The greatest Unicode code point, which is a valid scalar.

</div>
</article>

<article class="doc-entry" id="v-max-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-width" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Maximum bytes in a scalar's shortest UTF-8 encoding.

</div>
</article>

<article class="doc-entry" id="v-repair">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">repair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-repair" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L580" title="View source at line 580">Source</a></span></div>
<div class="doc-body">

Replace each maximal run of malformed bytes with one arbitrary byte replacement; output is always fresh.

</div>
</article>

<article class="doc-entry" id="v-repair-each">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">repair-each</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-repair-each" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L584" title="View source at line 584">Source</a></span></div>
<div class="doc-body">

Replace every malformed byte separately, retaining exact one-byte decoding progress; output is always fresh.

</div>
</article>

<article class="doc-entry" id="v-replace-invalid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">replace-invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-replace-invalid" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L588" title="View source at line 588">Source</a></span></div>
<div class="doc-body">

Repair every malformed byte as U+FFFD, producing fresh valid UTF-8 bytes.

</div>
</article>

<article class="doc-entry" id="v-rune-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rune-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-rune-error" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

The scalar emitted for a malformed byte or invalid numeric encoding input.

</div>
</article>

<article class="doc-entry" id="v-rune-length">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rune-length</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-rune-length" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L474" title="View source at line 474">Source</a></span></div>
<div class="doc-body">

Return the exact encoded byte width, or None for an invalid numeric rune.

</div>
</article>

<article class="doc-entry" id="v-rune-self">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rune-self</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rune-self" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

The first byte requiring a multibyte encoding.

</div>
</article>

<article class="doc-entry" id="v-rune-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rune-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rune-start" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

Test whether a byte can start an encoding, including malformed leading bytes.

</div>
</article>

<article class="doc-entry" id="v-scalar-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scalar-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a></code><span class="doc-sig-links"><a href="#v-scalar-step" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L593" title="View source at line 593">Source</a></span></div>
<div class="doc-body">

Construct a valid decoding observation for one scalar, deriving its unique encoded width.
Callers cannot provide inconsistent status or width metadata.

</div>
</article>

<article class="doc-entry" id="v-step-char">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-step-char" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Observe the decoded scalar, or U+FFFD for an invalid/end/out-of-bounds step.

</div>
</article>

<article class="doc-entry" id="v-step-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Status" title="data/bytes/utf8.Status">Status</a></code><span class="doc-sig-links"><a href="#v-step-status" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Observe whether the position represents valid input, a malformed byte, end, or an invalid offset.

</div>
</article>

<article class="doc-entry" id="v-step-width">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-width</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/utf8/#t-Step" title="data/bytes/utf8.Step">Step</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-step-width" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Observe consumed bytes: one through four for valid input, one for malformed input, zero at end or beyond.

</div>
</article>

<article class="doc-entry" id="v-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-valid" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L382" title="View source at line 382">Source</a></span></div>
<div class="doc-body">

Whether every byte participates in a shortest-form scalar encoding; empty input is valid.
Use Keiser–Lemire bulk validation (https://arxiv.org/abs/2010.03090)
for long buffers on 64-bit targets. The native UTF-8 ABI takes a 64-bit
pointer word; 32-bit code uses the portable scanner.

</div>
</article>

<article class="doc-entry" id="v-valid-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">valid-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-valid-rune" title="Permalink">#</a><a href="/packages/stdlib/data/bytes/utf8/source/#L470" title="View source at line 470">Source</a></span></div>
<div class="doc-body">

Whether a numeric rune is a Unicode scalar; negatives, surrogates and values above U+10FFFF are false.

</div>
</article>

<article class="doc-entry" id="v-valid-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">valid-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-valid-text" title="Permalink">#</a><a href="/packages/stdlib/text/utf8/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Every value of String is valid UTF-8; malformed arbitrary input is represented by Bytes.

</div>
</article>
