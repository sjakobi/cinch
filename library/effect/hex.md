# effect/hex

Hexadecimal encoding writers, decoding readers and formatted dump sinks with explicit continuations and sticky errors.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/hex</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/hex/source/">View source</a><a href="/packages/search/?q=%2Beffect/hex">Search module</a><a href="/reference-sources/effect/hex.cinch" download="hex.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../data/bytes.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/stream](stream.md), [text/hex](../text/hex.md).

<details class="doc-notes"><summary>Module notes</summary>

Hexadecimal encoding writers, decoding readers and formatted dump sinks.
Every operation returns its advanced continuation, including after failure.
Decoder errors are delayed until completed output has been read; a final
unpaired digit is StreamUnexpectedEnd. All stream failures are sticky.
Dump sinks buffer a partial sixteen-byte row until explicitly finished.
No adapter closes or flushes its underlying descriptor or sink.

</details>

<details class="doc-synopsis" open><summary>Synopsis (11 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Dumper">Dumper</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dumper</strong></code></li><li><a class="syn-name" href="#t-Writer">Writer</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code></li><li><a class="syn-name" href="#v-dump-finish">dump-finish</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dump-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a>)</code></li><li><a class="syn-name" href="#v-dump-write">dump-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dump-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a>)</code></li><li><a class="syn-name" href="#v-dumper">dumper</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dumper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a></code></li><li><a class="syn-name" href="#v-dumper-sink">dumper-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dumper-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li><li><a class="syn-name" href="#v-encoding-writer">encoding-writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoding-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a>)</code></li><li><a class="syn-name" href="#v-writer">writer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a></code></li><li><a class="syn-name" href="#v-writer-sink">writer-sink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Dumper">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dumper</strong></code><span class="doc-sig-links"><a href="#t-Dumper" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

A formatted dump continuation with at most fifteen pending input bytes.

</div>
</article>

<article class="doc-entry" id="t-Writer">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Writer</strong></code><span class="doc-sig-links"><a href="#t-Writer" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

An explicitly advanced hexadecimal encoding sink with sticky failure state.

</div>
</article>

# Values

<article class="doc-entry" id="v-dump-finish">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dump-finish</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a>)</code><span class="doc-sig-links"><a href="#v-dump-finish" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Flush the final partial row and retain a finished handle. This operation is idempotent.
It does not flush or close the underlying sink; inspect that sink separately when needed.

</div>
</article>

<article class="doc-entry" id="v-dump-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dump-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a>)</code><span class="doc-sig-links"><a href="#v-dump-write" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Emit completed rows and snapshot the unfinished tail. Report accepted input bytes on success.
Finished handles reject writes with StreamClosed; output failures preserve their advanced sink.

</div>
</article>

<article class="doc-entry" id="v-dumper">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dumper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a></code><span class="doc-sig-links"><a href="#v-dumper" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Begin a hexadecimal dump whose first row starts at offset zero.

</div>
</article>

<article class="doc-entry" id="v-dumper-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dumper-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Dumper" title="effect/hex.Dumper">Dumper</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-dumper-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Inspect output already accepted by the underlying dump sink, including after errors or finish.

</div>
</article>

<article class="doc-entry" id="v-encoding-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoding-writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-encoding-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Expose an encoding sink through the generic byte-writer protocol for composition.
Use the explicit HexWriter interface when the advanced underlying sink must be inspected.

</div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

Decode a source in bounded 4096-byte input chunks, accepting either hexadecimal case.
Completed bytes precede any error. Zero reads do not advance the source; an unmatched
final digit reports StreamUnexpectedEnd 2 1. Invalid offsets count original input bytes.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-StreamError" title="effect/stream.StreamError">StreamError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a>)</code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Write all encoded output, retrying short writes, and report accepted input bytes.
On error the returned writer preserves the advanced sink and will not replay output.

</div>
</article>

<article class="doc-entry" id="v-writer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a></code><span class="doc-sig-links"><a href="#v-writer" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

Begin writing lowercase hexadecimal bytes to a sink. No final flush is required.

</div>
</article>

<article class="doc-entry" id="v-writer-sink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">writer-sink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/hex/#t-Writer" title="effect/hex.Writer">Writer</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteWriter" title="effect/stream.ByteWriter">ByteWriter</a></code><span class="doc-sig-links"><a href="#v-writer-sink" title="Permalink">#</a><a href="/packages/stdlib/effect/hex/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Inspect the advanced underlying sink, including after a failed encoded write.

</div>
</article>
