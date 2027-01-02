# text/json/codec

Typed JSON codecs for records, persistent maps, explicit key capabilities, machine integers, binary buffers and exact binary32/binary64 values.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/json/codec</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/json/codec/source/">View source</a><a href="/packages/search/?q=%2Btext/json/codec">Search module</a><a href="/reference-sources/text/json/codec.cinch" download="codec.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/array](../../data/array.md), [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/word](../../data/bytes/word.md), [data/char](../../data/char.md), [data/int](../../data/int.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [data/unicode/kernel](../../data/unicode/kernel.md), [data/wide](../../data/wide.md), [text/base64/encoding](../base64/encoding.md), [text/json/binary32](binary32.md), [text/json/value](value.md).

<details class="doc-synopsis"><summary>Synopsis (137 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Decoded">Decoded</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoded</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-Encoded">Encoded</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoded</strong></code></li><li><a class="syn-name" href="#t-FieldMatch">FieldMatch</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldMatch</strong></code></li><li><a class="syn-name" href="#t-FieldOptions">FieldOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldOptions</strong></code></li><li><a class="syn-name" href="#t-JsonField">JsonField</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JsonField</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-JsonType">JsonType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JsonType</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-Key">Key</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Key</strong> <span class="tok-variable">k</span></code></li><li><a class="syn-name" href="#t-Map">Map</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Map</strong> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#t-Methods">Methods</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Methods</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-Policies">Policies</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Policies</strong></code></li><li><a class="syn-name" href="#t-Policy">Policy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Policy</strong></code></li><li><a class="syn-name" href="#t-PolicyOption">PolicyOption</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PolicyOption</strong></code></li><li><a class="syn-name" href="#t-ReadOptions">ReadOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReadOptions</strong></code></li><li><a class="syn-name" href="#t-WriteOptions">WriteOptions</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WriteOptions</strong></code></li><li><a class="syn-name" href="#v-addressable-methods-only">addressable-methods-only</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">addressable-methods-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-allow-array-length-mismatch">allow-array-length-mismatch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">allow-array-length-mismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-bool-type">bool-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bool-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-byte-array-numbers">byte-array-numbers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-array-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-byte-key">byte-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code></li><li><a class="syn-name" href="#v-byte-slice-type">byte-slice-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-slice-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-bytes-type">bytes-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-configure-policies">configure-policies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">configure-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code></li><li><a class="syn-name" href="#v-continue-after-type-errors">continue-after-type-errors</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">continue-after-type-errors</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-custom-type">custom-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">custom-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-decoded-error">decoded-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-decoded-failure">decoded-failure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-failure</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-decoded-fatal">decoded-fatal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-fatal</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-decoded-ok">decoded-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-ok</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-decoded-result">decoded-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-result</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-decoded-value">decoded-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-decoded-with-error">decoded-with-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoded-with-error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-default-field-options">default-field-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-field-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldOptions" title="text/json/codec.FieldOptions">FieldOptions</a></code></li><li><a class="syn-name" href="#v-default-policies">default-policies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code></li><li><a class="syn-name" href="#v-default-read-options">default-read-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-read-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a></code></li><li><a class="syn-name" href="#v-default-write-options">default-write-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-write-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code></li><li><a class="syn-name" href="#v-duration-nanoseconds">duration-nanoseconds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">duration-nanoseconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-empty-policies">empty-policies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">empty-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code></li><li><a class="syn-name" href="#v-encoded-bytes">encoded-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoded-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoded-error">encoded-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoded-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code></li><li><a class="syn-name" href="#v-encoded-result">encoded-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoded-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-field">field</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-field-name">field-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-name</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-field-options">field-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">field-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldMatch" title="text/json/codec.FieldMatch">FieldMatch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldOptions" title="text/json/codec.FieldOptions">FieldOptions</a></code></li><li><a class="syn-name" href="#v-fixed-array-type">fixed-array-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fixed-array-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/array/" title="Array">Array</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-fixed-bytes-type">fixed-bytes-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fixed-bytes-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-float32-type">float32-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">float32-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code></li><li><a class="syn-name" href="#v-float64-type">float64-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">float64-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-int16-type">int16-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int16-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code></li><li><a class="syn-name" href="#v-int32-type">int32-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int32-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-int64-key">int64-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int64-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-int64-type">int64-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int64-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-int8-type">int8-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">int8-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I8">I8</a></code></li><li><a class="syn-name" href="#v-isize-type">isize-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">isize-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="Isize">Isize</a></code></li><li><a class="syn-name" href="#v-json-field-with">json-field-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">json-field-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldOptions" title="text/json/codec.FieldOptions">FieldOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-json-json-key">json-json-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">json-json-key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code></li><li><a class="syn-name" href="#v-json-map-empty">json-map-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">json-map-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-json-map-type">json-map-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">json-map-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span>)</code></li><li><a class="syn-name" href="#v-key">key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code></li><li><a class="syn-name" href="#v-key-label">key-label</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">key-label</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-list-type">list-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">list-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-loose-base64-padding">loose-base64-padding</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">loose-base64-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-loose-timestamps">loose-timestamps</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">loose-timestamps</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-map-entries">map-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-entries</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>)</code></li><li><a class="syn-name" href="#v-map-from-list">map-from-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-from-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-map-is-null">map-is-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-is-null</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-map-lookup">map-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-lookup</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-map-null">map-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-null</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-map-set">map-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-set</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code></li><li><a class="syn-name" href="#v-map-size">map-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">map-size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-marshal">marshal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-marshal-attempt">marshal-attempt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-attempt</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a></code></li><li><a class="syn-name" href="#v-marshal-indent">marshal-indent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-indent</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-marshal-value">marshal-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-marshal-with">marshal-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-methods">methods</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">methods</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-methods-with-receiver-types">methods-with-receiver-types</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">methods-with-receiver-types</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-named-bytes-as-binary">named-bytes-as-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">named-bytes-as-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-no-methods">no-methods</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">no-methods</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-nullable-type">nullable-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nullable-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code></li><li><a class="syn-name" href="#v-number-type">number-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">number-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code></li><li><a class="syn-name" href="#v-omit-empty-application-values">omit-empty-application-values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">omit-empty-application-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-policies">policies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code></li><li><a class="syn-name" href="#v-policy-enabled">policy-enabled</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">policy-enabled</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-preserve-name-delimiters">preserve-name-delimiters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preserve-name-delimiters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-preserve-scalar-null">preserve-scalar-null</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">preserve-scalar-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-quote-scalar-fields">quote-scalar-fields</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quote-scalar-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code></li><li><a class="syn-name" href="#v-raw-type">raw-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code></li><li><a class="syn-name" href="#v-read-options">read-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a></code></li><li><a class="syn-name" href="#v-read-policies">read-policies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code></li><li><a class="syn-name" href="#v-read-reject-unknown">read-reject-unknown</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-reject-unknown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-read-stringify-numbers">read-stringify-numbers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-read-use-number">read-use-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-use-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-read-with-stringify-numbers">read-with-stringify-numbers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-with-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a></code></li><li><a class="syn-name" href="#v-record-type">record-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-slice-type">slice-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">slice-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>))</code></li><li><a class="syn-name" href="#v-string-key">string-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">string-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-string-type">string-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">string-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-structural-type">structural-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">structural-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-default">type-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-default</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-is-empty">type-is-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-type-is-zero">type-is-zero</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-is-zero</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-type-kind">type-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-kind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-type-label">type-label</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-label</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-type-read-kind">type-read-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-read-kind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-type-read-name">type-read-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-read-name</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-type-with-addressable-encoder">type-with-addressable-encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-addressable-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-with-addressable-text-encoder">type-with-addressable-text-encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-addressable-text-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-with-decoder">type-with-decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-decoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-with-encoder">type-with-encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-with-methods">type-with-methods</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-methods</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-with-read-identity">type-with-read-identity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-read-identity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-with-text-decoder">type-with-text-decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-text-decoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-with-text-encoder">type-with-text-encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-with-text-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-type-write-kind">type-write-kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-write-kind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-type-write-kind-with">type-write-kind-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-write-kind-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code></li><li><a class="syn-name" href="#v-uint16-type">uint16-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint16-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-uint32-type">uint32-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint32-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-uint64-key">uint64-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint64-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-uint64-type">uint64-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint64-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-uint8-type">uint8-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uint8-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-unmarshal">unmarshal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unmarshal</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-unmarshal-with">unmarshal-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unmarshal-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-unsupported-key">unsupported-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">unsupported-key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code></li><li><a class="syn-name" href="#v-update">update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-update-value">update-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-update-with">update-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-usize-type">usize-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">usize-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="Usize">Usize</a></code></li><li><a class="syn-name" href="#v-write-addressable">write-addressable</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-addressable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-write-html">write-html</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-write-options">write-options</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code></li><li><a class="syn-name" href="#v-write-policies">write-policies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code></li><li><a class="syn-name" href="#v-write-prefix">write-prefix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-write-pretty">write-pretty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-pretty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-write-step">write-step</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-write-stringify-numbers">write-stringify-numbers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-write-with-addressability">write-with-addressability</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-with-addressability</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code></li><li><a class="syn-name" href="#v-write-with-stringify-numbers">write-with-stringify-numbers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write-with-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Decoded">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoded</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Decoded" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

A converted application value, its first error and whether continuation was refused.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Decoded"><code><strong class="tok-constructor">Decoded</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code><div class="doc-child-prose">Private value/error/fatal triple preserves successful updates before a failure.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Encoded">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoded</strong></code><span class="doc-sig-links"><a href="#t-Encoded" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L492" title="View source at line 492">Source</a></span></div>
<div class="doc-body">

An encoding outcome retains successful output or the exact prefix emitted before its first refusal.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Encoded"><code><strong class="tok-constructor">Encoded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a></code><div class="doc-child-prose">Private immutable output bytes and an optional original structured diagnostic.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FieldMatch">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldMatch</strong></code><span class="doc-sig-links"><a href="#t-FieldMatch" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1394" title="View source at line 1394">Source</a></span></div>
<div class="doc-body">

Per-field name matching takes precedence over record-wide folding behavior.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FieldDefaultMatch"><code><strong class="tok-constructor">FieldDefaultMatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldMatch" title="text/json/codec.FieldMatch">FieldMatch</a></code><div class="doc-child-prose">Match exact names first, then use the configured Unicode folding policy.</div></li><li id="k-FieldExactMatch"><code><strong class="tok-constructor">FieldExactMatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldMatch" title="text/json/codec.FieldMatch">FieldMatch</a></code><div class="doc-child-prose">Require the exact original member spelling for this field.</div></li><li id="k-FieldFoldMatch"><code><strong class="tok-constructor">FieldFoldMatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldMatch" title="text/json/codec.FieldMatch">FieldMatch</a></code><div class="doc-child-prose">Permit Unicode simple-fold matching for this field.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FieldOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FieldOptions</strong></code><span class="doc-sig-links"><a href="#t-FieldOptions" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1403" title="View source at line 1403">Source</a></span></div>
<div class="doc-body">

Immutable application field metadata, independent of reflection or source-language tags.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FieldOptions"><code><strong class="tok-constructor">FieldOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldMatch" title="text/json/codec.FieldMatch">FieldMatch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldOptions" title="text/json/codec.FieldOptions">FieldOptions</a></code><div class="doc-child-prose">Omit-empty, omit-zero, quoted scalars, embedding depth, explicitly named status and name matching.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-JsonField">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JsonField</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-JsonField" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1416" title="View source at line 1416">Source</a></span></div>
<div class="doc-body">

A field's typed projection/update callbacks are sealed together with its omission metadata.

</div>
</article>

<article class="doc-entry" id="t-JsonType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">JsonType</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-JsonType" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L337" title="View source at line 337">Source</a></span></div>
<div class="doc-body">

Explicit type metadata and conversion callbacks replace implicit runtime reflection.

</div>
</article>

<article class="doc-entry" id="t-Key">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Key</strong> <span class="tok-variable">k</span></code><span class="doc-sig-links"><a href="#t-Key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2006" title="View source at line 2006">Source</a></span></div>
<div class="doc-body">

Typed object-key capabilities make ordering and custom text/token methods explicit.

</div>
</article>

<article class="doc-entry" id="t-Map">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Map</strong> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#t-Map" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2118" title="View source at line 2118">Source</a></span></div>
<div class="doc-body">

Native immutable maps distinguish a null map from an allocated empty map.
Application keys must retain a stable total ordering while stored in a map.

</div>
</article>

<article class="doc-entry" id="t-Methods">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Methods</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Methods" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L694" title="View source at line 694">Source</a></span></div>
<div class="doc-body">

Independent JSON/text conversion methods with explicit encoding addressability requirements.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Methods"><code><strong class="tok-constructor">Methods</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span></code><div class="doc-child-prose">Private JSON/text writers and JSON/text readers; a writer pair names its addressable-only requirement.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Policies">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Policies</strong></code><span class="doc-sig-links"><a href="#t-Policies" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

An immutable set of enabled conversion policies.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Policies"><code><strong class="tok-constructor">Policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code><div class="doc-child-prose">Private twelve-bit policy mask.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Policy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Policy</strong></code><span class="doc-sig-links"><a href="#t-Policy" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

Independently selectable typed conversion semantics.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AddressableMethodsOnly"><code><strong class="tok-constructor">AddressableMethodsOnly</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Addressability-sensitive custom methods and text-first object keys.</div></li><li id="k-ByteArrayNumbers"><code><strong class="tok-constructor">ByteArrayNumbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Fixed byte arrays use numeric arrays instead of binary text.</div></li><li id="k-NamedBytesAsBinary"><code><strong class="tok-constructor">NamedBytesAsBinary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Binary text formatting permits named byte-element descriptors.</div></li><li id="k-DurationNanoseconds"><code><strong class="tok-constructor">DurationNanoseconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Duration descriptors encode an integral nanosecond count.</div></li><li id="k-PreserveNameDelimiters"><code><strong class="tok-constructor">PreserveNameDelimiters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Case-insensitive record matching preserves underscores and dashes.</div></li><li id="k-PreserveScalarNull"><code><strong class="tok-constructor">PreserveScalarNull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Null scalars retain their value and sequence elements merge.</div></li><li id="k-OmitEmptyApplicationValues"><code><strong class="tok-constructor">OmitEmptyApplicationValues</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Empty-field omission uses the application value classification.</div></li><li id="k-LooseBase64Padding"><code><strong class="tok-constructor">LooseBase64Padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Binary text permits embedded CR/LF while preserving the padded alphabet grammar.</div></li><li id="k-LooseTimestamps"><code><strong class="tok-constructor">LooseTimestamps</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Time descriptors permit the explicitly documented compatibility spellings.</div></li><li id="k-ContinueAfterTypeErrors"><code><strong class="tok-constructor">ContinueAfterTypeErrors</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Recoverable field mismatches retain the first error and continue.</div></li><li id="k-QuoteScalarFields"><code><strong class="tok-constructor">QuoteScalarFields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Quoted fields permit boolean and string values as well as numbers.</div></li><li id="k-AllowArrayLengthMismatch"><code><strong class="tok-constructor">AllowArrayLengthMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a></code><div class="doc-child-prose">Fixed arrays accept different source lengths, zeroing unused elements.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PolicyOption">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PolicyOption</strong></code><span class="doc-sig-links"><a href="#t-PolicyOption" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

One immutable policy assignment; later assignments override earlier ones.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PolicyOption"><code><strong class="tok-constructor">PolicyOption</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><div class="doc-child-prose">Private selector and its requested setting.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ReadOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReadOptions</strong></code><span class="doc-sig-links"><a href="#t-ReadOptions" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L271" title="View source at line 271">Source</a></span></div>
<div class="doc-body">

Decoding configuration independent of any particular application type.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ReadOptions"><code><strong class="tok-constructor">ReadOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a></code><div class="doc-child-prose">Preserve dynamic number spellings, reject unknown record fields and typed policies.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-WriteOptions">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">WriteOptions</strong></code><span class="doc-sig-links"><a href="#t-WriteOptions" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L221" title="View source at line 221">Source</a></span></div>
<div class="doc-body">

Encoding configuration shared by nested descriptors and the final formatter.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-WriteOptions"><code><strong class="tok-constructor">WriteOptions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code><div class="doc-child-prose">HTML escaping, pretty mode, line prefix, indentation, typed policies and nested addressability.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-addressable-methods-only">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">addressable-methods-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-addressable-methods-only" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Addressability-sensitive custom methods and text-first object keys.

</div>
</article>

<article class="doc-entry" id="v-allow-array-length-mismatch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">allow-array-length-mismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-allow-array-length-mismatch" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Fixed arrays accept different source lengths, zeroing unused elements.

</div>
</article>

<article class="doc-entry" id="v-bool-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bool-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bool-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L838" title="View source at line 838">Source</a></span></div>
<div class="doc-body">

The boolean descriptor with false as both zero and empty.

</div>
</article>

<article class="doc-entry" id="v-byte-array-numbers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-array-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-byte-array-numbers" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Fixed byte arrays use numeric arrays instead of binary text.

</div>
</article>

<article class="doc-entry" id="v-byte-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code><span class="doc-sig-links"><a href="#v-byte-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2025" title="View source at line 2025">Source</a></span></div>
<div class="doc-body">

Convert raw member-name bytes, normalizing malformed UTF-8 before sorting and JSON quoting.

</div>
</article>

<article class="doc-entry" id="v-byte-slice-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-slice-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-byte-slice-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1956" title="View source at line 1956">Source</a></span></div>
<div class="doc-body">

Nullable binary byte slices preserve the null/empty distinction and numeric-array update behavior.

</div>
</article>

<article class="doc-entry" id="v-bytes-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1924" title="View source at line 1924">Source</a></span></div>
<div class="doc-body">

Non-null binary bytes; null clears to an empty buffer and marshaling always emits binary text.

</div>
</article>

<article class="doc-entry" id="v-configure-policies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">configure-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code><span class="doc-sig-links"><a href="#v-configure-policies" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Apply assignments left to right, retaining the last setting for each policy.

</div>
</article>

<article class="doc-entry" id="v-continue-after-type-errors">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">continue-after-type-errors</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-continue-after-type-errors" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L209" title="View source at line 209">Source</a></span></div>
<div class="doc-body">

Recoverable field mismatches retain the first error and continue.

</div>
</article>

<article class="doc-entry" id="v-custom-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">custom-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-custom-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L621" title="View source at line 621">Source</a></span></div>
<div class="doc-body">

Construct a custom typed capability with explicit defaults, omission tests and update outcomes.

</div>
</article>

<article class="doc-entry" id="v-decoded-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-decoded-error" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L325" title="View source at line 325">Source</a></span></div>
<div class="doc-body">

Inspect the first retained structured conversion error.

</div>
</article>

<article class="doc-entry" id="v-decoded-failure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-failure</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-decoded-failure" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L313" title="View source at line 313">Source</a></span></div>
<div class="doc-body">

Construct an unrecoverable custom conversion refusal while retaining the supplied value.

</div>
</article>

<article class="doc-entry" id="v-decoded-fatal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-fatal</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-decoded-fatal" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

Whether a custom callback or syntax failure stopped subsequent updates.

</div>
</article>

<article class="doc-entry" id="v-decoded-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-ok</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-decoded-ok" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Construct a successful descriptor result.

</div>
</article>

<article class="doc-entry" id="v-decoded-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-result</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-decoded-result" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L333" title="View source at line 333">Source</a></span></div>
<div class="doc-body">

Require successful conversion when a partial application value is not useful.

</div>
</article>

<article class="doc-entry" id="v-decoded-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-decoded-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L321" title="View source at line 321">Source</a></span></div>
<div class="doc-body">

Read the resulting application value even when conversion also reported an error.

</div>
</article>

<article class="doc-entry" id="v-decoded-with-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoded-with-error</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-decoded-with-error" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Construct a recoverable type/range mismatch while retaining the supplied value.

</div>
</article>

<article class="doc-entry" id="v-default-field-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-field-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldOptions" title="text/json/codec.FieldOptions">FieldOptions</a></code><span class="doc-sig-links"><a href="#v-default-field-options" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1412" title="View source at line 1412">Source</a></span></div>
<div class="doc-body">

Ordinary visible fields participate at depth zero without omission or quoting.

</div>
</article>

<article class="doc-entry" id="v-default-policies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code><span class="doc-sig-links"><a href="#v-default-policies" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Established permissive, merge-preserving typed conversion semantics.

</div>
</article>

<article class="doc-entry" id="v-default-read-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-read-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a></code><span class="doc-sig-links"><a href="#v-default-read-options" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L280" title="View source at line 280">Source</a></span></div>
<div class="doc-body">

Floating dynamic numbers, ignored unknown fields and established merge semantics.

</div>
</article>

<article class="doc-entry" id="v-default-write-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-write-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code><span class="doc-sig-links"><a href="#v-default-write-options" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L230" title="View source at line 230">Source</a></span></div>
<div class="doc-body">

Compact encoding with HTML escaping and established typed semantics.

</div>
</article>

<article class="doc-entry" id="v-duration-nanoseconds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">duration-nanoseconds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-duration-nanoseconds" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Duration descriptors encode an integral nanosecond count.

</div>
</article>

<article class="doc-entry" id="v-empty-policies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">empty-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code><span class="doc-sig-links"><a href="#v-empty-policies" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L151" title="View source at line 151">Source</a></span></div>
<div class="doc-body">

Explicitly disable all conversion choices before applying selected assignments.

</div>
</article>

<article class="doc-entry" id="v-encoded-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoded-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoded-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L497" title="View source at line 497">Source</a></span></div>
<div class="doc-body">

Export an independent copy of successful output or the retained partial prefix.

</div>
</article>

<article class="doc-entry" id="v-encoded-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoded-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a></code><span class="doc-sig-links"><a href="#v-encoded-error" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L501" title="View source at line 501">Source</a></span></div>
<div class="doc-body">

Inspect the original diagnostic without exposing internal output-transport wrappers.

</div>
</article>

<article class="doc-entry" id="v-encoded-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoded-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoded-result" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L505" title="View source at line 505">Source</a></span></div>
<div class="doc-body">

Require successful encoding when a partial output prefix is not useful.

</div>
</article>

<article class="doc-entry" id="v-field">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-field" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1511" title="View source at line 1511">Source</a></span></div>
<div class="doc-body">

Construct an ordinary visible field without omission, quoting or embedding metadata.

</div>
</article>

<article class="doc-entry" id="v-field-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-name</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-field-name" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1421" title="View source at line 1421">Source</a></span></div>
<div class="doc-body">

Inspect a field's declared JSON member name.

</div>
</article>

<article class="doc-entry" id="v-field-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">field-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldMatch" title="text/json/codec.FieldMatch">FieldMatch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldOptions" title="text/json/codec.FieldOptions">FieldOptions</a></code><span class="doc-sig-links"><a href="#v-field-options" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1408" title="View source at line 1408">Source</a></span></div>
<div class="doc-body">

Configure explicit omission, quoting, embedding dominance and member-name matching.

</div>
</article>

<article class="doc-entry" id="v-fixed-array-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fixed-array-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/array/" title="Array">Array</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-fixed-array-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1138" title="View source at line 1138">Source</a></span></div>
<div class="doc-body">

Compose an exact fixed-array descriptor with immutable element defaults and checked lengths.

</div>
</article>

<article class="doc-entry" id="v-fixed-bytes-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fixed-bytes-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-fixed-bytes-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1993" title="View source at line 1993">Source</a></span></div>
<div class="doc-body">

Fixed-size owned byte buffers, numeric by default, with explicit binary-string alternate policy.

</div>
</article>

<article class="doc-entry" id="v-float32-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">float32-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F32">F32</a></code><span class="doc-sig-links"><a href="#v-float32-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1310" title="View source at line 1310">Source</a></span></div>
<div class="doc-body">

The finite binary32 descriptor with exact rounding and shortest JSON decimal formatting.

</div>
</article>

<article class="doc-entry" id="v-float64-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">float64-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-float64-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1286" title="View source at line 1286">Source</a></span></div>
<div class="doc-body">

The finite binary64 descriptor with shortest JSON decimal formatting.

</div>
</article>

<article class="doc-entry" id="v-int16-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int16-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code><span class="doc-sig-links"><a href="#v-int16-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1789" title="View source at line 1789">Source</a></span></div>
<div class="doc-body">

Signed sixteen-bit integers with exact range refusal.

</div>
</article>

<article class="doc-entry" id="v-int32-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int32-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-int32-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1792" title="View source at line 1792">Source</a></span></div>
<div class="doc-body">

Signed thirty-two-bit integers with exact range refusal.

</div>
</article>

<article class="doc-entry" id="v-int64-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int64-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-int64-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2188" title="View source at line 2188">Source</a></span></div>
<div class="doc-body">

Signed64 keys use exact decimal text and original member-name range diagnostics.

</div>
</article>

<article class="doc-entry" id="v-int64-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int64-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-int64-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L889" title="View source at line 889">Source</a></span></div>
<div class="doc-body">

The exact signed 64-bit integer descriptor.

</div>
</article>

<article class="doc-entry" id="v-int8-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">int8-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I8">I8</a></code><span class="doc-sig-links"><a href="#v-int8-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1786" title="View source at line 1786">Source</a></span></div>
<div class="doc-body">

Signed eight-bit integers with exact range refusal.

</div>
</article>

<article class="doc-entry" id="v-isize-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">isize-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="Isize">Isize</a></code><span class="doc-sig-links"><a href="#v-isize-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1795" title="View source at line 1795">Source</a></span></div>
<div class="doc-body">

Target-width signed integers with platform-specific checked bounds.

</div>
</article>

<article class="doc-entry" id="v-json-field-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">json-field-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span> <span class="tok-variable">b</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-FieldOptions" title="text/json/codec.FieldOptions">FieldOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">b</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">b</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-json-field-with" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1502" title="View source at line 1502">Source</a></span></div>
<div class="doc-body">

Construct one typed field using explicit projection and functional replacement capabilities.

</div>
</article>

<article class="doc-entry" id="v-json-json-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">json-json-key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code><span class="doc-sig-links"><a href="#v-json-json-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2101" title="View source at line 2101">Source</a></span></div>
<div class="doc-body">

Use typed JSON key capabilities with numeric stringification and explicit invalid-member-name errors.
Dedicated string/integer key descriptors provide their ordinary primitive text rules.

</div>
</article>

<article class="doc-entry" id="v-json-map-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">json-map-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-json-map-empty" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2127" title="View source at line 2127">Source</a></span></div>
<div class="doc-body">

Construct an allocated empty map, which marshals as an empty object.

</div>
</article>

<article class="doc-entry" id="v-json-map-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">json-map-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span>)</code><span class="doc-sig-links"><a href="#v-json-map-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2294" title="View source at line 2294">Source</a></span></div>
<div class="doc-body">

Compose a map descriptor with explicit key capabilities, sorted encoding and logarithmic updates.
The same application ordering must be used to construct prior map values.

</div>
</article>

<article class="doc-entry" id="v-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Member" title="text/json/value.Member">Member</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">k</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code><span class="doc-sig-links"><a href="#v-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2013" title="View source at line 2013">Source</a></span></div>
<div class="doc-body">

Construct an object-key descriptor with explicit comparator and conversion capabilities.

</div>
</article>

<article class="doc-entry" id="v-key-label">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">key-label</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-key-label" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2109" title="View source at line 2109">Source</a></span></div>
<div class="doc-body">

Observe the declared application key family.

</div>
</article>

<article class="doc-entry" id="v-list-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">list-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-list-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1070" title="View source at line 1070">Source</a></span></div>
<div class="doc-body">

Compose non-null arrays represented by ordinary immutable lists.

</div>
</article>

<article class="doc-entry" id="v-loose-base64-padding">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">loose-base64-padding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-loose-base64-padding" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

Binary text permits embedded CR/LF while preserving the padded alphabet grammar.

</div>
</article>

<article class="doc-entry" id="v-loose-timestamps">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">loose-timestamps</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-loose-timestamps" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L205" title="View source at line 205">Source</a></span></div>
<div class="doc-body">

Time descriptors permit the explicitly documented compatibility spellings.

</div>
</article>

<article class="doc-entry" id="v-map-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-entries</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>)</code><span class="doc-sig-links"><a href="#v-map-entries" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2147" title="View source at line 2147">Source</a></span></div>
<div class="doc-body">

Enumerate application keys in their comparator's order, independently of encoded JSON name sorting.

</div>
</article>

<article class="doc-entry" id="v-map-from-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-from-list</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<span class="tok-variable">k</span>, <span class="tok-variable">v</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-map-from-list" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2155" title="View source at line 2155">Source</a></span></div>
<div class="doc-body">

Construct an allocated map from ordered entries; later comparator-equal keys replace earlier ones.

</div>
</article>

<article class="doc-entry" id="v-map-is-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-is-null</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-map-is-null" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2131" title="View source at line 2131">Source</a></span></div>
<div class="doc-body">

Observe nullness independently of the number of stored members.

</div>
</article>

<article class="doc-entry" id="v-map-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-lookup</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-map-lookup" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2139" title="View source at line 2139">Source</a></span></div>
<div class="doc-body">

Look up one application key along a logarithmically bounded tail traversal.

</div>
</article>

<article class="doc-entry" id="v-map-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-null</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-map-null" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2123" title="View source at line 2123">Source</a></span></div>
<div class="doc-body">

Construct a null map retaining the supplied key family's ordering capability.

</div>
</article>

<article class="doc-entry" id="v-map-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-set</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span></code><span class="doc-sig-links"><a href="#v-map-set" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2143" title="View source at line 2143">Source</a></span></div>
<div class="doc-body">

Persistently insert or replace an application key, allocating a null map on its first insertion.

</div>
</article>

<article class="doc-entry" id="v-map-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">map-size</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span> <span class="tok-variable">v</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Map" title="text/json/codec.Map">Map</a> <span class="tok-variable">k</span> <span class="tok-variable">v</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-map-size" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2135" title="View source at line 2135">Source</a></span></div>
<div class="doc-body">

Read the cached map size in constant time.

</div>
</article>

<article class="doc-entry" id="v-marshal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L525" title="View source at line 525">Source</a></span></div>
<div class="doc-body">

Marshal one complete compact value with established defaults.

</div>
</article>

<article class="doc-entry" id="v-marshal-attempt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-attempt</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Encoded" title="text/json/codec.Encoded">Encoded</a></code><span class="doc-sig-links"><a href="#v-marshal-attempt" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L509" title="View source at line 509">Source</a></span></div>
<div class="doc-body">

Marshal with policy-selected partial output and the original error family on failure.

</div>
</article>

<article class="doc-entry" id="v-marshal-indent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-indent</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-indent" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L529" title="View source at line 529">Source</a></span></div>
<div class="doc-body">

Marshal one value with an explicit indentation pass, including empty prefix and step strings.

</div>
</article>

<article class="doc-entry" id="v-marshal-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L408" title="View source at line 408">Source</a></span></div>
<div class="doc-body">

Encode one compact fragment with a directly inspectable original error family.
Complete-fragment callbacks return their own refusal without exposing the
private partial-output transport used between ordinary containers.

</div>
</article>

<article class="doc-entry" id="v-marshal-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-with" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L519" title="View source at line 519">Source</a></span></div>
<div class="doc-body">

Marshal one complete value using explicit HTML, indentation and conversion policies.

</div>
</article>

<article class="doc-entry" id="v-methods">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">methods</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-methods" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L699" title="View source at line 699">Source</a></span></div>
<div class="doc-body">

Compose optional methods; JSON takes precedence over text in each direction when its encoding receiver is eligible.

</div>
</article>

<article class="doc-entry" id="v-methods-with-receiver-types">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">methods-with-receiver-types</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-methods-with-receiver-types" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L707" title="View source at line 707">Source</a></span></div>
<div class="doc-body">

Set the independently named JSON and text encoding receivers without changing the application value type.

</div>
</article>

<article class="doc-entry" id="v-named-bytes-as-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">named-bytes-as-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-named-bytes-as-binary" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Binary text formatting permits named byte-element descriptors.

</div>
</article>

<article class="doc-entry" id="v-no-methods">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">no-methods</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-no-methods" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L703" title="View source at line 703">Source</a></span></div>
<div class="doc-body">

An empty method set preserves every ordinary descriptor capability.

</div>
</article>

<article class="doc-entry" id="v-nullable-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nullable-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <span class="tok-variable">a</span>)</code><span class="doc-sig-links"><a href="#v-nullable-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L963" title="View source at line 963">Source</a></span></div>
<div class="doc-body">

Compose an explicit nullable/pointee descriptor with ordinary typed update semantics.

</div>
</article>

<article class="doc-entry" id="v-number-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">number-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Number" title="text/json/value.Number">Number</a></code><span class="doc-sig-links"><a href="#v-number-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L921" title="View source at line 921">Source</a></span></div>
<div class="doc-body">

Exact number lexemes with checked conversions and an absent-spelling zero default.

</div>
</article>

<article class="doc-entry" id="v-omit-empty-application-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">omit-empty-application-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-omit-empty-application-values" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Empty-field omission uses the application value classification.

</div>
</article>

<article class="doc-entry" id="v-policies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code><span class="doc-sig-links"><a href="#v-policies" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Configure the established defaults using explicit immutable assignments.

</div>
</article>

<article class="doc-entry" id="v-policy-enabled">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">policy-enabled</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policy" title="text/json/codec.Policy">Policy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-policy-enabled" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Inspect one named policy without revealing its representation.

</div>
</article>

<article class="doc-entry" id="v-preserve-name-delimiters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preserve-name-delimiters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-preserve-name-delimiters" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Case-insensitive record matching preserves underscores and dashes.

</div>
</article>

<article class="doc-entry" id="v-preserve-scalar-null">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">preserve-scalar-null</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-preserve-scalar-null" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L193" title="View source at line 193">Source</a></span></div>
<div class="doc-body">

Null scalars retain their value and sequence elements merge.

</div>
</article>

<article class="doc-entry" id="v-quote-scalar-fields">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quote-scalar-fields</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-PolicyOption" title="text/json/codec.PolicyOption">PolicyOption</a></code><span class="doc-sig-links"><a href="#v-quote-scalar-fields" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L213" title="View source at line 213">Source</a></span></div>
<div class="doc-body">

Quoted fields permit boolean and string values as well as numbers.

</div>
</article>

<article class="doc-entry" id="v-raw-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-RawMessage" title="text/json/value.RawMessage">RawMessage</a></code><span class="doc-sig-links"><a href="#v-raw-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L943" title="View source at line 943">Source</a></span></div>
<div class="doc-body">

Owned raw JSON fragments with copying assignment and validated marshaling.

</div>
</article>

<article class="doc-entry" id="v-read-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a></code><span class="doc-sig-links"><a href="#v-read-options" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L276" title="View source at line 276">Source</a></span></div>
<div class="doc-body">

Construct immutable decoding options without mutating an existing decoder branch.

</div>
</article>

<article class="doc-entry" id="v-read-policies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code><span class="doc-sig-links"><a href="#v-read-policies" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Typed conversion choices used while applying a decoded value.

</div>
</article>

<article class="doc-entry" id="v-read-reject-unknown">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-reject-unknown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-read-reject-unknown" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

Whether a member unmatched by a record descriptor is an error.

</div>
</article>

<article class="doc-entry" id="v-read-stringify-numbers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-read-stringify-numbers" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L296" title="View source at line 296">Source</a></span></div>
<div class="doc-body">

Whether numeric descriptors require quoted source numbers in this nested context.

</div>
</article>

<article class="doc-entry" id="v-read-use-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-use-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-read-use-number" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L284" title="View source at line 284">Source</a></span></div>
<div class="doc-body">

Whether dynamic-value decoding preserves exact numbers instead of converting to floats.

</div>
</article>

<article class="doc-entry" id="v-read-with-stringify-numbers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-with-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a></code><span class="doc-sig-links"><a href="#v-read-with-stringify-numbers" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L300" title="View source at line 300">Source</a></span></div>
<div class="doc-body">

Select nested numeric quoting without changing dynamic-number or unknown-field policies.

</div>
</article>

<article class="doc-entry" id="v-record-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonField" title="text/json/codec.JsonField">JsonField</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-record-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1686" title="View source at line 1686">Source</a></span></div>
<div class="doc-body">

Construct a record descriptor with explicit default/zero capabilities and compiled field dominance.

</div>
</article>

<article class="doc-entry" id="v-slice-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">slice-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-variable">a</span>))</code><span class="doc-sig-links"><a href="#v-slice-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1074" title="View source at line 1074">Source</a></span></div>
<div class="doc-body">

Distinguish a null sequence from a present empty array using an explicit optional list.

</div>
</article>

<article class="doc-entry" id="v-string-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">string-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-string-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2159" title="View source at line 2159">Source</a></span></div>
<div class="doc-body">

String keys preserve exact decoded spelling and sort by their encoded UTF-8 bytes.

</div>
</article>

<article class="doc-entry" id="v-string-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">string-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-string-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L852" title="View source at line 852">Source</a></span></div>
<div class="doc-body">

The scalar-string descriptor with empty text as both zero and empty.

</div>
</article>

<article class="doc-entry" id="v-structural-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">structural-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-structural-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L635" title="View source at line 635">Source</a></span></div>
<div class="doc-body">

Compose a structural descriptor with an explicit category and validated output; child errors retain their original identity.
The category controls containing-field quoting. Successful callback fragments
are checked as complete JSON values before entering a containing descriptor.

</div>
</article>

<article class="doc-entry" id="v-type-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-default</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-default" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L386" title="View source at line 386">Source</a></span></div>
<div class="doc-body">

Construct a fresh default application value through its descriptor capability.

</div>
</article>

<article class="doc-entry" id="v-type-is-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-is-empty</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-type-is-empty" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L394" title="View source at line 394">Source</a></span></div>
<div class="doc-body">

Apply the descriptor's application empty classifier.

</div>
</article>

<article class="doc-entry" id="v-type-is-zero">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-is-zero</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-type-is-zero" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L390" title="View source at line 390">Source</a></span></div>
<div class="doc-body">

Apply the descriptor's application zero classifier.

</div>
</article>

<article class="doc-entry" id="v-type-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-kind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-type-kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L342" title="View source at line 342">Source</a></span></div>
<div class="doc-body">

Established write representation category; custom/raw fragments use the explicit unspecified category.

</div>
</article>

<article class="doc-entry" id="v-type-label">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-label</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-type-label" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

Application type name attached to structured conversion failures.

</div>
</article>

<article class="doc-entry" id="v-type-read-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-read-kind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-type-read-kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L354" title="View source at line 354">Source</a></span></div>
<div class="doc-body">

Inspect the decoding category independently of encoding methods and their field-quoting behavior.

</div>
</article>

<article class="doc-entry" id="v-type-read-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-read-name</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-type-read-name" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

Inspect the independent root name used when reporting an application field path.

</div>
</article>

<article class="doc-entry" id="v-type-with-addressable-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-addressable-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-addressable-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L657" title="View source at line 657">Source</a></span></div>
<div class="doc-body">

Add an addressable-only JSON encoder with ordinary fallback for nonaddressable application values.

</div>
</article>

<article class="doc-entry" id="v-type-with-addressable-text-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-addressable-text-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-addressable-text-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L661" title="View source at line 661">Source</a></span></div>
<div class="doc-body">

Add an addressable-only text encoder with ordinary fallback and the current HTML escaping policy.

</div>
</article>

<article class="doc-entry" id="v-type-with-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-decoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L665" title="View source at line 665">Source</a></span></div>
<div class="doc-body">

Replace only JSON decoding, preserving ordinary encoding and its containing-field quoting behavior.

</div>
</article>

<article class="doc-entry" id="v-type-with-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L641" title="View source at line 641">Source</a></span></div>
<div class="doc-body">

Replace only JSON encoding, preserving ordinary decoding, defaults and application omission predicates.
Successful method fragments are validated and snapshotted before joining a
containing value. A method controls its own encoding representation.

</div>
</article>

<article class="doc-entry" id="v-type-with-methods">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-methods</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Methods" title="text/json/codec.Methods">Methods</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-methods" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L823" title="View source at line 823">Source</a></span></div>
<div class="doc-body">

Install independent methods while preserving defaults, omission predicates and ordinary fallback capabilities.

</div>
</article>

<article class="doc-entry" id="v-type-with-read-identity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-read-identity</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-read-identity" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L381" title="View source at line 381">Source</a></span></div>
<div class="doc-body">

Supply independent application and root reporting names without inferring identities from display labels.

</div>
</article>

<article class="doc-entry" id="v-type-with-text-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-text-decoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-text-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L689" title="View source at line 689">Source</a></span></div>
<div class="doc-body">

Replace only text decoding, preserving encoding and passing independently owned decoded string bytes.

</div>
</article>

<article class="doc-entry" id="v-type-with-text-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-with-text-encoder</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-type-with-text-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L676" title="View source at line 676">Source</a></span></div>
<div class="doc-body">

Replace only text encoding; method output is a JSON string and ordinary decoding retains its original kind.

</div>
</article>

<article class="doc-entry" id="v-type-write-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-write-kind</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-type-write-kind" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L346" title="View source at line 346">Source</a></span></div>
<div class="doc-body">

Inspect the encoding category independently of decoding methods and their field-quoting behavior.

</div>
</article>

<article class="doc-entry" id="v-type-write-kind-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-write-kind-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Kind" title="text/json/value.Kind">Kind</a></code><span class="doc-sig-links"><a href="#v-type-write-kind-with" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L350" title="View source at line 350">Source</a></span></div>
<div class="doc-body">

Inspect the encoding category in the exact context used to select an encoding method.

</div>
</article>

<article class="doc-entry" id="v-uint16-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint16-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-uint16-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1801" title="View source at line 1801">Source</a></span></div>
<div class="doc-body">

Unsigned sixteen-bit integers with exact range refusal.

</div>
</article>

<article class="doc-entry" id="v-uint32-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint32-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-uint32-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1804" title="View source at line 1804">Source</a></span></div>
<div class="doc-body">

Unsigned thirty-two-bit integers with exact range refusal.

</div>
</article>

<article class="doc-entry" id="v-uint64-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint64-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-uint64-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2194" title="View source at line 2194">Source</a></span></div>
<div class="doc-body">

Unsigned64 keys use full-range decimal text and eight-digit SWAR conversion blocks.

</div>
</article>

<article class="doc-entry" id="v-uint64-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint64-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-uint64-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1744" title="View source at line 1744">Source</a></span></div>
<div class="doc-body">

Full-range unsigned64 numbers with checked parsing and SWAR decimal blocks.

</div>
</article>

<article class="doc-entry" id="v-uint8-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uint8-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-uint8-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1798" title="View source at line 1798">Source</a></span></div>
<div class="doc-body">

Unsigned eight-bit integers with exact range refusal.

</div>
</article>

<article class="doc-entry" id="v-unmarshal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unmarshal</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-unmarshal" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L589" title="View source at line 589">Source</a></span></div>
<div class="doc-body">

Decode into a fresh default value, rejecting syntax and conversion failures.

</div>
</article>

<article class="doc-entry" id="v-unmarshal-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unmarshal-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-unmarshal-with" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L585" title="View source at line 585">Source</a></span></div>
<div class="doc-body">

Decode into a fresh default value with explicit conversion policies.

</div>
</article>

<article class="doc-entry" id="v-unsupported-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">unsupported-key</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">k</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">k</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Key" title="text/json/codec.Key">Key</a> <span class="tok-variable">k</span></code><span class="doc-sig-links"><a href="#v-unsupported-key" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L2105" title="View source at line 2105">Source</a></span></div>
<div class="doc-body">

Declare an application key family that has no JSON conversion capability.

</div>
</article>

<article class="doc-entry" id="v-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-update" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L581" title="View source at line 581">Source</a></span></div>
<div class="doc-body">

Decode into an existing application value with established defaults and partial-update reporting.

</div>
</article>

<article class="doc-entry" id="v-update-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update-value</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Value" title="text/json/value.Value">Value</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-update-value" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L416" title="View source at line 416">Source</a></span></div>
<div class="doc-body">

Apply a retained source value through its immutable typed update capability.

</div>
</article>

<article class="doc-entry" id="v-update-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update-with</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-ReadOptions" title="text/json/codec.ReadOptions">ReadOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Decoded" title="text/json/codec.Decoded">Decoded</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-update-with" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L533" title="View source at line 533">Source</a></span></div>
<div class="doc-body">

Apply policy-selected syntax validation while retaining advanced values and the first original refusal.

</div>
</article>

<article class="doc-entry" id="v-usize-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">usize-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="Usize">Usize</a></code><span class="doc-sig-links"><a href="#v-usize-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L1807" title="View source at line 1807">Source</a></span></div>
<div class="doc-body">

Target-width unsigned integers with platform-specific checked bounds.

</div>
</article>

<article class="doc-entry" id="v-write-addressable">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-addressable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-write-addressable" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L262" title="View source at line 262">Source</a></span></div>
<div class="doc-body">

Whether the current application value permits an addressable-only encoding method.

</div>
</article>

<article class="doc-entry" id="v-write-html">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-html</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-write-html" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L234" title="View source at line 234">Source</a></span></div>
<div class="doc-body">

Whether string and raw fragments escape HTML-sensitive characters.

</div>
</article>

<article class="doc-entry" id="v-write-options">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-options</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code><span class="doc-sig-links"><a href="#v-write-options" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L226" title="View source at line 226">Source</a></span></div>
<div class="doc-body">

Construct explicit options; pretty mode remains distinct from an empty indentation string.

</div>
</article>

<article class="doc-entry" id="v-write-policies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-policies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-Policies" title="text/json/codec.Policies">Policies</a></code><span class="doc-sig-links"><a href="#v-write-policies" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L250" title="View source at line 250">Source</a></span></div>
<div class="doc-body">

Typed conversion choices used while constructing a value fragment.

</div>
</article>

<article class="doc-entry" id="v-write-prefix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-prefix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-write-prefix" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L242" title="View source at line 242">Source</a></span></div>
<div class="doc-body">

Prefix inserted before each continuation line.

</div>
</article>

<article class="doc-entry" id="v-write-pretty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-pretty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-write-pretty" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

Whether a final whole-value indentation pass is requested.

</div>
</article>

<article class="doc-entry" id="v-write-step">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-step</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-write-step" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L246" title="View source at line 246">Source</a></span></div>
<div class="doc-body">

Indentation inserted once per container depth.

</div>
</article>

<article class="doc-entry" id="v-write-stringify-numbers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-write-stringify-numbers" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L254" title="View source at line 254">Source</a></span></div>
<div class="doc-body">

Whether numeric descriptors encode their values as JSON strings in this nested context.

</div>
</article>

<article class="doc-entry" id="v-write-with-addressability">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-with-addressability</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code><span class="doc-sig-links"><a href="#v-write-with-addressability" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

Select an explicit application reference boundary while retaining every other encoding option.
This metadata permits method selection without exposing an application address.

</div>
</article>

<article class="doc-entry" id="v-write-with-stringify-numbers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write-with-stringify-numbers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-WriteOptions" title="text/json/codec.WriteOptions">WriteOptions</a></code><span class="doc-sig-links"><a href="#v-write-with-stringify-numbers" title="Permalink">#</a><a href="/packages/stdlib/text/json/codec/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Select nested numeric quoting without changing HTML or indentation configuration.

</div>
</article>
