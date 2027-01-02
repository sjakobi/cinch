# text/json/legacy

Explicit legacy codec policy and descriptor bridges over owned dynamic values.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/json/legacy</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/json/legacy/source/">View source</a><a href="/packages/search/?q=%2Btext/json/legacy">Search module</a><a href="/reference-sources/text/json/legacy.cinch" download="legacy.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/int](../../data/int.md), [data/json](../../data/json.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [text/codec](../codec.md), [text/json/codec](codec.md), [text/json/dynamic](dynamic.md), [text/json/value](value.md), [text/show](../show.md).

<details class="doc-synopsis" open><summary>Synopsis (3 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-from-json-any">from-json-any</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-json-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code></li><li><a class="syn-name" href="#v-legacy-type">legacy-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">legacy-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">codec</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/codec/#c-JsonCodec" title="text/codec.JsonCodec">JsonCodec</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-to-json-any">to-json-any</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-json-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-from-json-any">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-json-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a></code><span class="doc-sig-links"><a href="#v-from-json-any" title="Permalink">#</a><a href="/packages/stdlib/text/json/legacy/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Explicitly project dynamic values into the established Json shape with named representability refusals.
Integer precision and floating payload bits are retained. Exact fractional
spelling becomes a finite binary64 value; typed null collections become JNull.

</div>
</article>

<article class="doc-entry" id="v-legacy-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">legacy-type</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. (<span class="tok-variable">codec</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/codec/#c-JsonCodec" title="text/codec.JsonCodec">JsonCodec</a> <span class="tok-variable">a</span>) <span class="tok-operator">=&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> (<span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/codec/#t-JsonType" title="text/json/codec.JsonType">JsonType</a> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-legacy-type" title="Permalink">#</a><a href="/packages/stdlib/text/json/legacy/source/#L211" title="View source at line 211">Source</a></span></div>
<div class="doc-body">

Adapt an existing Json-shaped codec using explicit labels, defaults and application omission classifiers.
This is an explicit capability adapter rather than a global change to either
codec family. Refused decoding retains the supplied prior application value.

</div>
</article>

<article class="doc-entry" id="v-to-json-any">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-json-any</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/json/#t-Json" title="data/json.Json">Json</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/value/#t-Error" title="text/json/value.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/json/dynamic/#t-Any" title="text/json/dynamic.Any">Any</a></code><span class="doc-sig-links"><a href="#v-to-json-any" title="Permalink">#</a><a href="/packages/stdlib/text/json/legacy/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

Convert established Json-shaped values to owned dynamic values; later duplicate object names replace earlier values.
Nonfinite floating payloads remain present and are refused only if subsequently
marshaled by the strict dynamic descriptor. Malformed container tails are errors.

</div>
</article>
