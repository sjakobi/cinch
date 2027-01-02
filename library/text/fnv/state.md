# text/fnv/state

Persistent FNV states with reset, network-order digests, numeric observations and checked versioned binary checkpoints.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/fnv/state</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/fnv/state/source/">View source</a><a href="/packages/search/?q=%2Btext/fnv/state">Search module</a><a href="/reference-sources/text/fnv/state.cinch" download="state.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/binary](../binary.md), [text/fnv](../fnv.md).

<details class="doc-notes"><summary>Module notes</summary>

Persistent FNV hash states, digest bytes and versioned binary checkpoints.
All six width/order variants retain their identity across updates and reset.
Digests use network byte order. Retaining a state branches a computation:
later updates never change earlier states, and returned buffers are fresh.
Checkpoints contain a four-byte variant identifier followed by the digest;
loading requires a matching variant and exact size. These hashes do not
authenticate data, including their serialized checkpoints.

</details>

<details class="doc-synopsis"><summary>Synopsis (21 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-State">State</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code></li><li><a class="syn-name" href="#t-StateError">StateError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code></li><li><a class="syn-name" href="#v-append">append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-save">append-save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-block-size">block-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-StateError" title="text/fnv/state.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-fnv128">fnv128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fnv128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-fnv128a">fnv128a</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fnv128a</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-fnv32">fnv32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fnv32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-fnv32a">fnv32a</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fnv32a</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-fnv64">fnv64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fnv64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-fnv64a">fnv64a</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fnv64a</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-load">load</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-StateError" title="text/fnv/state.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-reset">reset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-save">save</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sum">sum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-update">update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code></li><li><a class="syn-name" href="#v-word32">word32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-word64">word64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">word64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-words128">words128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">words128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-State">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">State</strong></code><span class="doc-sig-links"><a href="#t-State" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

An immutable hash accumulator with a fixed width and multiplication/xor order.

</div>
</article>

<article class="doc-entry" id="t-StateError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StateError</strong></code><span class="doc-sig-links"><a href="#t-StateError" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L151" title="View source at line 151">Source</a></span></div>
<div class="doc-body">

A checkpoint's variant identity or complete byte length is invalid.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-InvalidFnvStateIdentifier"><code><strong class="tok-constructor">InvalidFnvStateIdentifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-StateError" title="text/fnv/state.StateError">StateError</a></code><div class="doc-child-prose">The four-byte identifier is absent, unknown or belongs to a different variant.</div></li><li id="k-InvalidFnvStateSize"><code><strong class="tok-constructor">InvalidFnvStateSize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-StateError" title="text/fnv/state.StateError">StateError</a></code><div class="doc-child-prose">Expected complete checkpoint length and actual input length.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Append digest bytes to a copied prefix, leaving both the prefix and state unchanged.

</div>
</article>

<article class="doc-entry" id="v-append-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-save" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Append a binary checkpoint to a copied prefix without changing either argument.

</div>
</article>

<article class="doc-entry" id="v-block-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">block-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-block-size" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Preferred input granularity in bytes. FNV accepts every individual byte.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-StateError" title="text/fnv/state.StateError">StateError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Render a state-loading diagnostic without exposing implementation-specific type names.

</div>
</article>

<article class="doc-entry" id="v-fnv128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fnv128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-fnv128" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Initial 128-bit FNV-1 state, retaining both words without truncation.

</div>
</article>

<article class="doc-entry" id="v-fnv128a">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fnv128a</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-fnv128a" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Initial 128-bit FNV-1a state, retaining both words without truncation.

</div>
</article>

<article class="doc-entry" id="v-fnv32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fnv32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-fnv32" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L38" title="View source at line 38">Source</a></span></div>
<div class="doc-body">

Initial 32-bit FNV-1 state, multiplying before xor.

</div>
</article>

<article class="doc-entry" id="v-fnv32a">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fnv32a</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-fnv32a" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L42" title="View source at line 42">Source</a></span></div>
<div class="doc-body">

Initial 32-bit FNV-1a state, applying xor before multiplication.

</div>
</article>

<article class="doc-entry" id="v-fnv64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fnv64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-fnv64" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Initial 64-bit FNV-1 state, multiplying before xor.

</div>
</article>

<article class="doc-entry" id="v-fnv64a">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fnv64a</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-fnv64a" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

Initial 64-bit FNV-1a state, applying xor before multiplication.

</div>
</article>

<article class="doc-entry" id="v-load">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">load</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-StateError" title="text/fnv/state.StateError">StateError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-load" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L166" title="View source at line 166">Source</a></span></div>
<div class="doc-body">

Restore a checkpoint of the template's variant. The template and input remain unchanged.
All bit patterns are valid hash states. Identifier checks precede exact-size checks;
loading one variant into another is an identifier error even when their widths agree.

</div>
</article>

<article class="doc-entry" id="v-reset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-reset" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Return the initial offset basis of the same variant, preserving the original state.

</div>
</article>

<article class="doc-entry" id="v-save">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">save</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-save" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

Serialize the variant identifier and all hash bits in fresh network-order bytes.
The identifier is fnv followed by a tag from 1 through 6, ordered by width
and then by FNV-1 versus FNV-1a. Checkpoints have lengths 8, 12 or 20.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L78" title="View source at line 78">Source</a></span></div>
<div class="doc-body">

Number of digest bytes: four, eight or sixteen according to the fixed width.

</div>
</article>

<article class="doc-entry" id="v-sum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-sum" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

Return fresh digest bytes in network order without advancing or resetting the state.

</div>
</article>

<article class="doc-entry" id="v-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a></code><span class="doc-sig-links"><a href="#v-update" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

Continue a state with all input bytes using the ordered native-word kernels.
Input is consumed during this call; no mutable input buffer is retained.

</div>
</article>

<article class="doc-entry" id="v-word32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-word32" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Observe a 32-bit state as a machine word; other widths return None.

</div>
</article>

<article class="doc-entry" id="v-word64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">word64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-word64" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Observe a 64-bit state as a machine word; other widths return None.

</div>
</article>

<article class="doc-entry" id="v-words128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">words128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/fnv/state/#t-State" title="text/fnv/state.State">State</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-words128" title="Permalink">#</a><a href="/packages/stdlib/text/fnv/state/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Observe a 128-bit state's high and low words; other widths return None.

</div>
</article>
