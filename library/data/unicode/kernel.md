# data/unicode/kernel

Unicode scalar and numeric classification, simple case mappings, fold cycles and checked locale overrides.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/unicode/kernel</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/unicode/kernel/source/">View source</a><a href="/packages/search/?q=%2Bdata/unicode/kernel">Search module</a><a href="/reference-sources/data/unicode/kernel.cinch" download="kernel.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../bool.md), [data/bytes](../bytes.md), [data/bytes/word](../bytes/word.md), [data/char](../char.md), [data/list](../list.md), [data/machine](../machine.md), [data/nat](../nat.md), [data/option](../option.md), [data/result](../result.md), [data/unicode/tables](tables.md).

<details class="doc-notes"><summary>Module notes</summary>

Unicode 17.0.0 scalar classification, simple casing and simple-fold cycles.
This numeric core has no direct String dependency. Character APIs operate on
scalars; signed code-point APIs retain invalid numeric casing/folding inputs.
Classification rejects out-of-domain numbers while permitting surrogate
code points in numeric table observations. Case conversion returns one scalar;
simple folding walks canonical numeric-order equivalence cycles.

</details>

<details class="doc-synopsis"><summary>Synopsis (74 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CaseError">CaseError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CaseError</strong></code></li><li><a class="syn-name" href="#t-CaseRange">CaseRange</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CaseRange</strong></code></li><li><a class="syn-name" href="#t-SpecialCase">SpecialCase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SpecialCase</strong></code></li><li><a class="syn-name" href="#t-UnicodeCase">UnicodeCase</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">UnicodeCase</strong></code></li><li><a class="syn-name" href="#v-azeri-case">azeri-case</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">azeri-case</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a></code></li><li><a class="syn-name" href="#v-case-count">case-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-case-error-index">case-error-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-error-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-case-index">case-index</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-case-range-at">case-range-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-range-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a></code></li><li><a class="syn-name" href="#v-case-range-count">case-range-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-range-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-case-range-high">case-range-high</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-range-high</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-case-range-low">case-range-low</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-range-low</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-case-range-lower">case-range-lower</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-range-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-case-range-title">case-range-title</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-range-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-case-range-upper">case-range-upper</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">case-range-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-equal-fold">equal-fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equal-fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-equal-fold-code">equal-fold-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equal-fold-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-control">is-control</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-control-code">is-control-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-control-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-digit">is-digit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-digit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-digit-code">is-digit-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-digit-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-graphic">is-graphic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-graphic-code">is-graphic-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-graphic-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-letter">is-letter</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-letter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-letter-code">is-letter-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-letter-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-lower">is-lower</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-lower-code">is-lower-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-lower-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-mark">is-mark</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-mark</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-mark-code">is-mark-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-mark-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-number">is-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-number-code">is-number-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-number-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-print">is-print</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-print-code">is-print-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-print-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-punct">is-punct</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-punct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-punct-code">is-punct-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-punct-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-scalar-code">is-scalar-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-scalar-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-space">is-space</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-space-code">is-space-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-space-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-symbol">is-symbol</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-symbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-symbol-code">is-symbol-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-symbol-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-title">is-title</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-title-code">is-title-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-title-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-upper">is-upper</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-upper-code">is-upper-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-upper-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-max-ascii">max-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-max-codepoint">max-codepoint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-codepoint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-max-latin1">max-latin1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-latin1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-replacement">replacement</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">replacement</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-simple-fold">simple-fold</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simple-fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-simple-fold-code">simple-fold-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simple-fold-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-special-affects-ascii">special-affects-ascii</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-affects-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-special-case">special-case</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-case</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a></code></li><li><a class="syn-name" href="#v-special-case-count">special-case-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-case-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-special-case-range-at">special-case-range-at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-case-range-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a></code></li><li><a class="syn-name" href="#v-special-to">special-to</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-special-to-lower">special-to-lower</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-to-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-special-to-lower-code">special-to-lower-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-to-lower-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-special-to-title">special-to-title</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-to-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-special-to-title-code">special-to-title-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-to-title-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-special-to-upper">special-to-upper</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-to-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-special-to-upper-code">special-to-upper-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">special-to-upper-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-to">to</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-to-code">to-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-to-lower">to-lower</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-to-lower-code">to-lower-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-lower-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-to-title">to-title</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-to-title-code">to-title-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-title-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-to-upper">to-upper</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code></li><li><a class="syn-name" href="#v-to-upper-code">to-upper-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-upper-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-turkish-case">turkish-case</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">turkish-case</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a></code></li><li><a class="syn-name" href="#v-upper-lower">upper-lower</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">upper-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-version-major">version-major</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-major</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-version-minor">version-minor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-minor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-version-patch">version-patch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-patch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CaseError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CaseError</strong></code><span class="doc-sig-links"><a href="#t-CaseError" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L376" title="View source at line 376">Source</a></span></div>
<div class="doc-body">

A precise invalid custom-case rule, carrying its zero-based rule index.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CaseInvalidBounds"><code><strong class="tok-constructor">CaseInvalidBounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a></code><div class="doc-child-prose">Source bounds are reversed, beyond Unicode or intersect the surrogate interval.</div></li><li id="k-CaseInvalidOrder"><code><strong class="tok-constructor">CaseInvalidOrder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a></code><div class="doc-child-prose">A rule overlaps or precedes its previous rule.</div></li><li id="k-CaseInvalidMapping"><code><strong class="tok-constructor">CaseInvalidMapping</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a></code><div class="doc-child-prose">A fixed delta maps at least one admitted scalar outside the scalar domain.</div></li><li id="k-CaseInvalidAlternating"><code><strong class="tok-constructor">CaseInvalidAlternating</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a></code><div class="doc-child-prose">Alternating sentinels are inconsistent or produce an invalid scalar.</div></li><li id="k-CaseTooManyRules"><code><strong class="tok-constructor">CaseTooManyRules</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a></code><div class="doc-child-prose">The rule count exceeds the complete Unicode code-point domain.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-CaseRange">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CaseRange</strong></code><span class="doc-sig-links"><a href="#t-CaseRange" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L351" title="View source at line 351">Source</a></span></div>
<div class="doc-body">

A complete inclusive simple-case rule with signed upper, lower and title deltas.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkUnicodeCaseRange"><code><strong class="tok-constructor">MkUnicodeCaseRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a></code><div class="doc-child-prose">Raw observable rule fields; special-case construction validates scalar preservation and ordering.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SpecialCase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SpecialCase</strong></code><span class="doc-sig-links"><a href="#t-SpecialCase" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L398" title="View source at line 398">Source</a></span></div>
<div class="doc-body">

An immutable locale override set; explicit identity deltas suppress default mappings.

</div>
</article>

<article class="doc-entry" id="t-UnicodeCase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">UnicodeCase</strong></code><span class="doc-sig-links"><a href="#t-UnicodeCase" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L72" title="View source at line 72">Source</a></span></div>
<div class="doc-body">

One of the three simple, single-scalar case mappings.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Upper"><code><strong class="tok-constructor">Upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a></code><div class="doc-child-prose">Uppercase mapping, with canonical numeric selector zero.</div></li><li id="k-Lower"><code><strong class="tok-constructor">Lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a></code><div class="doc-child-prose">Lowercase mapping, with canonical numeric selector one.</div></li><li id="k-Title"><code><strong class="tok-constructor">Title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a></code><div class="doc-child-prose">Titlecase mapping, with canonical numeric selector two.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-azeri-case">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">azeri-case</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a></code><span class="doc-sig-links"><a href="#v-azeri-case" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

Azerbaijani simple-case overrides, sharing the immutable Turkic rules.

</div>
</article>

<article class="doc-entry" id="v-case-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-case-count" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Number of independent simple-case mapping selectors.

</div>
</article>

<article class="doc-entry" id="v-case-error-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-error-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-case-error-index" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L389" title="View source at line 389">Source</a></span></div>
<div class="doc-body">

Observe the zero-based index of an invalid custom-case rule.

</div>
</article>

<article class="doc-entry" id="v-case-index">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-index</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-case-index" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Observe the stable numeric selector associated with one case.

</div>
</article>

<article class="doc-entry" id="v-case-range-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-range-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a></code><span class="doc-sig-links"><a href="#v-case-range-at" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L603" title="View source at line 603">Source</a></span></div>
<div class="doc-body">

Observe one standard case rule; out-of-range indices return None.

</div>
</article>

<article class="doc-entry" id="v-case-range-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-range-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-case-range-count" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L612" title="View source at line 612">Source</a></span></div>
<div class="doc-body">

Count complete standard case range records without allocating their observations.

</div>
</article>

<article class="doc-entry" id="v-case-range-high">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-range-high</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-case-range-high" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L360" title="View source at line 360">Source</a></span></div>
<div class="doc-body">

The upper inclusive source code point of a case rule.

</div>
</article>

<article class="doc-entry" id="v-case-range-low">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-range-low</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-case-range-low" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L356" title="View source at line 356">Source</a></span></div>
<div class="doc-body">

The lower inclusive source code point of a case rule.

</div>
</article>

<article class="doc-entry" id="v-case-range-lower">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-range-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-case-range-lower" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L368" title="View source at line 368">Source</a></span></div>
<div class="doc-body">

The signed lowercase delta, or the alternating-case sentinel.

</div>
</article>

<article class="doc-entry" id="v-case-range-title">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-range-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-case-range-title" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

The signed titlecase delta, or the alternating-case sentinel.

</div>
</article>

<article class="doc-entry" id="v-case-range-upper">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">case-range-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-case-range-upper" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L364" title="View source at line 364">Source</a></span></div>
<div class="doc-body">

The signed uppercase delta, or the alternating-case sentinel.

</div>
</article>

<article class="doc-entry" id="v-equal-fold">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equal-fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-equal-fold" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L216" title="View source at line 216">Source</a></span></div>
<div class="doc-body">

Test whether two scalars belong to the same simple-fold cycle.

</div>
</article>

<article class="doc-entry" id="v-equal-fold-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equal-fold-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-equal-fold-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Test numeric simple-fold equivalence; identical invalid inputs compare equal.

</div>
</article>

<article class="doc-entry" id="v-is-control">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-control</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-control" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L224" title="View source at line 224">Source</a></span></div>
<div class="doc-body">

Test the Unicode control class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-control-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-control-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-control-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L220" title="View source at line 220">Source</a></span></div>
<div class="doc-body">

Test the Unicode control class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-digit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-digit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-digit" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Test the Unicode digit class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-digit-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-digit-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-digit-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L228" title="View source at line 228">Source</a></span></div>
<div class="doc-body">

Test the Unicode digit class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-graphic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-graphic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-graphic" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Test the Unicode graphic class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-graphic-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-graphic-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-graphic-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L300" title="View source at line 300">Source</a></span></div>
<div class="doc-body">

Test the Unicode graphic class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-letter">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-letter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-letter" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L240" title="View source at line 240">Source</a></span></div>
<div class="doc-body">

Test the Unicode letter class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-letter-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-letter-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-letter-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L236" title="View source at line 236">Source</a></span></div>
<div class="doc-body">

Test the Unicode letter class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-lower">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-lower" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L248" title="View source at line 248">Source</a></span></div>
<div class="doc-body">

Test the Unicode lower class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-lower-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-lower-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-lower-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L244" title="View source at line 244">Source</a></span></div>
<div class="doc-body">

Test the Unicode lower class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-mark">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-mark</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-mark" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L272" title="View source at line 272">Source</a></span></div>
<div class="doc-body">

Test the Unicode mark class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-mark-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-mark-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-mark-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Test the Unicode mark class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-number" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L280" title="View source at line 280">Source</a></span></div>
<div class="doc-body">

Test the Unicode number class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-number-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-number-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-number-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L276" title="View source at line 276">Source</a></span></div>
<div class="doc-body">

Test the Unicode number class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-print">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-print</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-print" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L312" title="View source at line 312">Source</a></span></div>
<div class="doc-body">

Test the Unicode print class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-print-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-print-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-print-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L308" title="View source at line 308">Source</a></span></div>
<div class="doc-body">

Test the Unicode print class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-punct">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-punct</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-punct" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

Test the Unicode punct class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-punct-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-punct-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-punct-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L284" title="View source at line 284">Source</a></span></div>
<div class="doc-body">

Test the Unicode punct class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-scalar-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-scalar-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-scalar-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Test a signed numeric value for Unicode scalar validity, excluding surrogates.

</div>
</article>

<article class="doc-entry" id="v-is-space">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-space</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-space" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L323" title="View source at line 323">Source</a></span></div>
<div class="doc-body">

Test whether one scalar is Unicode whitespace.

</div>
</article>

<article class="doc-entry" id="v-is-space-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-space-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-space-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L316" title="View source at line 316">Source</a></span></div>
<div class="doc-body">

Test Unicode whitespace, including Latin-1 separators and the full White_Space property.

</div>
</article>

<article class="doc-entry" id="v-is-symbol">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-symbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-symbol" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L296" title="View source at line 296">Source</a></span></div>
<div class="doc-body">

Test the Unicode symbol class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-symbol-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-symbol-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-symbol-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Test the Unicode symbol class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-title">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-title" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L264" title="View source at line 264">Source</a></span></div>
<div class="doc-body">

Test the Unicode title class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-title-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-title-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-title-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Test the Unicode title class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-is-upper">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-upper" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L256" title="View source at line 256">Source</a></span></div>
<div class="doc-body">

Test the Unicode upper class of one valid scalar.

</div>
</article>

<article class="doc-entry" id="v-is-upper-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-upper-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-upper-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Test the Unicode upper class for a signed code point, rejecting numbers outside the Unicode domain.

</div>
</article>

<article class="doc-entry" id="v-max-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-ascii" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Highest ASCII code point.

</div>
</article>

<article class="doc-entry" id="v-max-codepoint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-codepoint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-codepoint" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L52" title="View source at line 52">Source</a></span></div>
<div class="doc-body">

Highest Unicode code point; this bound alone does not exclude surrogates.

</div>
</article>

<article class="doc-entry" id="v-max-latin1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-latin1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-latin1" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Highest Latin-1 code point.

</div>
</article>

<article class="doc-entry" id="v-replacement">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">replacement</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-replacement" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

The Unicode replacement scalar U+FFFD.

</div>
</article>

<article class="doc-entry" id="v-simple-fold">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simple-fold</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-simple-fold" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L199" title="View source at line 199">Source</a></span></div>
<div class="doc-body">

Return the next scalar in its simple-fold cycle without normalization or expansion.

</div>
</article>

<article class="doc-entry" id="v-simple-fold-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simple-fold-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-simple-fold-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Return the numeric-order successor in a simple-fold cycle; invalid numbers remain unchanged.

</div>
</article>

<article class="doc-entry" id="v-special-affects-ascii">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-affects-ascii</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-special-affects-ascii" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L640" title="View source at line 640">Source</a></span></div>
<div class="doc-body">

Whether any override can affect ASCII, allowing bulk default ASCII mapping when false.

</div>
</article>

<article class="doc-entry" id="v-special-case">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-case</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseError" title="data/unicode/kernel.CaseError">CaseError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a></code><span class="doc-sig-links"><a href="#v-special-case" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L468" title="View source at line 468">Source</a></span></div>
<div class="doc-body">

Construct scalar-preserving ordered custom rules, with identity rules overriding default casing.

</div>
</article>

<article class="doc-entry" id="v-special-case-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-case-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-special-case-count" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L564" title="View source at line 564">Source</a></span></div>
<div class="doc-body">

Count immutable override records without materializing their observations.

</div>
</article>

<article class="doc-entry" id="v-special-case-range-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-case-range-at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-CaseRange" title="data/unicode/kernel.CaseRange">CaseRange</a></code><span class="doc-sig-links"><a href="#v-special-case-range-at" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L597" title="View source at line 597">Source</a></span></div>
<div class="doc-body">

Observe one override record; out-of-range indices return None.

</div>
</article>

<article class="doc-entry" id="v-special-to">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-special-to" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L560" title="View source at line 560">Source</a></span></div>
<div class="doc-body">

Apply one scalar-preserving locale override mapping to a valid character.

</div>
</article>

<article class="doc-entry" id="v-special-to-lower">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-to-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-special-to-lower" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L628" title="View source at line 628">Source</a></span></div>
<div class="doc-body">

Apply scalar-preserving locale lowercase overrides before default casing.

</div>
</article>

<article class="doc-entry" id="v-special-to-lower-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-to-lower-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-special-to-lower-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L624" title="View source at line 624">Source</a></span></div>
<div class="doc-body">

Apply locale lowercase overrides to a numeric code point, preserving invalid inputs.

</div>
</article>

<article class="doc-entry" id="v-special-to-title">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-to-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-special-to-title" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L636" title="View source at line 636">Source</a></span></div>
<div class="doc-body">

Apply scalar-preserving locale titlecase overrides before default casing.

</div>
</article>

<article class="doc-entry" id="v-special-to-title-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-to-title-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-special-to-title-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L632" title="View source at line 632">Source</a></span></div>
<div class="doc-body">

Apply locale titlecase overrides to a numeric code point, preserving invalid inputs.

</div>
</article>

<article class="doc-entry" id="v-special-to-upper">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-to-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-special-to-upper" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L620" title="View source at line 620">Source</a></span></div>
<div class="doc-body">

Apply scalar-preserving locale uppercase overrides before default casing.

</div>
</article>

<article class="doc-entry" id="v-special-to-upper-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">special-to-upper-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-special-to-upper-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L616" title="View source at line 616">Source</a></span></div>
<div class="doc-body">

Apply locale uppercase overrides to a numeric code point, preserving invalid inputs.

</div>
</article>

<article class="doc-entry" id="v-to">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-UnicodeCase" title="data/unicode/kernel.UnicodeCase">UnicodeCase</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-to" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Apply one simple case mapping to a valid scalar.

</div>
</article>

<article class="doc-entry" id="v-to-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-to-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Map a signed selector and numeric code point; an invalid selector returns U+FFFD.

</div>
</article>

<article class="doc-entry" id="v-to-lower">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-to-lower" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L339" title="View source at line 339">Source</a></span></div>
<div class="doc-body">

Return the simple single-scalar lowercase mapping.

</div>
</article>

<article class="doc-entry" id="v-to-lower-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-lower-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-to-lower-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L335" title="View source at line 335">Source</a></span></div>
<div class="doc-body">

Return the simple lowercase mapping of a numeric code point; invalid inputs remain unchanged.

</div>
</article>

<article class="doc-entry" id="v-to-title">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-title</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-to-title" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L347" title="View source at line 347">Source</a></span></div>
<div class="doc-body">

Return the simple single-scalar titlecase mapping.

</div>
</article>

<article class="doc-entry" id="v-to-title-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-title-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-to-title-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

Return the simple titlecase mapping of a numeric code point; invalid inputs remain unchanged.

</div>
</article>

<article class="doc-entry" id="v-to-upper">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-upper</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/char/" title="Char">Char</a></code><span class="doc-sig-links"><a href="#v-to-upper" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L331" title="View source at line 331">Source</a></span></div>
<div class="doc-body">

Return the simple single-scalar uppercase mapping.

</div>
</article>

<article class="doc-entry" id="v-to-upper-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-upper-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-to-upper-code" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L327" title="View source at line 327">Source</a></span></div>
<div class="doc-body">

Return the simple uppercase mapping of a numeric code point; invalid inputs remain unchanged.

</div>
</article>

<article class="doc-entry" id="v-turkish-case">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">turkish-case</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/unicode/kernel/#t-SpecialCase" title="data/unicode/kernel.SpecialCase">SpecialCase</a></code><span class="doc-sig-links"><a href="#v-turkish-case" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Turkish simple-case overrides, taking precedence over default mappings.

</div>
</article>

<article class="doc-entry" id="v-upper-lower">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">upper-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-upper-lower" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L68" title="View source at line 68">Source</a></span></div>
<div class="doc-body">

Sentinel delta used by alternating uppercase/lowercase range observations.

</div>
</article>

<article class="doc-entry" id="v-version-major">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-major</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-version-major" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L40" title="View source at line 40">Source</a></span></div>
<div class="doc-body">

Major edition of the immutable classification and mapping data.

</div>
</article>

<article class="doc-entry" id="v-version-minor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-minor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-version-minor" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

Minor edition of the immutable classification and mapping data.

</div>
</article>

<article class="doc-entry" id="v-version-patch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-patch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-version-patch" title="Permalink">#</a><a href="/packages/stdlib/data/unicode/kernel/source/#L48" title="View source at line 48">Source</a></span></div>
<div class="doc-body">

Patch edition of the immutable classification and mapping data.

</div>
</article>
