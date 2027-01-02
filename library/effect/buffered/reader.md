# effect/buffered/reader

Buffered byte reading with explicit advanced handles and independently owned observations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/buffered/reader</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/buffered/reader/source/">View source</a><a href="/packages/search/?q=%2Beffect/buffered/reader">Search module</a><a href="/reference-sources/effect/buffered/reader.cinch" download="reader.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/build](../../data/bytes/build.md), [data/bytes/utf8](../../data/bytes/utf8.md), [data/char](../../data/char.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [effect/buffered/core](core.md), [effect/buffered/internal/scan](internal/scan.md), [effect/io](../io.md), [effect/stream](../stream.md).

<details class="doc-synopsis"><summary>Synopsis (27 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CountEvent">CountEvent</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CountEvent</strong></code></li><li><a class="syn-name" href="#t-LineEvent">LineEvent</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LineEvent</strong></code></li><li><a class="syn-name" href="#t-Reader">Reader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code></li><li><a class="syn-name" href="#t-TextEvent">TextEvent</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TextEvent</strong></code></li><li><a class="syn-name" href="#v-as-source">as-source</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">as-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a></code></li><li><a class="syn-name" href="#v-buffered">buffered</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">buffered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-discard">discard</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">discard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-CountEvent" title="effect/buffered/reader.CountEvent">CountEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-from-stream">from-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-from-stream-sized">from-stream-sized</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-stream-sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-peek">peek</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">peek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read-byte">read-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read-bytes">read-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read-into">read-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-CountEvent" title="effect/buffered/reader.CountEvent">CountEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read-line">read-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-LineEvent" title="effect/buffered/reader.LineEvent">LineEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read-rune">read-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read-slice">read-slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-read-string">read-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-TextEvent" title="effect/buffered/reader.TextEvent">TextEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-reader">reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-rebuffer">rebuffer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rebuffer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-reset">reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-reset-self">reset-self</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset-self</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sized">sized</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code></li><li><a class="syn-name" href="#v-unread-byte">unread-byte</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unread-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-unread-rune">unread-rune</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unread-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code></li><li><a class="syn-name" href="#v-write-to">write-to</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-TransferEvent" title="effect/buffered/core.TransferEvent">TransferEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CountEvent">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CountEvent</strong></code><span class="doc-sig-links"><a href="#t-CountEvent" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

A count-only result retains partial progress together with a possible failure.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CountEvent"><code><strong class="tok-constructor">CountEvent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-CountEvent" title="effect/buffered/reader.CountEvent">CountEvent</a></code><div class="doc-child-prose">Confirmed nonnegative progress and optional failure.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-LineEvent">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LineEvent</strong></code><span class="doc-sig-links"><a href="#t-LineEvent" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

A fresh line fragment, whether more fragments follow, and an optional terminal error.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LineEvent"><code><strong class="tok-constructor">LineEvent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-LineEvent" title="effect/buffered/reader.LineEvent">LineEvent</a></code><div class="doc-child-prose">A line fragment excludes line-ending bytes; a prefix has no terminal error.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Reader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reader</strong></code><span class="doc-sig-links"><a href="#t-Reader" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

An advanced buffered input; always continue with the handle returned by an operation.

</div>
</article>

<article class="doc-entry" id="t-TextEvent">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TextEvent</strong></code><span class="doc-sig-links"><a href="#t-TextEvent" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L560" title="View source at line 560">Source</a></span></div>
<div class="doc-body">

A delimiter read retains raw bytes even when they cannot be represented as valid Unicode text.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TextEvent"><code><strong class="tok-constructor">TextEvent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-TextEvent" title="effect/buffered/reader.TextEvent">TextEvent</a></code><div class="doc-child-prose">Fresh raw bytes, checked text if valid, and the independent source termination status.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-as-source">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">as-source</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a></code><span class="doc-sig-links"><a href="#v-as-source" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L579" title="View source at line 579">Source</a></span></div>
<div class="doc-body">

Adapt a buffered handle as a raw source with an explicit direct-transfer capability.

</div>
</article>

<article class="doc-entry" id="v-buffered">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">buffered</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-buffered" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">

Observe the currently buffered unread byte count without invoking the underlying source.

</div>
</article>

<article class="doc-entry" id="v-discard">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">discard</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-CountEvent" title="effect/buffered/reader.CountEvent">CountEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-discard" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Discard a signed count; negative and zero requests preserve prior unread history and perform no I/O.

</div>
</article>

<article class="doc-entry" id="v-from-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-from-stream" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Buffer an existing stream source under its established empty-success-means-end contract.

</div>
</article>

<article class="doc-entry" id="v-from-stream-sized">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-stream-sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/stream/#t-ByteReader" title="effect/stream.ByteReader">ByteReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-from-stream-sized" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Select explicit capacity while adapting an existing stream source without changing its error contract.

</div>
</article>

<article class="doc-entry" id="v-peek">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">peek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-peek" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

Observe fresh prefix bytes without consuming them; nonnegative peeks invalidate both unread permissions.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L246" title="View source at line 246">Source</a></span></div>
<div class="doc-body">

Read up to a count with at most one underlying read, returning fresh bytes and any direct error.
A zero request performs no source I/O. Buffered bytes precede a pending error; a
large empty-buffer read can return a nonempty prefix together with that source's error.

</div>
</article>

<article class="doc-entry" id="v-read-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read-byte" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

Read one byte, invalidating rune unread permission while retaining the last byte across an unsuccessful read.

</div>
</article>

<article class="doc-entry" id="v-read-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read-bytes" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L523" title="View source at line 523">Source</a></span></div>
<div class="doc-body">

Read through the next delimiter across arbitrarily many fixed windows, preserving a final partial result and error.

</div>
</article>

<article class="doc-entry" id="v-read-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-into</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-CountEvent" title="effect/buffered/reader.CountEvent">CountEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read-into" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L389" title="View source at line 389">Source</a></span></div>
<div class="doc-body">

Read into a checked destination interval; an invalid interval performs no source I/O or destination mutation.

</div>
</article>

<article class="doc-entry" id="v-read-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-LineEvent" title="effect/buffered/reader.LineEvent">LineEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read-line" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L547" title="View source at line 547">Source</a></span></div>
<div class="doc-body">

Read a fresh line fragment excluding LF or CR/LF; a capacity fragment reports prefix=True and no error.
Nonempty final unterminated lines suppress the terminal error. Byte-unread restores the actual final input byte.

</div>
</article>

<article class="doc-entry" id="v-read-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read-rune" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L435" title="View source at line 435">Source</a></span></div>
<div class="doc-body">

Read one Unicode scalar and its encoded width; malformed or truncated input consumes one replacement byte.

</div>
</article>

<article class="doc-entry" id="v-read-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-ReadEvent" title="effect/buffered/core.ReadEvent">ReadEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read-slice" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L510" title="View source at line 510">Source</a></span></div>
<div class="doc-body">

Read through a delimiter or one fixed buffer window, returning independently owned bytes including the delimiter.
A terminal source error accompanies an unterminated fragment; a full window reports BufferFull.

</div>
</article>

<article class="doc-entry" id="v-read-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-TextEvent" title="effect/buffered/reader.TextEvent">TextEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-read-string" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L565" title="View source at line 565">Source</a></span></div>
<div class="doc-body">

Read through a delimiter and check its complete raw result for valid UTF-8 without dropping malformed bytes.

</div>
</article>

<article class="doc-entry" id="v-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-reader" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Buffer a raw source using the default 4096-byte capacity.

</div>
</article>

<article class="doc-entry" id="v-rebuffer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rebuffer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-rebuffer" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L377" title="View source at line 377">Source</a></span></div>
<div class="doc-body">

Reuse an existing buffered handle when its capacity suffices; otherwise buffer its advanced read operation.

</div>
</article>

<article class="doc-entry" id="v-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-reset" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Discard buffered data, pending errors and unread permissions, retaining capacity with a new source.

</div>
</article>

<article class="doc-entry" id="v-reset-self">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset-self</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-reset-self" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L139" title="View source at line 139">Source</a></span></div>
<div class="doc-body">

Resetting a wrapper to itself is an explicit no-op, preserving its unread data and history.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Observe the fixed buffer capacity without performing I/O.

</div>
</article>

<article class="doc-entry" id="v-sized">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sized</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSource" title="effect/buffered/core.BufferSource">BufferSource</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a></code><span class="doc-sig-links"><a href="#v-sized" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

Buffer a raw source with a capacity of at least 16 bytes; negative requests use that minimum.

</div>
</article>

<article class="doc-entry" id="v-unread-byte">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unread-byte</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-unread-byte" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L364" title="View source at line 364">Source</a></span></div>
<div class="doc-body">

Unread at most the most recently read byte; a successful unread clears both unread permissions.

</div>
</article>

<article class="doc-entry" id="v-unread-rune">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unread-rune</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferError" title="effect/buffered/core.BufferError">BufferError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>)</code><span class="doc-sig-links"><a href="#v-unread-rune" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L468" title="View source at line 468">Source</a></span></div>
<div class="doc-body">

Unread exactly the preceding successful scalar read; successful rewind clears both unread permissions.

</div>
</article>

<article class="doc-entry" id="v-write-to">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] (<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-TransferEvent" title="effect/buffered/core.TransferEvent">TransferEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/reader/#t-Reader" title="effect/buffered/reader.Reader">Reader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/buffered/core/#t-BufferSink" title="effect/buffered/core.BufferSink">BufferSink</a>)</code><span class="doc-sig-links"><a href="#v-write-to" title="Permalink">#</a><a href="/packages/stdlib/effect/buffered/reader/source/#L643" title="View source at line 643">Source</a></span></div>
<div class="doc-body">

Drain buffered bytes, then dispatch optional direct transfer capabilities in source-first order.
Every returned handle is authoritative. Ordinary end-of-input is suppressed;
malformed sink counts and unexplained short writes return named checked failures.

</div>
</article>
