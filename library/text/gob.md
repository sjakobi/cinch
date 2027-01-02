# text/gob

Wire-compatible Go gob binary encoder and decoder for primitives, slices, arrays, maps and structs with stateful type-descriptor reuse.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/gob</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/gob/source/">View source</a><a href="/packages/search/?q=%2Btext/gob">Search module</a><a href="/reference-sources/text/gob.cinch" download="gob.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Wire-compatible gob binary encoder and decoder over typed descriptors and values.
Implements the self-describing gob binary stream format: variable-width big-endian
unsigned integers, zigzag signed integers, byte-reversed binary64 floats, complex128
pairs, length-prefixed byte slices and UTF-8 strings, slices, fixed-length arrays,
maps, and delta-indexed structs with omitted zero fields. Stateful encoders and
decoders retain transmitted user type IDs across multi-message streams so repeated
descriptors are transmitted once. All decoding is bounds-checked and depth-bounded.

</details>

<details class="doc-synopsis"><summary>Synopsis (49 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-DecoderState">DecoderState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecoderState</strong></code></li><li><a class="syn-name" href="#t-EncoderState">EncoderState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncoderState</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-FieldTypes">FieldTypes</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldTypes</strong></code></li><li><a class="syn-name" href="#t-GobType">GobType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GobType</strong></code></li><li><a class="syn-name" href="#t-MapEntries">MapEntries</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapEntries</strong></code></li><li><a class="syn-name" href="#t-StructFields">StructFields</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StructFields</strong></code></li><li><a class="syn-name" href="#t-Value">Value</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code></li><li><a class="syn-name" href="#t-ValueList">ValueList</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ValueList</strong></code></li><li><a class="syn-name" href="#v-array">array</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">array</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)</code></li><li><a class="syn-name" href="#v-decode-as">decode-as</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-as</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-decode-float">decode-float</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-decode-int">decode-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-decode-stream">decode-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>))</code></li><li><a class="syn-name" href="#v-decode-uint">decode-uint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-decoder-decode-at">decoder-decode-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-decode-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a>)</code></li><li><a class="syn-name" href="#v-decoder-decode-message">decoder-decode-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-decode-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a>)</code></li><li><a class="syn-name" href="#v-decoder-new">decoder-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a></code></li><li><a class="syn-name" href="#v-decoder-type">decoder-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-float">encode-float</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-int">encode-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-stream">encode-stream</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-uint">encode-uint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoder-encode">encoder-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a>)</code></li><li><a class="syn-name" href="#v-encoder-new">encoder-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a></code></li><li><a class="syn-name" href="#v-encoder-type-id">encoder-type-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-type-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-field-bool">field-bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-field-bytes">field-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-field-complex">field-complex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-complex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code></li><li><a class="syn-name" href="#v-field-float">field-float</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-field-int">field-int</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-field-string">field-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-field-uint">field-uint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-is-zero">is-zero</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-map">map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-map-entries">map-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)</code></li><li><a class="syn-name" href="#v-slice">slice</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-slice-items">slice-items</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-items</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-struct">struct</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">struct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-struct-field">struct-field</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">struct-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-struct-fields">struct-fields</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">struct-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)</code></li><li><a class="syn-name" href="#v-type-eq">type-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-type-fields">type-fields</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-FieldTypes" title="text/gob.FieldTypes">FieldTypes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>)</code></li><li><a class="syn-name" href="#v-type-struct">type-struct</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-struct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code></li><li><a class="syn-name" href="#v-value-eq">value-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-zero-value">zero-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">zero-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-DecoderState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecoderState</strong></code><span class="doc-sig-links"><a href="#t-DecoderState" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1034" title="View source at line 1034">Source</a></span></div>
<div class="doc-body">

Persistent decoder state mapping transmitted user type IDs to wire descriptors.

</div>
</article>

<article class="doc-entry" id="t-EncoderState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">EncoderState</strong></code><span class="doc-sig-links"><a href="#t-EncoderState" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L627" title="View source at line 627">Source</a></span></div>
<div class="doc-body">

Persistent encoder state tracking already-transmitted user types and the next ID.

</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Named failures returned when encoding or decoding gob wire streams.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a></code><div class="doc-child-prose">The input ended before the current integer, frame or value completed.</div></li><li id="k-Overflow"><code><strong class="tok-constructor">Overflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a></code><div class="doc-child-prose">An encoded integer or size exceeded the 64-bit wire or buffer bounds.</div></li><li id="k-UnknownTypeId"><code><strong class="tok-constructor">UnknownTypeId</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a></code><div class="doc-child-prose">A value message or descriptor referenced an undefined wire type ID.</div></li><li id="k-MalformedWire"><code><strong class="tok-constructor">MalformedWire</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a></code><div class="doc-child-prose">The wire stream violated gob framing, delimiter, UTF-8 or descriptor rules.</div></li><li id="k-TypeMismatch"><code><strong class="tok-constructor">TypeMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a></code><div class="doc-child-prose">A supplied value or struct field did not match the declared GobType.</div></li><li id="k-DepthLimit"><code><strong class="tok-constructor">DepthLimit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a></code><div class="doc-child-prose">Type descriptors or values exceeded the maximum nesting depth limit.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FieldTypes">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldTypes</strong></code><span class="doc-sig-links"><a href="#t-FieldTypes" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Field descriptors of a gob struct type, kept as a direct recursive spine.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GobFieldTypesEnd"><code><strong class="tok-constructor">GobFieldTypesEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-FieldTypes" title="text/gob.FieldTypes">FieldTypes</a></code><div class="doc-child-prose">End of a struct type's ordered field descriptors.</div></li><li id="k-GobFieldTypeCons"><code><strong class="tok-constructor">GobFieldTypeCons</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-FieldTypes" title="text/gob.FieldTypes">FieldTypes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-FieldTypes" title="text/gob.FieldTypes">FieldTypes</a></code><div class="doc-child-prose">One named field type followed by the remaining field descriptors.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-GobType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GobType</strong></code><span class="doc-sig-links"><a href="#t-GobType" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

A gob wire type descriptor.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-TBool"><code><strong class="tok-constructor">TBool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Boolean type (builtin wire type ID 1).</div></li><li id="k-TInt"><code><strong class="tok-constructor">TInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Signed integer type (builtin wire type ID 2).</div></li><li id="k-TUint"><code><strong class="tok-constructor">TUint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Unsigned integer type (builtin wire type ID 3).</div></li><li id="k-TFloat"><code><strong class="tok-constructor">TFloat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Binary64 floating-point type (builtin wire type ID 4).</div></li><li id="k-TBytes"><code><strong class="tok-constructor">TBytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Raw byte-slice type (builtin wire type ID 5).</div></li><li id="k-TString"><code><strong class="tok-constructor">TString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">UTF-8 string type (builtin wire type ID 6).</div></li><li id="k-TComplex"><code><strong class="tok-constructor">TComplex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Complex128 type (builtin wire type ID 7).</div></li><li id="k-TSlice"><code><strong class="tok-constructor">TSlice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Slice of elements of the given type.</div></li><li id="k-TArray"><code><strong class="tok-constructor">TArray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Fixed-length array of elements of the given type and length.</div></li><li id="k-TMap"><code><strong class="tok-constructor">TMap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Map from key type to element type.</div></li><li id="k-TStruct"><code><strong class="tok-constructor">TStruct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-FieldTypes" title="text/gob.FieldTypes">FieldTypes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><div class="doc-child-prose">Named struct with ordered field descriptors (construct with gob-type-struct).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MapEntries">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MapEntries</strong></code><span class="doc-sig-links"><a href="#t-MapEntries" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Key-value entries of a gob map, kept as a direct recursive spine.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MapEnd"><code><strong class="tok-constructor">MapEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-MapEntries" title="text/gob.MapEntries">MapEntries</a></code><div class="doc-child-prose">End of a map's entry list.</div></li><li id="k-MapCons"><code><strong class="tok-constructor">MapCons</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-MapEntries" title="text/gob.MapEntries">MapEntries</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-MapEntries" title="text/gob.MapEntries">MapEntries</a></code><div class="doc-child-prose">One key-value entry followed by the remaining entries.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StructFields">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StructFields</strong></code><span class="doc-sig-links"><a href="#t-StructFields" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

Named field values of a gob struct, kept as a direct recursive spine.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FieldEnd"><code><strong class="tok-constructor">FieldEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-StructFields" title="text/gob.StructFields">StructFields</a></code><div class="doc-child-prose">End of a struct's field value list.</div></li><li id="k-FieldCons"><code><strong class="tok-constructor">FieldCons</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-StructFields" title="text/gob.StructFields">StructFields</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-StructFields" title="text/gob.StructFields">StructFields</a></code><div class="doc-child-prose">One named field value followed by the remaining fields.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Value">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Value</strong></code><span class="doc-sig-links"><a href="#t-Value" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

A typed gob value corresponding to a GobType descriptor.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GobBool"><code><strong class="tok-constructor">GobBool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Boolean value.</div></li><li id="k-GobInt"><code><strong class="tok-constructor">GobInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Signed 64-bit integer value.</div></li><li id="k-GobUint"><code><strong class="tok-constructor">GobUint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Unsigned 64-bit integer value.</div></li><li id="k-GobFloat"><code><strong class="tok-constructor">GobFloat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Binary64 floating-point value.</div></li><li id="k-GobBytes"><code><strong class="tok-constructor">GobBytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Raw byte slice value.</div></li><li id="k-GobString"><code><strong class="tok-constructor">GobString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">UTF-8 string value.</div></li><li id="k-GobComplex"><code><strong class="tok-constructor">GobComplex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Complex number as real and imaginary binary64 components.</div></li><li id="k-GobSlice"><code><strong class="tok-constructor">GobSlice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-ValueList" title="text/gob.ValueList">ValueList</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Slice value (construct with gob-slice).</div></li><li id="k-GobArray"><code><strong class="tok-constructor">GobArray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-ValueList" title="text/gob.ValueList">ValueList</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Fixed-length array value (construct with gob-array).</div></li><li id="k-GobMap"><code><strong class="tok-constructor">GobMap</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-MapEntries" title="text/gob.MapEntries">MapEntries</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Map value (construct with gob-map).</div></li><li id="k-GobStruct"><code><strong class="tok-constructor">GobStruct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-StructFields" title="text/gob.StructFields">StructFields</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><div class="doc-child-prose">Named struct value (construct with gob-struct).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ValueList">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ValueList</strong></code><span class="doc-sig-links"><a href="#t-ValueList" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L88" title="View source at line 88">Source</a></span></div>
<div class="doc-body">

Elements of a gob slice or fixed array, kept as a direct recursive spine.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ValueEnd"><code><strong class="tok-constructor">ValueEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-ValueList" title="text/gob.ValueList">ValueList</a></code><div class="doc-child-prose">End of a slice or array element list.</div></li><li id="k-ValueCons"><code><strong class="tok-constructor">ValueCons</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-ValueList" title="text/gob.ValueList">ValueList</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-ValueList" title="text/gob.ValueList">ValueList</a></code><div class="doc-child-prose">One element followed by the remaining elements.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-array">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">array</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-array" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L250" title="View source at line 250">Source</a></span></div>
<div class="doc-body">

Construct a gob fixed-length array value from a list of elements.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)</code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1606" title="View source at line 1606">Source</a></span></div>
<div class="doc-body">

Decode a single gob value occupying the entire input buffer.

</div>
</article>

<article class="doc-entry" id="v-decode-as">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-as</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-decode-as" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1615" title="View source at line 1615">Source</a></span></div>
<div class="doc-body">

Decode a single gob value and verify that its wire type matches the expected GobType.

</div>
</article>

<article class="doc-entry" id="v-decode-float">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode-float" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Decode a binary64 float from a gob unsigned integer at byte offset pos.

</div>
</article>

<article class="doc-entry" id="v-decode-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode-int" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L537" title="View source at line 537">Source</a></span></div>
<div class="doc-body">

Decode a gob signed 64-bit integer at byte offset pos, returning (value, next-offset).

</div>
</article>

<article class="doc-entry" id="v-decode-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>))</code><span class="doc-sig-links"><a href="#v-decode-stream" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1649" title="View source at line 1649">Source</a></span></div>
<div class="doc-body">

Decode every value from a multi-message gob byte buffer.

</div>
</article>

<article class="doc-entry" id="v-decode-uint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode-uint" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L512" title="View source at line 512">Source</a></span></div>
<div class="doc-body">

Decode a gob unsigned 64-bit integer at byte offset pos, returning (value, next-offset).

</div>
</article>

<article class="doc-entry" id="v-decoder-decode-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-decode-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a>)</code><span class="doc-sig-links"><a href="#v-decoder-decode-at" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1572" title="View source at line 1572">Source</a></span></div>
<div class="doc-body">

Decode one gob value starting at byte offset pos, consuming any preceding type definitions.

</div>
</article>

<article class="doc-entry" id="v-decoder-decode-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-decode-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>), <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a>)</code><span class="doc-sig-links"><a href="#v-decoder-decode-message" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1519" title="View source at line 1519">Source</a></span></div>
<div class="doc-body">

Decode one already-deframed gob message payload (after its unsigned byte length prefix).
Returns None for a type-definition message (updating state) or Some (type, value) for a value message.

</div>
</article>

<article class="doc-entry" id="v-decoder-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a></code><span class="doc-sig-links"><a href="#v-decoder-new" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1039" title="View source at line 1039">Source</a></span></div>
<div class="doc-body">

Create a fresh gob decoder state with no user type definitions yet received.

</div>
</article>

<article class="doc-entry" id="v-decoder-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-DecoderState" title="text/gob.DecoderState">DecoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><span class="doc-sig-links"><a href="#v-decoder-type" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1371" title="View source at line 1371">Source</a></span></div>
<div class="doc-body">

Look up and resolve a wire type ID in a GobDecoderState.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1599" title="View source at line 1599">Source</a></span></div>
<div class="doc-body">

Encode a single typed value into a complete self-contained gob message buffer.

</div>
</article>

<article class="doc-entry" id="v-encode-float">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-float" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L547" title="View source at line 547">Source</a></span></div>
<div class="doc-body">

Encode a binary64 float using byte-reversed IEEE-754 bits as a gob unsigned integer.

</div>
</article>

<article class="doc-entry" id="v-encode-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-int" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L528" title="View source at line 528">Source</a></span></div>
<div class="doc-body">

Encode a signed 64-bit integer using gob zigzag encoding.

</div>
</article>

<article class="doc-entry" id="v-encode-stream">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-stream</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-stream" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L1634" title="View source at line 1634">Source</a></span></div>
<div class="doc-body">

Encode a sequence of (GobType, GobValue) pairs into one gob stream sharing type IDs.

</div>
</article>

<article class="doc-entry" id="v-encode-uint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-uint" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L487" title="View source at line 487">Source</a></span></div>
<div class="doc-body">

Encode an unsigned 64-bit integer in gob wire format.
Values 0..127 emit one byte; larger values emit (256 - width) followed by big-endian bytes.

</div>
</article>

<article class="doc-entry" id="v-encoder-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a>)</code><span class="doc-sig-links"><a href="#v-encoder-encode" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L996" title="View source at line 996">Source</a></span></div>
<div class="doc-body">

Encode one value using persistent encoder state, transmitting any unseen user type descriptors.
Returns the wire bytes for this value (preceded by any new type definitions) and updated state.

</div>
</article>

<article class="doc-entry" id="v-encoder-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a></code><span class="doc-sig-links"><a href="#v-encoder-new" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L632" title="View source at line 632">Source</a></span></div>
<div class="doc-body">

Create a fresh gob encoder state with no transmitted user types.

</div>
</article>

<article class="doc-entry" id="v-encoder-type-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-type-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-EncoderState" title="text/gob.EncoderState">EncoderState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-encoder-type-id" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L643" title="View source at line 643">Source</a></span></div>
<div class="doc-body">

Query the wire type ID of a GobType if it is builtin or already transmitted.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

Render a human-readable diagnostic message for a GobError.

</div>
</article>

<article class="doc-entry" id="v-field-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-field-bool" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L295" title="View source at line 295">Source</a></span></div>
<div class="doc-body">

Extract a typed Bool field from a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-field-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-field-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L327" title="View source at line 327">Source</a></span></div>
<div class="doc-body">

Extract a typed Bytes field from a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-field-complex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-complex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code><span class="doc-sig-links"><a href="#v-field-complex" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

Extract a typed complex128 (real, imag) field from a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-field-float">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-float</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-field-float" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L319" title="View source at line 319">Source</a></span></div>
<div class="doc-body">

Extract a typed F64 field from a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-field-int">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-int</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-field-int" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L303" title="View source at line 303">Source</a></span></div>
<div class="doc-body">

Extract a typed I64 field from a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-field-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-field-string" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L335" title="View source at line 335">Source</a></span></div>
<div class="doc-body">

Extract a typed String field from a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-field-uint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-uint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Error" title="text/gob.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-field-uint" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L311" title="View source at line 311">Source</a></span></div>
<div class="doc-body">

Extract a typed U64 field from a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-is-zero">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-zero</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-zero" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L428" title="View source at line 428">Source</a></span></div>
<div class="doc-body">

Whether a GobValue is zero for struct field omission rules.
Fixed arrays and nested structs always return False because they are always transmitted.

</div>
</article>

<article class="doc-entry" id="v-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-map" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Construct a gob map value from a list of (key, value) pairs.

</div>
</article>

<article class="doc-entry" id="v-map-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)</code><span class="doc-sig-links"><a href="#v-map-entries" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L269" title="View source at line 269">Source</a></span></div>
<div class="doc-body">

Extract the key-value entries of a gob map; other values return Nil.

</div>
</article>

<article class="doc-entry" id="v-slice">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-slice" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L246" title="View source at line 246">Source</a></span></div>
<div class="doc-body">

Construct a gob slice value from a list of elements.

</div>
</article>

<article class="doc-entry" id="v-slice-items">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-items</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-slice-items" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L262" title="View source at line 262">Source</a></span></div>
<div class="doc-body">

Extract the elements of a gob slice or fixed array; other values return Nil.

</div>
</article>

<article class="doc-entry" id="v-struct">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">struct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-struct" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Construct a named gob struct value from a list of (field, value) pairs.

</div>
</article>

<article class="doc-entry" id="v-struct-field">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">struct-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-struct-field" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Look up a named field on a GobStruct value.

</div>
</article>

<article class="doc-entry" id="v-struct-fields">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">struct-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a>)</code><span class="doc-sig-links"><a href="#v-struct-fields" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

Extract the named fields of a gob struct; other values return Nil.

</div>
</article>

<article class="doc-entry" id="v-type-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-type-eq" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Structural equality between two gob type descriptors.

</div>
</article>

<article class="doc-entry" id="v-type-fields">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-FieldTypes" title="text/gob.FieldTypes">FieldTypes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>)</code><span class="doc-sig-links"><a href="#v-type-fields" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Extract the ordered field descriptors of a GobFieldTypes spine as a list.

</div>
</article>

<article class="doc-entry" id="v-type-struct">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-struct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><span class="doc-sig-links"><a href="#v-type-struct" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Construct a named gob struct type from an ordered list of field descriptors.

</div>
</article>

<article class="doc-entry" id="v-value-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-value-eq" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L376" title="View source at line 376">Source</a></span></div>
<div class="doc-body">

Exact structural equality on GobValue, using bit-exact IEEE-754 comparison for floats.

</div>
</article>

<article class="doc-entry" id="v-zero-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">zero-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-zero-value" title="Permalink">#</a><a href="/packages/stdlib/text/gob/source/#L412" title="View source at line 412">Source</a></span></div>
<div class="doc-body">

Construct the canonical zero value for any GobType descriptor.

</div>
</article>
