# effect/scanner

Advanced byte-stream tokenization with bounded buffers, fresh tokens and explicit checked protocol failures.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/scanner</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/scanner/source/">View source</a><a href="/packages/search/?q=%2Beffect/scanner">Search module</a><a href="/reference-sources/effect/scanner.cinch" download="scanner.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/int](../data/int.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/buffered/core](buffered/core.md), [effect/io](io.md), [effect/scanner/split](scanner/split.md), [effect/stream](stream.md).

<details class="doc-synopsis" open><summary>Synopsis (12 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Scanner">Scanner</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Scanner</strong></code></li><li><a class="syn-name" href="#v-buffer">buffer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code></li><li><a class="syn-name" href="#v-buffer-size">buffer-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffer-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error">error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a></code></li><li><a class="syn-name" href="#v-from-stream">from-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code></li><li><a class="syn-name" href="#v-max-token-size">max-token-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-token-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-next">next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a>)</code></li><li><a class="syn-name" href="#v-scanner">scanner</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scanner</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code></li><li><a class="syn-name" href="#v-split">split</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanSplit" title="effect/scanner/split.ScanSplit">ScanSplit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code></li><li><a class="syn-name" href="#v-text">text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-token">token</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Scanner">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Scanner</strong></code><span class="doc-sig-links"><a href="#t-Scanner" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

An advanced tokenizer retains its authoritative source, split capability and last token independently.

</div>
</article>

# Values

<article class="doc-entry" id="v-buffer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code><span class="doc-sig-links"><a href="#v-buffer" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Configure an initial private buffer length and a signed growth maximum before scanning begins.
The supplied byte contents are ignored and never retained. Existing initial capacity may exceed the growth maximum.

</div>
</article>

<article class="doc-entry" id="v-buffer-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffer-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code><span class="doc-sig-links"><a href="#v-buffer-size" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Select explicit initial buffer capacity without allocating or exposing caller-owned backing storage.

</div>
</article>

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Observe fresh last-token bytes; an absent token is represented by fresh empty bytes.

</div>
</article>

<article class="doc-entry" id="v-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a></code><span class="doc-sig-links"><a href="#v-error" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Observe the first retained non-end error; ordinary source end-of-input is successful termination.

</div>
</article>

<article class="doc-entry" id="v-from-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code><span class="doc-sig-links"><a href="#v-from-stream" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

Adapt an existing stream reader under its established positive-empty-success end-of-input contract.

</div>
</article>

<article class="doc-entry" id="v-max-token-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-token-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-token-size" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L43" title="View source at line 43">Source</a></span></div>
<div class="doc-body">

The default maximum allocated token buffer is 65,536 bytes, including any required delimiter.

</div>
</article>

<article class="doc-entry" id="v-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a>)</code><span class="doc-sig-links"><a href="#v-next" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L259" title="View source at line 259">Source</a></span></div>
<div class="doc-body">

Advance to the next token, returning an explicit authoritative scanner and a Boolean indicating token presence.
Final empty tokens are delivered once. Invalid advances, counts, excessive
terminal empty tokens and later configuration changes are checked named failures.

</div>
</article>

<article class="doc-entry" id="v-scanner">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scanner</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code><span class="doc-sig-links"><a href="#v-scanner" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Construct an unstarted line scanner with lazy initial buffer allocation and the default token maximum.

</div>
</article>

<article class="doc-entry" id="v-split">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">split</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanSplit" title="effect/scanner/split.ScanSplit">ScanSplit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/split/#t-ScanError" title="effect/scanner/split.ScanError">ScanError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a></code><span class="doc-sig-links"><a href="#v-split" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Select a pure custom split capability before the first scan; later changes return a checked refusal.

</div>
</article>

<article class="doc-entry" id="v-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-text" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Check the complete last-token bytes for UTF-8 validity without discarding malformed bytes from scanner-bytes.
An absent or empty token yields Some empty text; malformed bytes yield None.

</div>
</article>

<article class="doc-entry" id="v-token">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/scanner/#t-Scanner" title="effect/scanner.Scanner">Scanner</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-token" title="Permalink">#</a><a href="/packages/stdlib/effect/scanner/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

Observe a fresh optional last token, preserving absence separately from an explicitly empty token.

</div>
</article>
