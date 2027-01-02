# text/rpc

Pure JSON-RPC 1.0/2.0 (single, notification, batch) and length-prefixed gob-RPC wire codecs, envelopes, and standard error codes.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/rpc</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/rpc/source/">View source</a><a href="/packages/search/?q=%2Btext/rpc">Search module</a><a href="/reference-sources/text/rpc.cinch" download="rpc.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/json](../data/json.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/gob](gob.md), [text/json](json.md), [text/parse](parse.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure sans-I/O RPC framing and wire codecs for JSON-RPC 1.0, JSON-RPC 2.0, and binary gob-RPC.
Provides request and response models, standard JSON-RPC 2.0 error codes, single and batch
JSON-RPC encoding and decoding with automatic version detection and notification handling,
4-byte big-endian length-prefixed binary framing with configurable size limits, and typed
gob-RPC request/response framing over Text.Gob values.

</details>

<details class="doc-synopsis"><summary>Synopsis (71 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CodecKind">CodecKind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CodecKind</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-FrameError">FrameError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FrameError</strong></code></li><li><a class="syn-name" href="#t-GobRpcRequest">GobRpcRequest</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GobRpcRequest</strong></code></li><li><a class="syn-name" href="#t-GobRpcResponse">GobRpcResponse</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GobRpcResponse</strong></code></li><li><a class="syn-name" href="#t-Id">Id</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Id</strong></code></li><li><a class="syn-name" href="#t-Request">Request</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Request</strong></code></li><li><a class="syn-name" href="#t-Response">Response</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Response</strong></code></li><li><a class="syn-name" href="#v-codec-eq">codec-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">codec-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-default-max-frame-bytes">default-max-frame-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">default-max-frame-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-err-internal-error">err-internal-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-err-invalid-params">err-invalid-params</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-invalid-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-err-invalid-request">err-invalid-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-invalid-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-err-method-not-found">err-method-not-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-method-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-err-parse-error">err-parse-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">err-parse-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-error">error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code></li><li><a class="syn-name" href="#v-error-code">error-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-error-eq">error-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-with-data">error-with-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-with-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code></li><li><a class="syn-name" href="#v-frame-decode">frame-decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-frame-encode">frame-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-frame-error-message">frame-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">frame-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-gob-infer-type">gob-infer-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gob-infer-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code></li><li><a class="syn-name" href="#v-gobrpc-decode-request">gobrpc-decode-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-gobrpc-decode-request-payload">gobrpc-decode-request-payload</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-request-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a></code></li><li><a class="syn-name" href="#v-gobrpc-decode-response">gobrpc-decode-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-gobrpc-decode-response-payload">gobrpc-decode-response-payload</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-response-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a></code></li><li><a class="syn-name" href="#v-gobrpc-encode-request">gobrpc-encode-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-gobrpc-encode-request-limit">gobrpc-encode-request-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-request-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-gobrpc-encode-response">gobrpc-encode-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-gobrpc-encode-response-limit">gobrpc-encode-response-limit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-response-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-gobrpc-request-body">gobrpc-request-body</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-request-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-gobrpc-request-method">gobrpc-request-method</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-request-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-gobrpc-request-seq">gobrpc-request-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-request-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-gobrpc-response-result">gobrpc-response-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-response-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code></li><li><a class="syn-name" href="#v-gobrpc-response-seq">gobrpc-response-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gobrpc-response-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-id-eq">id-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">id-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-id-from-json">id-from-json</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">id-from-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code></li><li><a class="syn-name" href="#v-id-to-json">id-to-json</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">id-to-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li><li><a class="syn-name" href="#v-internal-error">internal-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code></li><li><a class="syn-name" href="#v-invalid-params">invalid-params</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">invalid-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code></li><li><a class="syn-name" href="#v-invalid-request">invalid-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">invalid-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code></li><li><a class="syn-name" href="#v-jsonrpc-decode-batch">jsonrpc-decode-batch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-batch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a>)</code></li><li><a class="syn-name" href="#v-jsonrpc-decode-batch-items">jsonrpc-decode-batch-items</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-batch-items</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a>))</code></li><li><a class="syn-name" href="#v-jsonrpc-decode-batch-responses">jsonrpc-decode-batch-responses</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-batch-responses</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a>)</code></li><li><a class="syn-name" href="#v-jsonrpc-decode-request">jsonrpc-decode-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code></li><li><a class="syn-name" href="#v-jsonrpc-decode-response">jsonrpc-decode-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a></code></li><li><a class="syn-name" href="#v-jsonrpc-encode-batch">jsonrpc-encode-batch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-batch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-jsonrpc-encode-batch-responses">jsonrpc-encode-batch-responses</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-batch-responses</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-jsonrpc-encode-request">jsonrpc-encode-request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-jsonrpc-encode-response">jsonrpc-encode-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-jsonrpc-encode-response-with">jsonrpc-encode-response-with</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-response-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-jsonrpc-is-batch">jsonrpc-is-batch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">jsonrpc-is-batch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-method-not-found">method-not-found</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code></li><li><a class="syn-name" href="#v-notification">notification</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">notification</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code></li><li><a class="syn-name" href="#v-parse-error">parse-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code></li><li><a class="syn-name" href="#v-request">request</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code></li><li><a class="syn-name" href="#v-request-codec">request-codec</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-codec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a></code></li><li><a class="syn-name" href="#v-request-eq">request-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-request-id">request-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code></li><li><a class="syn-name" href="#v-request-is-notification">request-is-notification</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-is-notification</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-request-method">request-method</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-request-params">request-params</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li><li><a class="syn-name" href="#v-request-v1">request-v1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">request-v1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code></li><li><a class="syn-name" href="#v-response-eq">response-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-response-err">response-err</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a></code></li><li><a class="syn-name" href="#v-response-id">response-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code></li><li><a class="syn-name" href="#v-response-ok">response-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a></code></li><li><a class="syn-name" href="#v-response-result">response-result</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">response-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li><li><a class="syn-name" href="#v-rpc-error-data">rpc-error-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rpc-error-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CodecKind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CodecKind</strong></code><span class="doc-sig-links"><a href="#t-CodecKind" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

Wire protocol and serialization format for an RPC channel or message.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CodecJson1"><code><strong class="tok-constructor">CodecJson1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a></code><div class="doc-child-prose">Newline-delimited JSON-RPC 1.0 codec.</div></li><li id="k-CodecJson2"><code><strong class="tok-constructor">CodecJson2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a></code><div class="doc-child-prose">Newline-delimited JSON-RPC 2.0 codec.</div></li><li id="k-CodecGob"><code><strong class="tok-constructor">CodecGob</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a></code><div class="doc-child-prose">Length-prefixed binary gob-RPC codec.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

Structured RPC error carrying a numeric error code, message, and optional JSON detail payload.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Detail"><code><strong class="tok-constructor">Detail</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><div class="doc-child-prose">Construct an RPC error from its signed 64-bit code, message text, and optional detail payload.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FrameError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FrameError</strong></code><span class="doc-sig-links"><a href="#t-FrameError" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

Named errors produced by binary frame encoding, frame decoding, or gob-RPC serialization.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FrameIncomplete"><code><strong class="tok-constructor">FrameIncomplete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a></code><div class="doc-child-prose">The input buffer contains fewer bytes than required for the frame header or body.</div></li><li id="k-FrameTooLarge"><code><strong class="tok-constructor">FrameTooLarge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a></code><div class="doc-child-prose">The frame length exceeds the configured maximum byte limit or 32-bit wire bound.</div></li><li id="k-FrameMalformed"><code><strong class="tok-constructor">FrameMalformed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a></code><div class="doc-child-prose">The frame body violates gob-RPC envelope or payload structure.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-GobRpcRequest">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GobRpcRequest</strong></code><span class="doc-sig-links"><a href="#t-GobRpcRequest" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L674" title="View source at line 674">Source</a></span></div>
<div class="doc-body">

A binary gob-framed RPC request carrying method name, sequence number, and argument GobValue.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GobRpcRequest"><code><strong class="tok-constructor">GobRpcRequest</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a></code><div class="doc-child-prose">Construct a gob-RPC request from method name, sequence identifier, and argument value.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-GobRpcResponse">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GobRpcResponse</strong></code><span class="doc-sig-links"><a href="#t-GobRpcResponse" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L691" title="View source at line 691">Source</a></span></div>
<div class="doc-body">

A binary gob-framed RPC response carrying sequence number and either an RpcError or result GobValue.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GobRpcResponse"><code><strong class="tok-constructor">GobRpcResponse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a></code><div class="doc-child-prose">Construct a gob-RPC response from sequence identifier and result outcome.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Id">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Id</strong></code><span class="doc-sig-links"><a href="#t-Id" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Correlation identifier matching an RPC response back to its originating request.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RpcIdInt"><code><strong class="tok-constructor">RpcIdInt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code><div class="doc-child-prose">Signed 64-bit integer request identifier.</div></li><li id="k-RpcIdString"><code><strong class="tok-constructor">RpcIdString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code><div class="doc-child-prose">UTF-8 string request identifier.</div></li><li id="k-RpcIdNull"><code><strong class="tok-constructor">RpcIdNull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code><div class="doc-child-prose">Explicit null identifier used when no request identifier could be determined.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Request">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Request</strong></code><span class="doc-sig-links"><a href="#t-Request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L223" title="View source at line 223">Source</a></span></div>
<div class="doc-body">

A JSON-RPC request or notification carrying method name, parameters, optional id, and codec kind.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Request"><code><strong class="tok-constructor">Request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code><div class="doc-child-prose">Construct an RPC request with method name, JSON params, optional id (None for notification), and codec kind.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Response">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Response</strong></code><span class="doc-sig-links"><a href="#t-Response" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

A JSON-RPC response carrying a correlation identifier and either an error or JSON result.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Response"><code><strong class="tok-constructor">Response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a></code><div class="doc-child-prose">Construct an RPC response from its correlation identifier and result outcome.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-codec-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">codec-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-codec-eq" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Compare two RPC codec kinds for equality.

</div>
</article>

<article class="doc-entry" id="v-default-max-frame-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">default-max-frame-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-default-max-frame-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L215" title="View source at line 215">Source</a></span></div>
<div class="doc-body">

Default maximum binary frame size in bytes (16 MiB).

</div>
</article>

<article class="doc-entry" id="v-err-internal-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-err-internal-error" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

Standard JSON-RPC 2.0 internal error code (-32603).

</div>
</article>

<article class="doc-entry" id="v-err-invalid-params">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-invalid-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-err-invalid-params" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Standard JSON-RPC 2.0 invalid params error code (-32602).

</div>
</article>

<article class="doc-entry" id="v-err-invalid-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-invalid-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-err-invalid-request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

Standard JSON-RPC 2.0 invalid request error code (-32600).

</div>
</article>

<article class="doc-entry" id="v-err-method-not-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-method-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-err-method-not-found" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

Standard JSON-RPC 2.0 method not found error code (-32601).

</div>
</article>

<article class="doc-entry" id="v-err-parse-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">err-parse-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-err-parse-error" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

Standard JSON-RPC 2.0 parse error code (-32700).

</div>
</article>

<article class="doc-entry" id="v-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><span class="doc-sig-links"><a href="#v-error" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L147" title="View source at line 147">Source</a></span></div>
<div class="doc-body">

Construct an RpcError with no attached detail payload.

</div>
</article>

<article class="doc-entry" id="v-error-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-error-code" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L175" title="View source at line 175">Source</a></span></div>
<div class="doc-body">

Return the signed 64-bit error code of an RpcError.

</div>
</article>

<article class="doc-entry" id="v-error-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-error-eq" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L193" title="View source at line 193">Source</a></span></div>
<div class="doc-body">

Compare two RpcError values for structural equality.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L179" title="View source at line 179">Source</a></span></div>
<div class="doc-body">

Return the human-readable error message of an RpcError.

</div>
</article>

<article class="doc-entry" id="v-error-with-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-with-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><span class="doc-sig-links"><a href="#v-error-with-data" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L151" title="View source at line 151">Source</a></span></div>
<div class="doc-body">

Construct an RpcError with an attached JSON detail payload.

</div>
</article>

<article class="doc-entry" id="v-frame-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-frame-decode" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L652" title="View source at line 652">Source</a></span></div>
<div class="doc-body">

Decode one 4-byte big-endian length-prefixed frame from a streaming byte buffer, enforcing max-size.
Returns the extracted payload paired with any trailing unread bytes.

</div>
</article>

<article class="doc-entry" id="v-frame-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-frame-encode" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L636" title="View source at line 636">Source</a></span></div>
<div class="doc-body">

Wrap a payload in a 4-byte big-endian length-prefixed frame, enforcing max-size (0 disables custom cap).

</div>
</article>

<article class="doc-entry" id="v-frame-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">frame-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-frame-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

Render a readable diagnostic message for an RpcFrameError.

</div>
</article>

<article class="doc-entry" id="v-gob-infer-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gob-infer-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-GobType" title="text/gob.GobType">GobType</a></code><span class="doc-sig-links"><a href="#v-gob-infer-type" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L717" title="View source at line 717">Source</a></span></div>
<div class="doc-body">

Infer a compatible GobType descriptor directly from a runtime GobValue.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-decode-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-gobrpc-decode-request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L796" title="View source at line 796">Source</a></span></div>
<div class="doc-body">

Decode one 4-byte length-prefixed GobRpcRequest frame from a buffer, enforcing max-size.
Returns the decoded request paired with any remaining unread bytes.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-decode-request-payload">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-request-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a></code><span class="doc-sig-links"><a href="#v-gobrpc-decode-request-payload" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L781" title="View source at line 781">Source</a></span></div>
<div class="doc-body">

Decode a single already-deframed GobRpcRequest gob payload.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-decode-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-gobrpc-decode-response" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L876" title="View source at line 876">Source</a></span></div>
<div class="doc-body">

Decode one 4-byte length-prefixed GobRpcResponse frame from a buffer, enforcing max-size.
Returns the decoded response paired with any remaining unread bytes.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-decode-response-payload">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-decode-response-payload</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a></code><span class="doc-sig-links"><a href="#v-gobrpc-decode-response-payload" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L844" title="View source at line 844">Source</a></span></div>
<div class="doc-body">

Decode a single already-deframed GobRpcResponse gob payload.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-encode-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-gobrpc-encode-request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L762" title="View source at line 762">Source</a></span></div>
<div class="doc-body">

Encode a GobRpcRequest into a 4-byte length-prefixed gob frame with the default maximum frame size.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-encode-request-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-request-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-gobrpc-encode-request-limit" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L766" title="View source at line 766">Source</a></span></div>
<div class="doc-body">

Encode a GobRpcRequest into a 4-byte length-prefixed gob frame enforcing max-size.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-encode-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-gobrpc-encode-response" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L804" title="View source at line 804">Source</a></span></div>
<div class="doc-body">

Encode a GobRpcResponse into a 4-byte length-prefixed gob frame with the default maximum frame size.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-encode-response-limit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-encode-response-limit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-FrameError" title="text/rpc.FrameError">FrameError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-gobrpc-encode-response-limit" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L808" title="View source at line 808">Source</a></span></div>
<div class="doc-body">

Encode a GobRpcResponse into a 4-byte length-prefixed gob frame enforcing max-size.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-request-body">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-request-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-gobrpc-request-body" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L687" title="View source at line 687">Source</a></span></div>
<div class="doc-body">

Return the argument GobValue of a GobRpcRequest.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-request-method">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-request-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-gobrpc-request-method" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L679" title="View source at line 679">Source</a></span></div>
<div class="doc-body">

Return the method name of a GobRpcRequest.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-request-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-request-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcRequest" title="text/rpc.GobRpcRequest">GobRpcRequest</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-gobrpc-request-seq" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L683" title="View source at line 683">Source</a></span></div>
<div class="doc-body">

Return the sequence identifier of a GobRpcRequest.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-response-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-response-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/gob/#t-Value" title="text/gob.Value">Value</a></code><span class="doc-sig-links"><a href="#v-gobrpc-response-result" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L700" title="View source at line 700">Source</a></span></div>
<div class="doc-body">

Return the result outcome of a GobRpcResponse.

</div>
</article>

<article class="doc-entry" id="v-gobrpc-response-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gobrpc-response-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-GobRpcResponse" title="text/rpc.GobRpcResponse">GobRpcResponse</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-gobrpc-response-seq" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L696" title="View source at line 696">Source</a></span></div>
<div class="doc-body">

Return the sequence identifier of a GobRpcResponse.

</div>
</article>

<article class="doc-entry" id="v-id-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">id-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-id-eq" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L82" title="View source at line 82">Source</a></span></div>
<div class="doc-body">

Compare two RPC correlation identifiers for exact equality.

</div>
</article>

<article class="doc-entry" id="v-id-from-json">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">id-from-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code><span class="doc-sig-links"><a href="#v-id-from-json" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L96" title="View source at line 96">Source</a></span></div>
<div class="doc-body">

Parse a Json scalar into an RpcId, rejecting floats, booleans, arrays, and objects.

</div>
</article>

<article class="doc-entry" id="v-id-to-json">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">id-to-json</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-id-to-json" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Convert an RpcId into its wire Json representation.

</div>
</article>

<article class="doc-entry" id="v-internal-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">internal-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><span class="doc-sig-links"><a href="#v-internal-error" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L171" title="View source at line 171">Source</a></span></div>
<div class="doc-body">

Construct a standard JSON-RPC 2.0 internal error (-32603).

</div>
</article>

<article class="doc-entry" id="v-invalid-params">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">invalid-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><span class="doc-sig-links"><a href="#v-invalid-params" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Construct a standard JSON-RPC 2.0 invalid params error (-32602).

</div>
</article>

<article class="doc-entry" id="v-invalid-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">invalid-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><span class="doc-sig-links"><a href="#v-invalid-request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Construct a standard JSON-RPC 2.0 invalid request error (-32600).

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-decode-batch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-batch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a>)</code><span class="doc-sig-links"><a href="#v-jsonrpc-decode-batch" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L598" title="View source at line 598">Source</a></span></div>
<div class="doc-body">

Decode a non-empty JSON-RPC 2.0 batch array where every element must be a valid request.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-decode-batch-items">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-batch-items</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a>))</code><span class="doc-sig-links"><a href="#v-jsonrpc-decode-batch-items" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L579" title="View source at line 579">Source</a></span></div>
<div class="doc-body">

Decode a JSON-RPC 2.0 batch array preserving per-item validation errors for server dispatch.
Returns Parse error on invalid JSON and Invalid Request on empty arrays or non-array inputs.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-decode-batch-responses">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-batch-responses</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a>)</code><span class="doc-sig-links"><a href="#v-jsonrpc-decode-batch-responses" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L617" title="View source at line 617">Source</a></span></div>
<div class="doc-body">

Decode a JSON-RPC 2.0 batch response array from UTF-8 JSON bytes.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-decode-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-decode-request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L494" title="View source at line 494">Source</a></span></div>
<div class="doc-body">

Decode a single JSON-RPC 1.0 or 2.0 request from UTF-8 JSON bytes.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-decode-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-decode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-decode-response" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L562" title="View source at line 562">Source</a></span></div>
<div class="doc-body">

Decode a single JSON-RPC 1.0 or 2.0 response from UTF-8 JSON bytes.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-encode-batch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-batch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-encode-batch" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L568" title="View source at line 568">Source</a></span></div>
<div class="doc-body">

Encode a list of JSON-RPC requests into a newline-terminated JSON-RPC 2.0 batch array.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-encode-batch-responses">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-batch-responses</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-encode-batch-responses" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L604" title="View source at line 604">Source</a></span></div>
<div class="doc-body">

Encode a list of JSON-RPC 2.0 responses into a newline-terminated JSON batch array.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-encode-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-encode-request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L440" title="View source at line 440">Source</a></span></div>
<div class="doc-body">

Encode an RpcRequest as newline-delimited JSON-RPC 1.0 or 2.0 bytes.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-encode-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-encode-response" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L511" title="View source at line 511">Source</a></span></div>
<div class="doc-body">

Encode an RpcResponse as newline-delimited JSON-RPC 2.0 bytes.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-encode-response-with">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-encode-response-with</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-encode-response-with" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L515" title="View source at line 515">Source</a></span></div>
<div class="doc-body">

Encode an RpcResponse using either JSON-RPC 1.0 or JSON-RPC 2.0 wire format.

</div>
</article>

<article class="doc-entry" id="v-jsonrpc-is-batch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">jsonrpc-is-batch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-jsonrpc-is-batch" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

Return True when the first non-whitespace byte of the payload is '[' (indicating a JSON-RPC batch).

</div>
</article>

<article class="doc-entry" id="v-method-not-found">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-not-found</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><span class="doc-sig-links"><a href="#v-method-not-found" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L163" title="View source at line 163">Source</a></span></div>
<div class="doc-body">

Construct a standard JSON-RPC 2.0 method not found error (-32601).

</div>
</article>

<article class="doc-entry" id="v-notification">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">notification</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code><span class="doc-sig-links"><a href="#v-notification" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L236" title="View source at line 236">Source</a></span></div>
<div class="doc-body">

Construct a JSON-RPC 2.0 notification (carrying no correlation identifier).

</div>
</article>

<article class="doc-entry" id="v-parse-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a></code><span class="doc-sig-links"><a href="#v-parse-error" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L155" title="View source at line 155">Source</a></span></div>
<div class="doc-body">

Construct a standard JSON-RPC 2.0 parse error (-32700).

</div>
</article>

<article class="doc-entry" id="v-request">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code><span class="doc-sig-links"><a href="#v-request" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L228" title="View source at line 228">Source</a></span></div>
<div class="doc-body">

Construct a JSON-RPC 2.0 request with an explicit correlation identifier.

</div>
</article>

<article class="doc-entry" id="v-request-codec">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-codec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-CodecKind" title="text/rpc.CodecKind">CodecKind</a></code><span class="doc-sig-links"><a href="#v-request-codec" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Return the wire codec kind associated with an RpcRequest.

</div>
</article>

<article class="doc-entry" id="v-request-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-request-eq" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Compare two RpcRequest values for structural equality.

</div>
</article>

<article class="doc-entry" id="v-request-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code><span class="doc-sig-links"><a href="#v-request-id" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Return the optional correlation identifier of an RpcRequest (None indicates a notification).

</div>
</article>

<article class="doc-entry" id="v-request-is-notification">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-is-notification</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-request-is-notification" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Return True when the request is a notification expecting no response.

</div>
</article>

<article class="doc-entry" id="v-request-method">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-request-method" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L240" title="View source at line 240">Source</a></span></div>
<div class="doc-body">

Return the method name of an RpcRequest.

</div>
</article>

<article class="doc-entry" id="v-request-params">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-request-params" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

Return the JSON parameters payload of an RpcRequest.

</div>
</article>

<article class="doc-entry" id="v-request-v1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">request-v1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Request" title="text/rpc.Request">Request</a></code><span class="doc-sig-links"><a href="#v-request-v1" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Construct a JSON-RPC 1.0 request with an explicit correlation identifier.

</div>
</article>

<article class="doc-entry" id="v-response-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-response-eq" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L296" title="View source at line 296">Source</a></span></div>
<div class="doc-body">

Compare two RpcResponse values for structural equality.

</div>
</article>

<article class="doc-entry" id="v-response-err">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-err</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a></code><span class="doc-sig-links"><a href="#v-response-err" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L284" title="View source at line 284">Source</a></span></div>
<div class="doc-body">

Construct an error RpcResponse carrying a structured RpcError.

</div>
</article>

<article class="doc-entry" id="v-response-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a></code><span class="doc-sig-links"><a href="#v-response-id" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

Return the correlation identifier of an RpcResponse.

</div>
</article>

<article class="doc-entry" id="v-response-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Id" title="text/rpc.Id">Id</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a></code><span class="doc-sig-links"><a href="#v-response-ok" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L280" title="View source at line 280">Source</a></span></div>
<div class="doc-body">

Construct a successful RpcResponse carrying a JSON result value.

</div>
</article>

<article class="doc-entry" id="v-response-result">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">response-result</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Response" title="text/rpc.Response">Response</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-response-result" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Return the Result outcome of an RpcResponse.

</div>
</article>

<article class="doc-entry" id="v-rpc-error-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rpc-error-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/rpc/#t-Error" title="text/rpc.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-rpc-error-data" title="Permalink">#</a><a href="/packages/stdlib/text/rpc/source/#L183" title="View source at line 183">Source</a></span></div>
<div class="doc-body">

Return the optional JSON detail payload of an RpcError.

</div>
</article>
