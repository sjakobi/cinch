# data/uuid

Immutable 128-bit identifiers with RFC 9562 text, ordering and explicit version 7 state.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/uuid</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/uuid/source/">View source</a><a href="/packages/search/?q=%2Bdata/uuid">Search module</a><a href="/reference-sources/data/uuid.cinch" download="uuid.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/bytes](bytes.md), [data/bytes/word](bytes/word.md), [data/core](core.md), [data/hash](hash.md), [data/machine](machine.md), [data/nat](nat.md), [data/ordering](ordering.md), [data/string](string.md), [data/wide](wide.md), [relation/eq](../relation/eq.md), [relation/ord](../relation/ord.md), [text/hex](../text/hex.md).

<details class="doc-notes"><summary>Module notes</summary>

Immutable 128-bit identifiers with RFC 9562 text, ordering and explicit version 7 state.
Every bit pattern is a valid value. Parsing validates only the accepted text
forms; version and variant bits are set only by generation functions. Values
contain two network-order words and never retain a mutable byte-buffer alias.

</details>

<details class="doc-synopsis"><summary>Synopsis (24 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-ParsedUuid">ParsedUuid</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParsedUuid</strong></code></li><li><a class="syn-name" href="#t-Uuid">Uuid</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Uuid</strong></code></li><li><a class="syn-name" href="#t-V7State">V7State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">V7State</strong></code></li><li><a class="syn-name" href="#v-append-text">append-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-compare">compare</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code></li><li><a class="syn-name" href="#v-equal">equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-format">format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-from-bytes">from-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-from-words">from-words</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-words</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-marshal-text">marshal-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-max">max</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-nil">nil</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nil</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-parse-bytes">parse-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-required">required</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">required</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-ParsedUuid" title="data/uuid.ParsedUuid">ParsedUuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-to-bytes">to-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-unmarshal-text">unmarshal-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unmarshal-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a>)</code></li><li><a class="syn-name" href="#v-v4-from-random">v4-from-random</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">v4-from-random</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-v7-advance">v7-advance</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">v7-advance</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-v7-from-tick">v7-from-tick</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">v7-from-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code></li><li><a class="syn-name" href="#v-v7-initial">v7-initial</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">v7-initial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a></code></li><li><a class="syn-name" href="#v-v7-step">v7-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">v7-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a>)</code></li><li><a class="syn-name" href="#v-validate-text">validate-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-ParsedUuid" title="data/uuid.ParsedUuid">ParsedUuid</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L35" title="View source at line 35">Source</a></span></div>
<div class="doc-body">

A checked text, buffer, time or logical-clock refusal.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidLength"><code><strong class="tok-constructor">InvalidLength</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a></code><div class="doc-child-prose">The supplied byte count is not the exact size required by this operation.</div></li><li id="k-InvalidText"><code><strong class="tok-constructor">InvalidText</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a></code><div class="doc-child-prose">Text has an invalid wrapper, dash position or hexadecimal byte.</div></li><li id="k-OutputTooLarge"><code><strong class="tok-constructor">OutputTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a></code><div class="doc-child-prose">Appending canonical text would exceed the conservative target allocation bound.</div></li><li id="k-ClockOutOfRange"><code><strong class="tok-constructor">ClockOutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a></code><div class="doc-child-prose">The timestamp cannot be represented by the 48-bit millisecond field.</div></li><li id="k-ClockExhausted"><code><strong class="tok-constructor">ClockExhausted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a></code><div class="doc-child-prose">Preserving order would overflow the 60-bit logical timestamp.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ParsedUuid">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ParsedUuid</strong></code><span class="doc-sig-links"><a href="#t-ParsedUuid" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

A successfully checked text value, retaining the decoded identifier rather than its input buffer.

</div>
</article>

<article class="doc-entry" id="t-Uuid">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Uuid</strong></code><span class="doc-sig-links"><a href="#t-Uuid" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L30" title="View source at line 30">Source</a></span></div>
<div class="doc-body">

Two unsigned words in network significance order, with no mutable backing store.

<details class="doc-instances"><summary>Instances (3)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/uuid/#instances">data/uuid</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/uuid/#instances">data/uuid</a></span></li><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/data/uuid/#instances">data/uuid</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-V7State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">V7State</strong></code><span class="doc-sig-links"><a href="#t-V7State" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Explicit version 7 ordering history for one independent generation sequence.

</div>
</article>

# Values

<article class="doc-entry" id="v-append-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-text" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Copy an arbitrary prefix and append canonical text without exposing mutable aliases or partial output.

</div>
</article>

<article class="doc-entry" id="v-compare">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ordering/#t-Ordering" title="data/ordering.Ordering">Ordering</a></code><span class="doc-sig-links"><a href="#v-compare" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Compare the full 128-bit network order, including reserved and unfamiliar version bits.

</div>
</article>

<article class="doc-entry" id="v-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-equal" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Test complete identifier equality without pointer identity shortcuts.

</div>
</article>

<article class="doc-entry" id="v-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-format" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Return the canonical 36-byte lowercase string; all generated bytes are valid ASCII.

</div>
</article>

<article class="doc-entry" id="v-from-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-from-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Read exactly 16 bytes and copy their bits into an immutable value.

</div>
</article>

<article class="doc-entry" id="v-from-words">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-words</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-from-words" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Construct any identifier value directly from its two network-order words.

</div>
</article>

<article class="doc-entry" id="v-marshal-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-text" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Encode all bits with existing SIMD hex lanes and fixed lowercase canonical punctuation.

</div>
</article>

<article class="doc-entry" id="v-max">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-max" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

The all-one identifier; no version restriction excludes this sentinel value.

</div>
</article>

<article class="doc-entry" id="v-nil">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nil</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-nil" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L62" title="View source at line 62">Source</a></span></div>
<div class="doc-body">

The all-zero identifier, independent of any optional or absent carrier.

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Parse text atomically; hexadecimal letter case is accepted without validating version or variant bits.

</div>
</article>

<article class="doc-entry" id="v-parse-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-parse-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Parse canonical, brace-wrapped, exact lowercase URN or compact ASCII forms without trimming.

</div>
</article>

<article class="doc-entry" id="v-required">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">required</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-ParsedUuid" title="data/uuid.ParsedUuid">ParsedUuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-required" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Extract a previously checked identifier without a partial parser or runtime panic.

</div>
</article>

<article class="doc-entry" id="v-to-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-to-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

Return a fresh 16-byte network-order buffer; mutating it cannot change the identifier.

</div>
</article>

<article class="doc-entry" id="v-unmarshal-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unmarshal-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a>)</code><span class="doc-sig-links"><a href="#v-unmarshal-text" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

Replace an immutable receiver on success and preserve every original bit on malformed text.

</div>
</article>

<article class="doc-entry" id="v-v4-from-random">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">v4-from-random</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-v4-from-random" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L200" title="View source at line 200">Source</a></span></div>
<div class="doc-body">

Set version 4 and RFC variant10 while preserving the other 122 supplied entropy bits.

</div>
</article>

<article class="doc-entry" id="v-v7-advance">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">v7-advance</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-v7-advance" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

Advance the 60-bit timestamp, retaining same-second rollback ordering and resetting only on whole-second rollback.

</div>
</article>

<article class="doc-entry" id="v-v7-from-tick">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">v7-from-tick</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code><span class="doc-sig-links"><a href="#v-v7-from-tick" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Combine a checked logical timestamp with eight supplied random bytes, retaining 62 random bits.

</div>
</article>

<article class="doc-entry" id="v-v7-initial">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">v7-initial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a></code><span class="doc-sig-links"><a href="#v-v7-initial" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L207" title="View source at line 207">Source</a></span></div>
<div class="doc-body">

Begin one independent version 7 sequence without a hidden shared process-global counter.

</div>
</article>

<article class="doc-entry" id="v-v7-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">v7-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-V7State" title="data/uuid.V7State">V7State</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a>)</code><span class="doc-sig-links"><a href="#v-v7-step" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

Run a pure version 7 transition with explicit time and entropy; refusal returns no replacement state.

</div>
</article>

<article class="doc-entry" id="v-validate-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Error" title="data/uuid.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-ParsedUuid" title="data/uuid.ParsedUuid">ParsedUuid</a></code><span class="doc-sig-links"><a href="#v-validate-text" title="Permalink">#</a><a href="/packages/stdlib/data/uuid/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Check a trusted-text witness explicitly, retaining ordinary parse errors for invalid input.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_Uuid"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code> <span class="doc-inst-meta">Implicit · <code>data/uuid.Eq_Uuid</code></span><div class="doc-child-prose">Complete-bit equality for identifier values.</div></li>
<li id="i-Hash_Uuid"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/data/hash/#c-Hash" title="data/hash.Hash">Hash</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code> <span class="doc-inst-meta">Implicit · <code>data/uuid.Hash_Uuid</code></span><div class="doc-child-prose">Hash both complete words; hash collisions never replace identifier equality.</div></li>
<li id="i-Ord_Uuid"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/ord/#c-Ord" title="relation/ord.Ord">Ord</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/uuid/#t-Uuid" title="data/uuid.Uuid">Uuid</a></code> <span class="doc-inst-meta">Implicit · <code>data/uuid.Ord_Uuid</code></span><div class="doc-child-prose">Unsigned network-order comparison, consistent with complete-bit equality.</div></li>
</ul>
