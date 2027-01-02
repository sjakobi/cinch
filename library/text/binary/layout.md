# text/binary/layout

Typed scalar, floating-point, complex and aggregate binary layouts with checked buffers, exact sizes and packed array kernels.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/binary/layout</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/binary/layout/source/">View source</a><a href="/packages/search/?q=%2Btext/binary/layout">Search module</a><a href="/reference-sources/text/binary/layout.cinch" download="layout.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/word](../../data/bytes/word.md), [data/char](../../data/char.md), [data/complex](../../data/complex.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/wide](../../data/wide.md), [text/binary](../binary.md).

<details class="doc-notes"><summary>Module notes</summary>

Typed fixed-size binary layouts with checked offsets, native wire order and exact float bits.
Layouts describe concrete scalars, arrays, byte fields, padding and products;
pure inverse views adapt products to application record types. Fields have no
implicit alignment. Encoding validates values before allocation and commits
caller-buffer output only after a complete private encoding succeeds.
Decoding returns fresh byte fields and a consumed count, leaving trailing input.

</details>

<details class="doc-synopsis"><summary>Synopsis (55 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Layout">Layout</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Layout</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-LayoutError">LayoutError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LayoutError</strong></code></li><li><a class="syn-name" href="#t-Order">Order</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Order</strong></code></li><li><a class="syn-name" href="#v-append">append</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-u16">append-u16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-u32">append-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-u64">append-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-uvarint">append-uvarint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-append-varint">append-varint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">append-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-array">array</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">array</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-bool">bool</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-complex-value">complex-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">complex-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/complex/#t-Complex" title="data/complex.Complex">Complex</a></code></li><li><a class="syn-name" href="#v-complex128">complex128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">complex128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code></li><li><a class="syn-name" href="#v-complex64">complex64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">complex64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>)</code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-decode-at">decode-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-at</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-decode-uvarint">decode-uvarint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-decode-varint">decode-varint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-into">encode-into</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encode-uvarint">encode-uvarint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-varint">encode-varint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-f32">f32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">f32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code></li><li><a class="syn-name" href="#v-f32-bits">f32-bits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">f32-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-f32-from-bits">f32-from-bits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">f32-from-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code></li><li><a class="syn-name" href="#v-f64">f64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-f64-bits">f64-bits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">f64-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-f64-from-bits">f64-from-bits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">f64-from-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-i16">i16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">i16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code></li><li><a class="syn-name" href="#v-i32">i32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">i32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-i64">i64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-i8">i8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">i8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I8">I8</a></code></li><li><a class="syn-name" href="#v-map">map</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">b</span></code></li><li><a class="syn-name" href="#v-max-varint16">max-varint16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-varint16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-max-varint32">max-varint32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-varint32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-max-varint64">max-varint64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-varint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-order-name">order-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">order-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-padding">padding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-pair">pair</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pair</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>)</code></li><li><a class="syn-name" href="#v-put-u16">put-u16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-put-u32">put-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-put-u64">put-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-put-uvarint">put-uvarint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-put-varint">put-varint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">put-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-read-u16">read-u16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-read-u32">read-u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-read-u64">read-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-u16">u16</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-u32">u32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-u64">u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-u8">u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-unit">unit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Layout">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Layout</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Layout" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

A typed fixed-size wire descriptor; its constructor and trusted buffer callbacks are private.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Layout"><code><strong class="tok-constructor">Layout</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> <span class="tok-constructor">BinaryAtom</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span></code><div class="doc-child-prose">Exact size, value validator, lane metadata, checked writer and checked reader.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-LayoutError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LayoutError</strong></code><span class="doc-sig-links"><a href="#t-LayoutError" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L76" title="View source at line 76">Source</a></span></div>
<div class="doc-body">

Fixed-layout, range and variable-integer failures, with exact progress where available.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ShortInput"><code><strong class="tok-constructor">ShortInput</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a></code><div class="doc-child-prose">A complete input field is unavailable: required bytes followed by available bytes.</div></li><li id="k-ShortDestination"><code><strong class="tok-constructor">ShortDestination</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a></code><div class="doc-child-prose">A complete destination field is unavailable; no caller-buffer bytes were changed.</div></li><li id="k-InvalidOffset"><code><strong class="tok-constructor">InvalidOffset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a></code><div class="doc-child-prose">The requested zero-based offset exceeds the buffer length.</div></li><li id="k-LengthMismatch"><code><strong class="tok-constructor">LengthMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a></code><div class="doc-child-prose">A byte field or fixed array has the wrong element count: expected then actual.</div></li><li id="k-IncompleteVarint"><code><strong class="tok-constructor">IncompleteVarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a></code><div class="doc-child-prose">A variable integer has no terminating byte; carries the available prefix count.</div></li><li id="k-VarintOverflow"><code><strong class="tok-constructor">VarintOverflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a></code><div class="doc-child-prose">A variable integer exceeds 64 payload bits; carries the offending prefix count.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Order">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Order</strong></code><span class="doc-sig-links"><a href="#t-Order" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Wire significance, including an explicit target-native order that retains its own name.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LittleEndian"><code><strong class="tok-constructor">LittleEndian</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a></code><div class="doc-child-prose">Least significant byte first.</div></li><li id="k-BigEndian"><code><strong class="tok-constructor">BigEndian</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a></code><div class="doc-child-prose">Most significant byte first.</div></li><li id="k-NativeEndian"><code><strong class="tok-constructor">NativeEndian</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a></code><div class="doc-child-prose">Byte significance selected by the compilation target's endianness.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-append">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Append a complete private encoding to a copied prefix, preserving both caller values.

</div>
</article>

<article class="doc-entry" id="v-append-u16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-u16" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L627" title="View source at line 627">Source</a></span></div>
<div class="doc-body">

Append an unsigned sixteen-bit field without changing the caller's prefix.

</div>
</article>

<article class="doc-entry" id="v-append-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-u32" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L631" title="View source at line 631">Source</a></span></div>
<div class="doc-body">

Append an unsigned thirty-two-bit field without changing the caller's prefix.

</div>
</article>

<article class="doc-entry" id="v-append-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-u64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L635" title="View source at line 635">Source</a></span></div>
<div class="doc-body">

Append an unsigned sixty-four-bit field without changing the caller's prefix.

</div>
</article>

<article class="doc-entry" id="v-append-uvarint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-uvarint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L675" title="View source at line 675">Source</a></span></div>
<div class="doc-body">

Append a complete unsigned varint to a copied prefix.

</div>
</article>

<article class="doc-entry" id="v-append-varint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">append-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-append-varint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L679" title="View source at line 679">Source</a></span></div>
<div class="doc-body">

Append a complete signed varint to a copied prefix.

</div>
</article>

<article class="doc-entry" id="v-array">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">array</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-array" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L563" title="View source at line 563">Source</a></span></div>
<div class="doc-body">

A fixed-count homogeneous array represented by a list; nested arrays and records are supported.
Encoding rejects length mismatches; decoding obtains its element count from the descriptor.

</div>
</article>

<article class="doc-entry" id="v-bool">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bool</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bool" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Encode False as zero and True as one; every nonzero decoded byte is True.

</div>
</article>

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L349" title="View source at line 349">Source</a></span></div>
<div class="doc-body">

An exact-size byte field. Decoded values and encoded output never retain a mutable input alias.

</div>
</article>

<article class="doc-entry" id="v-complex-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">complex-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/complex/#t-Complex" title="data/complex.Complex">Complex</a></code><span class="doc-sig-links"><a href="#v-complex-value" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L590" title="View source at line 590">Source</a></span></div>
<div class="doc-body">

The standard binary64 complex value, encoded as real then imaginary components in sixteen bytes.

</div>
</article>

<article class="doc-entry" id="v-complex128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">complex128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code><span class="doc-sig-links"><a href="#v-complex128" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L578" title="View source at line 578">Source</a></span></div>
<div class="doc-body">

A complex binary128 field represented by two binary64 components, real part first.

</div>
</article>

<article class="doc-entry" id="v-complex64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">complex64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a>)</code><span class="doc-sig-links"><a href="#v-complex64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L574" title="View source at line 574">Source</a></span></div>
<div class="doc-body">

A complex binary64 field represented by two binary32 components, real part first.

</div>
</article>

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Decode one complete value and return its consumed byte count; trailing bytes remain available.

</div>
</article>

<article class="doc-entry" id="v-decode-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-at</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<span class="tok-variable">a</span>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode-at" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Decode at a checked zero-based offset without changing the input or retaining byte-field aliases.

</div>
</article>

<article class="doc-entry" id="v-decode-uvarint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode-uvarint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L704" title="View source at line 704">Source</a></span></div>
<div class="doc-body">

Decode an unsigned varint with consumed counts, distinguishing incomplete prefixes and overflow.
Complete first-eight-byte quanta reuse the existing SWAR payload compactor.

</div>
</article>

<article class="doc-entry" id="v-decode-varint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-decode-varint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L716" title="View source at line 716">Source</a></span></div>
<div class="doc-body">

Decode a signed varint with the same checked prefix counts and full-width inverse zigzag mapping.

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Encode a validated value into one fresh complete buffer, returning no partial bytes on error.

</div>
</article>

<article class="doc-entry" id="v-encode-into">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-into</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-encode-into" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Encode into an offset only after both complete capacity and value validation succeed.
A private encoding makes nested validation failures and source/destination overlap atomic.

</div>
</article>

<article class="doc-entry" id="v-encode-uvarint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-uvarint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L651" title="View source at line 651">Source</a></span></div>
<div class="doc-body">

Encode a complete unsigned integer with its shortest base-128 representation.

</div>
</article>

<article class="doc-entry" id="v-encode-varint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-varint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L655" title="View source at line 655">Source</a></span></div>
<div class="doc-body">

Encode a signed integer by zigzag mapping all I64 values before base-128 encoding.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Render complete required/available counts, invalid offsets or variable-integer progress.

</div>
</article>

<article class="doc-entry" id="v-f32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">f32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code><span class="doc-sig-links"><a href="#v-f32" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L306" title="View source at line 306">Source</a></span></div>
<div class="doc-body">

One bit-preserving binary32 floating-point field.

</div>
</article>

<article class="doc-entry" id="v-f32-bits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">f32-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-f32-bits" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L290" title="View source at line 290">Source</a></span></div>
<div class="doc-body">

Observe all binary32 bits without arithmetic or NaN canonicalization.

</div>
</article>

<article class="doc-entry" id="v-f32-from-bits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">f32-from-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code><span class="doc-sig-links"><a href="#v-f32-from-bits" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L294" title="View source at line 294">Source</a></span></div>
<div class="doc-body">

Construct binary32 from its complete bit pattern, including signed zeros and NaN payloads.

</div>
</article>

<article class="doc-entry" id="v-f64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">f64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-f64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

One bit-preserving binary64 floating-point field.

</div>
</article>

<article class="doc-entry" id="v-f64-bits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">f64-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-f64-bits" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L298" title="View source at line 298">Source</a></span></div>
<div class="doc-body">

Observe all binary64 bits without arithmetic or NaN canonicalization.

</div>
</article>

<article class="doc-entry" id="v-f64-from-bits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">f64-from-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-f64-from-bits" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

Construct binary64 from its complete bit pattern, including signed zeros and NaN payloads.

</div>
</article>

<article class="doc-entry" id="v-i16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">i16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code><span class="doc-sig-links"><a href="#v-i16" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L270" title="View source at line 270">Source</a></span></div>
<div class="doc-body">

One signed two's-complement sixteen-bit field.

</div>
</article>

<article class="doc-entry" id="v-i32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">i32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-i32" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

One signed two's-complement thirty-two-bit field.

</div>
</article>

<article class="doc-entry" id="v-i64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">i64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-i64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L286" title="View source at line 286">Source</a></span></div>
<div class="doc-body">

One signed two's-complement sixty-four-bit field.

</div>
</article>

<article class="doc-entry" id="v-i8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">i8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I8">I8</a></code><span class="doc-sig-links"><a href="#v-i8" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L262" title="View source at line 262">Source</a></span></div>
<div class="doc-body">

One signed two's-complement eight-bit field.

</div>
</article>

<article class="doc-entry" id="v-map">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">b</span></code><span class="doc-sig-links"><a href="#v-map" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L373" title="View source at line 373">Source</a></span></div>
<div class="doc-body">

Adapt a fixed wire view to an application type with pure inverse conversions.
Round trips require the supplied conversions to be inverses on the represented domain.

</div>
</article>

<article class="doc-entry" id="v-max-varint16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-varint16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-varint16" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L639" title="View source at line 639">Source</a></span></div>
<div class="doc-body">

Maximum bytes for a base-128 integer whose value fits sixteen bits.

</div>
</article>

<article class="doc-entry" id="v-max-varint32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-varint32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-varint32" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L643" title="View source at line 643">Source</a></span></div>
<div class="doc-body">

Maximum bytes for a base-128 integer whose value fits thirty-two bits.

</div>
</article>

<article class="doc-entry" id="v-max-varint64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-varint64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-varint64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L647" title="View source at line 647">Source</a></span></div>
<div class="doc-body">

Maximum bytes for a base-128 integer whose value fits sixty-four bits.

</div>
</article>

<article class="doc-entry" id="v-order-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">order-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-order-name" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

Stable names for the three wire-order values.

</div>
</article>

<article class="doc-entry" id="v-padding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-padding" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L331" title="View source at line 331">Source</a></span></div>
<div class="doc-body">

Explicit zero-filled padding; decoding skips its bytes without requiring them to be zero.

</div>
</article>

<article class="doc-entry" id="v-pair">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pair</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> (<span class="tok-variable">a</span>, <span class="tok-variable">b</span>)</code><span class="doc-sig-links"><a href="#v-pair" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L359" title="View source at line 359">Source</a></span></div>
<div class="doc-body">

Sequence two checked fields without adding alignment or implicit padding.

</div>
</article>

<article class="doc-entry" id="v-put-u16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-put-u16" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L606" title="View source at line 606">Source</a></span></div>
<div class="doc-body">

Write an unsigned sixteen-bit field after checking its entire destination interval.

</div>
</article>

<article class="doc-entry" id="v-put-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-put-u32" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L610" title="View source at line 610">Source</a></span></div>
<div class="doc-body">

Write an unsigned thirty-two-bit field after checking its entire destination interval.

</div>
</article>

<article class="doc-entry" id="v-put-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-put-u64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L614" title="View source at line 614">Source</a></span></div>
<div class="doc-body">

Write an unsigned sixty-four-bit field after checking its entire destination interval.

</div>
</article>

<article class="doc-entry" id="v-put-uvarint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-uvarint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-put-uvarint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L667" title="View source at line 667">Source</a></span></div>
<div class="doc-body">

Write a complete unsigned varint at an offset; short destinations remain unchanged.

</div>
</article>

<article class="doc-entry" id="v-put-varint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">put-varint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-put-varint" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L671" title="View source at line 671">Source</a></span></div>
<div class="doc-body">

Write a complete signed varint at an offset; short destinations remain unchanged.

</div>
</article>

<article class="doc-entry" id="v-read-u16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-read-u16" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L594" title="View source at line 594">Source</a></span></div>
<div class="doc-body">

Read an unsigned sixteen-bit field at a checked offset in explicit or native wire order.

</div>
</article>

<article class="doc-entry" id="v-read-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-read-u32" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L598" title="View source at line 598">Source</a></span></div>
<div class="doc-body">

Read an unsigned thirty-two-bit field at a checked offset.

</div>
</article>

<article class="doc-entry" id="v-read-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Order" title="text/binary/layout.Order">Order</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-LayoutError" title="text/binary/layout.LayoutError">LayoutError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-read-u64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L602" title="View source at line 602">Source</a></span></div>
<div class="doc-body">

Read an unsigned sixty-four-bit field at a checked offset.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Exact wire bytes described by a layout, independent of its values or target alignment.

</div>
</article>

<article class="doc-entry" id="v-u16">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">u16</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-u16" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

One unsigned sixteen-bit field.

</div>
</article>

<article class="doc-entry" id="v-u32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">u32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-u32" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L274" title="View source at line 274">Source</a></span></div>
<div class="doc-body">

One unsigned thirty-two-bit field.

</div>
</article>

<article class="doc-entry" id="v-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-u64" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L282" title="View source at line 282">Source</a></span></div>
<div class="doc-body">

One unsigned sixty-four-bit field.

</div>
</article>

<article class="doc-entry" id="v-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-u8" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

One unsigned eight-bit field.

</div>
</article>

<article class="doc-entry" id="v-unit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/layout/#t-Layout" title="text/binary/layout.Layout">Layout</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-unit" title="Permalink">#</a><a href="/packages/stdlib/text/binary/layout/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Empty fixed layout; encoding emits no bytes and decoding consumes no input.

</div>
</article>
