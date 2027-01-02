# text/xml

Decode XML into namespace-aware tokens or element trees and encode tokens with escaping and indentation.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/xml</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/xml/source/">View source</a><a href="/packages/search/?q=%2Btext/xml">Search module</a><a href="/reference-sources/text/xml.cinch" download="xml.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

XML 1.0 tokenizing, namespace-aware decoding, encoding and element trees.
The decoder is an explicit state machine over the input bytes: each step
yields one token (start and end elements, character data, comments,
processing instructions and directives) and the advanced decoder. Element
and attribute prefixes are translated to their namespace URLs, end tags must
match their start tags, self-closing elements yield a start and an end, and
CDATA sections become character data. Character and the five predefined
entity references are expanded, line endings are normalized to line feeds,
and text is checked for valid UTF-8 and the XML character range; names
follow XML 1.0's name-character classes. Errors carry the line where they
were detected. Plain runs of text are scanned sixteen bytes at a time.
The encoder writes tokens with escaping, optional indentation and generated
namespace prefixes for qualified attributes, and checks that tags balance.
An element tree (a sibling spine of nodes) can be built from a document.

</details>

<details class="doc-synopsis"><summary>Synopsis (51 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Attr">Attr</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attr</strong></code></li><li><a class="syn-name" href="#t-Declaration">Declaration</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Declaration</strong></code></li><li><a class="syn-name" href="#t-Decoder">Decoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code></li><li><a class="syn-name" href="#t-Encoder">Encoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Incremental">Incremental</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Incremental</strong></code></li><li><a class="syn-name" href="#t-Node">Node</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code></li><li><a class="syn-name" href="#t-QualifiedName">QualifiedName</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">QualifiedName</strong></code></li><li><a class="syn-name" href="#t-SaxAttribute">SaxAttribute</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SaxAttribute</strong></code></li><li><a class="syn-name" href="#t-SaxDecoder">SaxDecoder</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SaxDecoder</strong></code></li><li><a class="syn-name" href="#t-SaxEvent">SaxEvent</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SaxEvent</strong></code></li><li><a class="syn-name" href="#t-SpanContext">SpanContext</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SpanContext</strong></code></li><li><a class="syn-name" href="#t-Token">Token</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Token</strong></code></li><li><a class="syn-name" href="#t-XmlName">XmlName</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XmlName</strong></code></li><li><a class="syn-name" href="#v-attr">attr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-attr-name">attr-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a></code></li><li><a class="syn-name" href="#v-attr-value">attr-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-attribute">attribute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-child-elements">child-elements</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">child-elements</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code></li><li><a class="syn-name" href="#v-decoder">decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a></code></li><li><a class="syn-name" href="#v-decoder-offset">decoder-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decoder-with-depth-limit">decoder-with-depth-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decoder-with-depth-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a></code></li><li><a class="syn-name" href="#v-document">document</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encode-token">encode-token</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-encoder">encoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-encoder-close">encoder-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-encoder-indent">encoder-indent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encoder-indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-escape-attribute">escape-attribute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape-attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-escape-text">escape-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-feed-chunk">feed-chunk</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">feed-chunk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a>)</code></li><li><a class="syn-name" href="#v-feed-end">feed-end</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">feed-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>)</code></li><li><a class="syn-name" href="#v-fold-sax">fold-sax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fold-sax</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-incremental">incremental</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">incremental</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a></code></li><li><a class="syn-name" href="#v-name-local">name-local</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-local</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-name-space">name-space</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-next">next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a>))</code></li><li><a class="syn-name" href="#v-next-raw">next-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">next-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a>))</code></li><li><a class="syn-name" href="#v-nodes">nodes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nodes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code></li><li><a class="syn-name" href="#v-parse-sax">parse-sax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-sax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>)</code></li><li><a class="syn-name" href="#v-render">render</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-sax-decoder">sax-decoder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sax-decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a></code></li><li><a class="syn-name" href="#v-sax-next">sax-next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sax-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a>))</code></li><li><a class="syn-name" href="#v-sax-next-span">sax-next-span</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sax-next-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a>))</code></li><li><a class="syn-name" href="#v-sax-span-context">sax-span-context</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sax-span-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a></code></li><li><a class="syn-name" href="#v-span-characters">span-characters</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">span-characters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-span-open">span-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">span-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxAttribute" title="text/xml.SaxAttribute">SaxAttribute</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a>)</code></li><li><a class="syn-name" href="#v-tokens">tokens</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tokens</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a>)</code></li><li><a class="syn-name" href="#v-xml-name">xml-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xml-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a></code></li><li><a class="syn-name" href="#v-xml-text">xml-text</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">xml-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Attr">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attr</strong></code><span class="doc-sig-links"><a href="#t-Attr" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

An attribute: its name and its value with references expanded.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Attr"><code><strong class="tok-constructor">Attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a></code><div class="doc-child-prose">Name, then value.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Declaration">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Declaration</strong></code><span class="doc-sig-links"><a href="#t-Declaration" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

The parsed XML declaration.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Decl"><code><strong class="tok-constructor">Decl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Declaration" title="text/xml.Declaration">Declaration</a></code><div class="doc-child-prose">Version, optional encoding label and optional standalone flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Decoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Decoder</strong></code><span class="doc-sig-links"><a href="#t-Decoder" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

Decoder state: input, offset, open elements (innermost first), prefix bindings, the end tag owed by a
self-closing element, and the depth limit (zero for none).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Decoder"><code><strong class="tok-constructor">Decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">Frame</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Encoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Encoder</strong></code><span class="doc-sig-links"><a href="#t-Encoder" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1337" title="View source at line 1337">Source</a></span></div>
<div class="doc-body">

Encoder state: output pieces (reversed), open tags (innermost first), prefix scopes (an empty entry marks
an element), attribute prefixes by URL, the last generated prefix number, the indentation prefix and unit,
depth, whether the last write opened a level, whether a newline is due, and whether anything was written.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Encoder"><code><strong class="tok-constructor">Encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

Why decoding or encoding failed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SyntaxError"><code><strong class="tok-constructor">SyntaxError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a></code><div class="doc-child-prose">Malformed input: the problem and the line where it was detected.</div></li><li id="k-UnsupportedVersion"><code><strong class="tok-constructor">UnsupportedVersion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a></code><div class="doc-child-prose">The XML declaration names a version other than 1.0.</div></li><li id="k-UnsupportedEncoding"><code><strong class="tok-constructor">UnsupportedEncoding</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a></code><div class="doc-child-prose">The XML declaration names an encoding other than UTF-8.</div></li><li id="k-DepthLimit"><code><strong class="tok-constructor">DepthLimit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a></code><div class="doc-child-prose">Elements nest deeper than the decoder's limit; the limit.</div></li><li id="k-EncodeError"><code><strong class="tok-constructor">EncodeError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a></code><div class="doc-child-prose">A token sequence that cannot be encoded, with the reason.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Incremental">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Incremental</strong></code><span class="doc-sig-links"><a href="#t-Incremental" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L563" title="View source at line 563">Source</a></span></div>
<div class="doc-body">

A SAX cursor, unread suffix, scan mode, scan offset and preceding line-feed count.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Incremental"><code><strong class="tok-constructor">Incremental</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">XmlBoundary</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a></code><div class="doc-child-prose">Retains only the pending token and the live parser state.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Node">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Node</strong></code><span class="doc-sig-links"><a href="#t-Node" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1583" title="View source at line 1583">Source</a></span></div>
<div class="doc-body">

A node in a sibling spine: each node holds the rest of its spine, and an element also holds the spine of
its children.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XmlElementNode"><code><strong class="tok-constructor">XmlElementNode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><div class="doc-child-prose">An element: name, attributes, first child (or the end), next sibling.</div></li><li id="k-XmlTextNode"><code><strong class="tok-constructor">XmlTextNode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><div class="doc-child-prose">Character data, then the next sibling.</div></li><li id="k-XmlCommentNode"><code><strong class="tok-constructor">XmlCommentNode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><div class="doc-child-prose">A comment, then the next sibling.</div></li><li id="k-XmlProcInstNode"><code><strong class="tok-constructor">XmlProcInstNode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><div class="doc-child-prose">A processing instruction, then the next sibling.</div></li><li id="k-XmlDirectiveNode"><code><strong class="tok-constructor">XmlDirectiveNode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><div class="doc-child-prose">A directive, then the next sibling.</div></li><li id="k-XmlNodesEnd"><code><strong class="tok-constructor">XmlNodesEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><div class="doc-child-prose">The end of a spine.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-QualifiedName">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">QualifiedName</strong></code><span class="doc-sig-links"><a href="#t-QualifiedName" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L279" title="View source at line 279">Source</a></span></div>
<div class="doc-body">

The local name, source prefix and resolved namespace of a SAX name.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Qualified"><code><strong class="tok-constructor">Qualified</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a></code><div class="doc-child-prose">An unprefixed name and an unbound namespace use None.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SaxAttribute">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SaxAttribute</strong></code><span class="doc-sig-links"><a href="#t-SaxAttribute" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L284" title="View source at line 284">Source</a></span></div>
<div class="doc-body">

A SAX attribute retaining the source prefix as well as the resolved namespace.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SaxAttr"><code><strong class="tok-constructor">SaxAttr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxAttribute" title="text/xml.SaxAttribute">SaxAttribute</a></code><div class="doc-child-prose">Qualified name and decoded value.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SaxDecoder">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SaxDecoder</strong></code><span class="doc-sig-links"><a href="#t-SaxDecoder" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L315" title="View source at line 315">Source</a></span></div>
<div class="doc-body">

Position in the SAX stream over an immutable input.

</div>
</article>

<article class="doc-entry" id="t-SaxEvent">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SaxEvent</strong></code><span class="doc-sig-links"><a href="#t-SaxEvent" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L294" title="View source at line 294">Source</a></span></div>
<div class="doc-body">

XML streaming events. Character and CDATA payloads are UTF-8 bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XmlStartDocument"><code><strong class="tok-constructor">XmlStartDocument</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Declaration" title="text/xml.Declaration">Declaration</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">The beginning of the document and its optional declaration.</div></li><li id="k-XmlOpen"><code><strong class="tok-constructor">XmlOpen</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxAttribute" title="text/xml.SaxAttribute">SaxAttribute</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">A start tag and its attributes in source order.</div></li><li id="k-XmlClose"><code><strong class="tok-constructor">XmlClose</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">An end tag, including the implicit close of a self-closing element.</div></li><li id="k-XmlCharacters"><code><strong class="tok-constructor">XmlCharacters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">Decoded character data.</div></li><li id="k-XmlCdata"><code><strong class="tok-constructor">XmlCdata</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">A CDATA section with its delimiters removed.</div></li><li id="k-XmlSaxComment"><code><strong class="tok-constructor">XmlSaxComment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">A comment with its delimiters removed.</div></li><li id="k-XmlInstruction"><code><strong class="tok-constructor">XmlInstruction</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">A processing instruction target and its data.</div></li><li id="k-XmlEndDocument"><code><strong class="tok-constructor">XmlEndDocument</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a></code><div class="doc-child-prose">The input ended with all elements closed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SpanContext">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SpanContext</strong></code><span class="doc-sig-links"><a href="#t-SpanContext" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L379" title="View source at line 379">Source</a></span></div>
<div class="doc-body">

Entity declarations and the current namespace bindings for materializing source spans.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SpanContext"><code><strong class="tok-constructor">SpanContext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">XmlEntity</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a></code><div class="doc-child-prose">Lookups retained from a validated source document.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Token">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Token</strong></code><span class="doc-sig-links"><a href="#t-Token" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

One unit of an XML document.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StartElement"><code><strong class="tok-constructor">StartElement</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a></code><div class="doc-child-prose">A start tag: name and attributes in document order.</div></li><li id="k-EndElement"><code><strong class="tok-constructor">EndElement</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a></code><div class="doc-child-prose">An end tag (also produced after a self-closing start tag).</div></li><li id="k-CharData"><code><strong class="tok-constructor">CharData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a></code><div class="doc-child-prose">Character data with references expanded (CDATA sections included verbatim).</div></li><li id="k-Comment"><code><strong class="tok-constructor">Comment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a></code><div class="doc-child-prose">A comment's text between &quot;&lt;!--&quot; and &quot;--&gt;&quot;.</div></li><li id="k-ProcInst"><code><strong class="tok-constructor">ProcInst</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a></code><div class="doc-child-prose">A processing instruction: its target and its instruction text.</div></li><li id="k-Directive"><code><strong class="tok-constructor">Directive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a></code><div class="doc-child-prose">A directive such as a document type declaration, between &quot;&lt;!&quot; and &quot;&gt;&quot;, with inner comments replaced by spaces.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-XmlName">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">XmlName</strong></code><span class="doc-sig-links"><a href="#t-XmlName" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

A qualified name: its namespace (a URL after decoding, a prefix in raw tokens, or empty) and local part.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-XmlName"><code><strong class="tok-constructor">XmlName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a></code><div class="doc-child-prose">Namespace, then local part.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-attr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-attr" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

Make an attribute.

</div>
</article>

<article class="doc-entry" id="v-attr-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a></code><span class="doc-sig-links"><a href="#v-attr-name" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

An attribute's name.

</div>
</article>

<article class="doc-entry" id="v-attr-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Attr" title="text/xml.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-attr-value" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

An attribute's value.

</div>
</article>

<article class="doc-entry" id="v-attribute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-attribute" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1674" title="View source at line 1674">Source</a></span></div>
<div class="doc-body">

The value of an element's attribute with a local name and no namespace.

</div>
</article>

<article class="doc-entry" id="v-child-elements">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">child-elements</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><span class="doc-sig-links"><a href="#v-child-elements" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1660" title="View source at line 1660">Source</a></span></div>
<div class="doc-body">

The child elements of an element with a local name (any namespace), in order.

</div>
</article>

<article class="doc-entry" id="v-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a></code><span class="doc-sig-links"><a href="#v-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

A decoder at the start of a document, without a depth limit.

</div>
</article>

<article class="doc-entry" id="v-decoder-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-decoder-offset" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

The byte offset of the next unread input.

</div>
</article>

<article class="doc-entry" id="v-decoder-with-depth-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decoder-with-depth-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a></code><span class="doc-sig-links"><a href="#v-decoder-with-depth-limit" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

A decoder that rejects elements nested deeper than the limit.

</div>
</article>

<article class="doc-entry" id="v-document">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">document</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><span class="doc-sig-links"><a href="#v-document" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1603" title="View source at line 1603">Source</a></span></div>
<div class="doc-body">

Parse a document into its top-level spine (the declaration, comments, the root element and any other nodes).

</div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1350" title="View source at line 1350">Source</a></span></div>
<div class="doc-body">

Encode a token sequence and check that every element is closed.

</div>
</article>

<article class="doc-entry" id="v-encode-token">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-token</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encode-token" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1363" title="View source at line 1363">Source</a></span></div>
<div class="doc-body">

Write one token.

</div>
</article>

<article class="doc-entry" id="v-encoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encoder" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1342" title="View source at line 1342">Source</a></span></div>
<div class="doc-body">

An encoder that writes tokens without added white space.

</div>
</article>

<article class="doc-entry" id="v-encoder-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encoder-close" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1356" title="View source at line 1356">Source</a></span></div>
<div class="doc-body">

Finish: the bytes written, or an error naming the innermost unclosed tag.

</div>
</article>

<article class="doc-entry" id="v-encoder-indent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encoder-indent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a></code><span class="doc-sig-links"><a href="#v-encoder-indent" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1346" title="View source at line 1346">Source</a></span></div>
<div class="doc-body">

An encoder that starts each element on a new line with the prefix and one indent per level.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-escape-attribute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape-attribute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escape-attribute" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1541" title="View source at line 1541">Source</a></span></div>
<div class="doc-body">

Escape an attribute value or other quoted text (line feeds become references).

</div>
</article>

<article class="doc-entry" id="v-escape-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">escape-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-escape-text" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1537" title="View source at line 1537">Source</a></span></div>
<div class="doc-body">

Escape character data (line feeds stay as they are).

</div>
</article>

<article class="doc-entry" id="v-feed-chunk">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">feed-chunk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a>)</code><span class="doc-sig-links"><a href="#v-feed-chunk" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L574" title="View source at line 574">Source</a></span></div>
<div class="doc-body">

Add bytes and return events that end at a complete markup boundary.

</div>
</article>

<article class="doc-entry" id="v-feed-end">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">feed-end</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>)</code><span class="doc-sig-links"><a href="#v-feed-end" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L594" title="View source at line 594">Source</a></span></div>
<div class="doc-body">

End the SAX stream and report incomplete tokens or unclosed elements.

</div>
</article>

<article class="doc-entry" id="v-fold-sax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fold-sax</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-fold-sax" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L536" title="View source at line 536">Source</a></span></div>
<div class="doc-body">

Fold SAX events without retaining them all in memory.

</div>
</article>

<article class="doc-entry" id="v-incremental">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">incremental</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Incremental" title="text/xml.Incremental">Incremental</a></code><span class="doc-sig-links"><a href="#v-incremental" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L568" title="View source at line 568">Source</a></span></div>
<div class="doc-body">

Start a SAX stream to be fed with byte chunks.

</div>
</article>

<article class="doc-entry" id="v-name-local">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-local</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name-local" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

The local part.

</div>
</article>

<article class="doc-entry" id="v-name-space">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name-space" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

The namespace part.

</div>
</article>

<article class="doc-entry" id="v-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a>))</code><span class="doc-sig-links"><a href="#v-next" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

The next token with namespaces translated and end tags matched; None at the end of the document.

</div>
</article>

<article class="doc-entry" id="v-next-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">next-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Decoder" title="text/xml.Decoder">Decoder</a>))</code><span class="doc-sig-links"><a href="#v-next-raw" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L171" title="View source at line 171">Source</a></span></div>
<div class="doc-body">

The next raw token: names keep their prefixes and end tags are not matched against start tags.

</div>
</article>

<article class="doc-entry" id="v-nodes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nodes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a></code><span class="doc-sig-links"><a href="#v-nodes" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1646" title="View source at line 1646">Source</a></span></div>
<div class="doc-body">

The nodes of a spine as a list, in order.

</div>
</article>

<article class="doc-entry" id="v-parse-sax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-sax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>)</code><span class="doc-sig-links"><a href="#v-parse-sax" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L548" title="View source at line 548">Source</a></span></div>
<div class="doc-body">

Collect SAX events in source order.

</div>
</article>

<article class="doc-entry" id="v-render">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Encoder" title="text/xml.Encoder">Encoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-render" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1695" title="View source at line 1695">Source</a></span></div>
<div class="doc-body">

Encode a spine back to XML with an encoder. Names carry decoded namespace URLs, so qualified attributes
(including namespace declarations, whose namespace is "xmlns") are written with generated prefixes.

</div>
</article>

<article class="doc-entry" id="v-sax-decoder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sax-decoder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a></code><span class="doc-sig-links"><a href="#v-sax-decoder" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L326" title="View source at line 326">Source</a></span></div>
<div class="doc-body">

Open a SAX cursor over XML bytes.

</div>
</article>

<article class="doc-entry" id="v-sax-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sax-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a>))</code><span class="doc-sig-links"><a href="#v-sax-next" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L332" title="View source at line 332">Source</a></span></div>
<div class="doc-body">

Read an event, preserving CDATA and each source prefix.

</div>
</article>

<article class="doc-entry" id="v-sax-next-span">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sax-next-span</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxEvent" title="text/xml.SaxEvent">SaxEvent</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a>))</code><span class="doc-sig-links"><a href="#v-sax-next-span" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L346" title="View source at line 346">Source</a></span></div>
<div class="doc-body">

Read an event and its source byte interval. A synthetic close has an empty interval.

</div>
</article>

<article class="doc-entry" id="v-sax-span-context">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sax-span-context</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxDecoder" title="text/xml.SaxDecoder">SaxDecoder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a></code><span class="doc-sig-links"><a href="#v-sax-span-context" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L384" title="View source at line 384">Source</a></span></div>
<div class="doc-body">

Start materializing at the document root using the stream's declarations.

</div>
</article>

<article class="doc-entry" id="v-span-characters">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">span-characters</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-span-characters" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L400" title="View source at line 400">Source</a></span></div>
<div class="doc-body">

Decode character data at a validated span. CDATA starts after its opening delimiter.

</div>
</article>

<article class="doc-entry" id="v-span-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">span-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-QualifiedName" title="text/xml.QualifiedName">QualifiedName</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SaxAttribute" title="text/xml.SaxAttribute">SaxAttribute</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-SpanContext" title="text/xml.SpanContext">SpanContext</a>)</code><span class="doc-sig-links"><a href="#v-span-open" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L390" title="View source at line 390">Source</a></span></div>
<div class="doc-body">

Decode a source start tag and produce the context for its descendants.

</div>
</article>

<article class="doc-entry" id="v-tokens">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tokens</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Error" title="text/xml.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Token" title="text/xml.Token">Token</a>)</code><span class="doc-sig-links"><a href="#v-tokens" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Decode every token of a document.

</div>
</article>

<article class="doc-entry" id="v-xml-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xml-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-XmlName" title="text/xml.XmlName">XmlName</a></code><span class="doc-sig-links"><a href="#v-xml-name" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Make a name from a namespace and a local part.

</div>
</article>

<article class="doc-entry" id="v-xml-text">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">xml-text</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/xml/#t-Node" title="text/xml.Node">Node</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-xml-text" title="Permalink">#</a><a href="/packages/stdlib/text/xml/source/#L1687" title="View source at line 1687">Source</a></span></div>
<div class="doc-body">

The character data of a node and its descendants, in document order.

</div>
</article>
