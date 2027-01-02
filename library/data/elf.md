# data/elf

Bounds-checked ELF32 and ELF64 (little/big-endian) parser for headers, segments, sections, symbols, relocations, dynamic tables and zlib-compressed sections.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/elf</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/elf/source/">View source</a><a href="/packages/search/?q=%2Bdata/elf">Search module</a><a href="/reference-sources/data/elf.cinch" download="elf.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/bytes](bytes.md), [data/list](list.md), [data/machine](machine.md), [data/nat](nat.md), [data/option](option.md), [data/result](result.md), [data/string](string.md), [text/binary](../text/binary.md), [text/zlib](../text/zlib.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure bounds-checked parser for ELF32 and ELF64 object and executable files.
Supports little-endian and big-endian byte orders, file headers, program headers,
section headers, string tables, static and dynamic symbol tables, REL and RELA
relocations, dynamic section tags and imported libraries/symbols, and zlib
decompression of SHF_COMPRESSED sections.

</details>

<details class="doc-synopsis"><summary>Synopsis (131 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Class">Class</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Class</strong></code></li><li><a class="syn-name" href="#t-Data">Data</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Data</strong></code></li><li><a class="syn-name" href="#t-DynEntry">DynEntry</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DynEntry</strong></code></li><li><a class="syn-name" href="#t-DynTag">DynTag</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DynTag</strong></code></li><li><a class="syn-name" href="#t-ElfProgType">ElfProgType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfProgType</strong></code></li><li><a class="syn-name" href="#t-ElfSectionType">ElfSectionType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfSectionType</strong></code></li><li><a class="syn-name" href="#t-ElfSymType">ElfSymType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfSymType</strong></code></li><li><a class="syn-name" href="#t-ElfSymbol">ElfSymbol</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfSymbol</strong></code></li><li><a class="syn-name" href="#t-ElfType">ElfType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfType</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-File">File</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code></li><li><a class="syn-name" href="#t-Header">Header</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code></li><li><a class="syn-name" href="#t-ImportedSymbol">ImportedSymbol</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ImportedSymbol</strong></code></li><li><a class="syn-name" href="#t-Machine">Machine</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Machine</strong></code></li><li><a class="syn-name" href="#t-OsAbi">OsAbi</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OsAbi</strong></code></li><li><a class="syn-name" href="#t-ProgHeader">ProgHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProgHeader</strong></code></li><li><a class="syn-name" href="#t-Rel">Rel</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rel</strong></code></li><li><a class="syn-name" href="#t-Rela">Rela</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rela</strong></code></li><li><a class="syn-name" href="#t-SectionHeader">SectionHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SectionHeader</strong></code></li><li><a class="syn-name" href="#t-SymBind">SymBind</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SymBind</strong></code></li><li><a class="syn-name" href="#t-SymVis">SymVis</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SymVis</strong></code></li><li><a class="syn-name" href="#v-abi-version">abi-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">abi-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-byte-order">byte-order</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">byte-order</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a></code></li><li><a class="syn-name" href="#v-class-code">class-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">class-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-compress-zlib">compress-zlib</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">compress-zlib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-data-code">data-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">data-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-dyn-raw-tag">dyn-raw-tag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dyn-raw-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dyn-string">dyn-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dyn-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-dyn-tag">dyn-tag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dyn-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code></li><li><a class="syn-name" href="#v-dyn-tag-code">dyn-tag-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dyn-tag-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dyn-val">dyn-val</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dyn-val</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dyn-value">dyn-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dyn-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code></li><li><a class="syn-name" href="#v-dynamic-entries">dynamic-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dynamic-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a>)</code></li><li><a class="syn-name" href="#v-dynamic-symbols">dynamic-symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dynamic-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a>)</code></li><li><a class="syn-name" href="#v-elf-class">elf-class</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elf-class</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a></code></li><li><a class="syn-name" href="#v-elf-data">elf-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elf-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a></code></li><li><a class="syn-name" href="#v-elf-rel-type">elf-rel-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elf-rel-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-elf-rela-addend">elf-rela-addend</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elf-rela-addend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-elf-rela-type">elf-rela-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elf-rela-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-elf-type">elf-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elf-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code></li><li><a class="syn-name" href="#v-entry">entry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-file-header">file-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a></code></li><li><a class="syn-name" href="#v-flags">flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-imported-libraries">imported-libraries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-libraries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-imported-library">imported-library</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-library</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-imported-name">imported-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-imported-symbols">imported-symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a>)</code></li><li><a class="syn-name" href="#v-imported-version">imported-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-machine">machine</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">machine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code></li><li><a class="syn-name" href="#v-machine-code">machine-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">machine-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-osabi">osabi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">osabi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code></li><li><a class="syn-name" href="#v-osabi-code">osabi-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">osabi-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a></code></li><li><a class="syn-name" href="#v-pf-r">pf-r</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pf-r</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-pf-w">pf-w</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pf-w</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-pf-x">pf-x</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pf-x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-prog-align">prog-align</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-prog-data">prog-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-prog-filesz">prog-filesz</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-filesz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-prog-flags">prog-flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-prog-memsz">prog-memsz</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-memsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-prog-offset">prog-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-prog-paddr">prog-paddr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-paddr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-prog-type">prog-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code></li><li><a class="syn-name" href="#v-prog-type-code">prog-type-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-prog-vaddr">prog-vaddr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">prog-vaddr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-progs">progs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">progs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a></code></li><li><a class="syn-name" href="#v-r-sym32">r-sym32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">r-sym32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-r-sym64">r-sym64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">r-sym64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-r-type32">r-type32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">r-type32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-r-type64">r-type64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">r-type64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rel-info">rel-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rel-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-rel-offset">rel-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rel-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-rel-sym">rel-sym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rel-sym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rela-info">rela-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rela-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-rela-offset">rela-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rela-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-rela-sym">rela-sym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rela-sym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-relocations-rel">relocations-rel</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">relocations-rel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a>)</code></li><li><a class="syn-name" href="#v-relocations-rela">relocations-rela</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">relocations-rela</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a>)</code></li><li><a class="syn-name" href="#v-section">section</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a></code></li><li><a class="syn-name" href="#v-section-addr">section-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-section-addralign">section-addralign</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-addralign</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-section-by-type">section-by-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-by-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a></code></li><li><a class="syn-name" href="#v-section-compressed">section-compressed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-compressed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-section-compression-type">section-compression-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-compression-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-section-data">section-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-section-entsize">section-entsize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-entsize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-section-file-size">section-file-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-file-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-section-flags">section-flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-section-info">section-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-section-link">section-link</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-section-name">section-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-section-offset">section-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-section-size">section-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-section-type">section-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code></li><li><a class="syn-name" href="#v-section-type-code">section-type-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sections">sections</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a></code></li><li><a class="syn-name" href="#v-shf-alloc">shf-alloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-compressed">shf-compressed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-compressed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-execinstr">shf-execinstr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-execinstr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-group">shf-group</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-info-link">shf-info-link</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-info-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-link-order">shf-link-order</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-link-order</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-merge">shf-merge</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-merge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-strings">shf-strings</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-strings</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-tls">shf-tls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-tls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shf-write">shf-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shf-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-shn-abs">shn-abs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shn-abs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shn-common">shn-common</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shn-common</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shn-undef">shn-undef</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shn-undef</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-shn-xindex">shn-xindex</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shn-xindex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-st-bind">st-bind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">st-bind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code></li><li><a class="syn-name" href="#v-st-info">st-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">st-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-st-type">st-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">st-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code></li><li><a class="syn-name" href="#v-st-visibility">st-visibility</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">st-visibility</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code></li><li><a class="syn-name" href="#v-sym-bind">sym-bind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-bind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code></li><li><a class="syn-name" href="#v-sym-bind-code">sym-bind-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-bind-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sym-info">sym-info</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sym-name">sym-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-sym-other">sym-other</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-other</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sym-section">sym-section</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sym-size">sym-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sym-type">sym-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code></li><li><a class="syn-name" href="#v-sym-type-code">sym-type-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sym-value">sym-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sym-vis-code">sym-vis-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-vis-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sym-visibility">sym-visibility</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-visibility</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code></li><li><a class="syn-name" href="#v-symbols">symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a>)</code></li><li><a class="syn-name" href="#v-type-code">type-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-version">version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Class">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Class</strong></code><span class="doc-sig-links"><a href="#t-Class" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

ELF address-width class (EI_CLASS).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ElfClassNone"><code><strong class="tok-constructor">ElfClassNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a></code><div class="doc-child-prose">Invalid class (0).</div></li><li id="k-ElfClass32"><code><strong class="tok-constructor">ElfClass32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a></code><div class="doc-child-prose">32-bit ELF format (1).</div></li><li id="k-ElfClass64"><code><strong class="tok-constructor">ElfClass64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a></code><div class="doc-child-prose">64-bit ELF format (2).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Data">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Data</strong></code><span class="doc-sig-links"><a href="#t-Data" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

ELF data encoding (EI_DATA).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ElfDataNone"><code><strong class="tok-constructor">ElfDataNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a></code><div class="doc-child-prose">Invalid data encoding (0).</div></li><li id="k-ElfData2Lsb"><code><strong class="tok-constructor">ElfData2Lsb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a></code><div class="doc-child-prose">Two's complement little-endian encoding (1).</div></li><li id="k-ElfData2Msb"><code><strong class="tok-constructor">ElfData2Msb</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a></code><div class="doc-child-prose">Two's complement big-endian encoding (2).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-DynEntry">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DynEntry</strong></code><span class="doc-sig-links"><a href="#t-DynEntry" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1068" title="View source at line 1068">Source</a></span></div>
<div class="doc-body">

One entry from the SHT_DYNAMIC section.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DynEntry"><code><strong class="tok-constructor">DynEntry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a></code><div class="doc-child-prose">Construct an ElfDynEntry from decoded tag, raw tag value, and entry value/pointer.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-DynTag">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DynTag</strong></code><span class="doc-sig-links"><a href="#t-DynTag" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L645" title="View source at line 645">Source</a></span></div>
<div class="doc-body">

Dynamic section tag (d_tag).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DtNull"><code><strong class="tok-constructor">DtNull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Marks end of dynamic array (DTNULL = 0).</div></li><li id="k-DtNeeded"><code><strong class="tok-constructor">DtNeeded</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Name of a needed shared library (DTNEEDED = 1).</div></li><li id="k-DtPltrelsz"><code><strong class="tok-constructor">DtPltrelsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Size in bytes of PLT relocation entries (DTPLTRELSZ = 2).</div></li><li id="k-DtPltgot"><code><strong class="tok-constructor">DtPltgot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Processor-defined address associated with PLT/GOT (DTPLTGOT = 3).</div></li><li id="k-DtHash"><code><strong class="tok-constructor">DtHash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of symbol hash table (DTHASH = 4).</div></li><li id="k-DtStrtab"><code><strong class="tok-constructor">DtStrtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of dynamic string table (DTSTRTAB = 5).</div></li><li id="k-DtSymtab"><code><strong class="tok-constructor">DtSymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of dynamic symbol table (DTSYMTAB = 6).</div></li><li id="k-DtRela"><code><strong class="tok-constructor">DtRela</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of Rela relocation table (DTRELA = 7).</div></li><li id="k-DtRelasz"><code><strong class="tok-constructor">DtRelasz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Total size of Rela relocation table (DTRELASZ = 8).</div></li><li id="k-DtRelaent"><code><strong class="tok-constructor">DtRelaent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Size of one Rela relocation entry (DTRELAENT = 9).</div></li><li id="k-DtStrsz"><code><strong class="tok-constructor">DtStrsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Size of dynamic string table (DTSTRSZ = 10).</div></li><li id="k-DtSyment"><code><strong class="tok-constructor">DtSyment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Size of one dynamic symbol entry (DTSYMENT = 11).</div></li><li id="k-DtInit"><code><strong class="tok-constructor">DtInit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of initialization function (DTINIT = 12).</div></li><li id="k-DtFini"><code><strong class="tok-constructor">DtFini</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of termination function (DTFINI = 13).</div></li><li id="k-DtSoname"><code><strong class="tok-constructor">DtSoname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Shared object name (DTSONAME = 14).</div></li><li id="k-DtRpath"><code><strong class="tok-constructor">DtRpath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Library search path (DTRPATH = 15).</div></li><li id="k-DtSymbolic"><code><strong class="tok-constructor">DtSymbolic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Symbolic resolution flag (DTSYMBOLIC = 16).</div></li><li id="k-DtRel"><code><strong class="tok-constructor">DtRel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of Rel relocation table (DTREL = 17).</div></li><li id="k-DtRelsz"><code><strong class="tok-constructor">DtRelsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Total size of Rel relocation table (DTRELSZ = 18).</div></li><li id="k-DtRelent"><code><strong class="tok-constructor">DtRelent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Size of one Rel relocation entry (DTRELENT = 19).</div></li><li id="k-DtPltrel"><code><strong class="tok-constructor">DtPltrel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Type of relocation used by PLT (DTPLTREL = 20).</div></li><li id="k-DtDebug"><code><strong class="tok-constructor">DtDebug</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Debugging pointer (DTDEBUG = 21).</div></li><li id="k-DtTextrel"><code><strong class="tok-constructor">DtTextrel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Relocations may modify read-only segments (DTTEXTREL = 22).</div></li><li id="k-DtJmprel"><code><strong class="tok-constructor">DtJmprel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of PLT relocations (DTJMPREL = 23).</div></li><li id="k-DtBindNow"><code><strong class="tok-constructor">DtBindNow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Resolve all relocations before execution (DTBINDNOW = 24).</div></li><li id="k-DtInitArray"><code><strong class="tok-constructor">DtInitArray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of initialization function array (DTINITARRAY = 25).</div></li><li id="k-DtFiniArray"><code><strong class="tok-constructor">DtFiniArray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Address of termination function array (DTFINIARRAY = 26).</div></li><li id="k-DtInitArraysz"><code><strong class="tok-constructor">DtInitArraysz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Size of initialization function array (DTINITARRAYSZ = 27).</div></li><li id="k-DtFiniArraysz"><code><strong class="tok-constructor">DtFiniArraysz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Size of termination function array (DTFINIARRAYSZ = 28).</div></li><li id="k-DtRunpath"><code><strong class="tok-constructor">DtRunpath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Library run-time search path (DTRUNPATH = 29).</div></li><li id="k-DtFlags"><code><strong class="tok-constructor">DtFlags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Dynamic flags (DTFLAGS = 30).</div></li><li id="k-DtFlags1"><code><strong class="tok-constructor">DtFlags1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Extended dynamic flags (DTFLAGS1 = 0x6ffffffb).</div></li><li id="k-DtGnuHash"><code><strong class="tok-constructor">DtGnuHash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">GNU hash table address (DTGNUHASH = 0x6ffffef5).</div></li><li id="k-DtOther"><code><strong class="tok-constructor">DtOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><div class="doc-child-prose">Any other dynamic tag value.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ElfProgType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfProgType</strong></code><span class="doc-sig-links"><a href="#t-ElfProgType" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L378" title="View source at line 378">Source</a></span></div>
<div class="doc-body">

ELF program header segment type (p_type).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PtNull"><code><strong class="tok-constructor">PtNull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Unused entry (PTNULL = 0).</div></li><li id="k-PtLoad"><code><strong class="tok-constructor">PtLoad</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Loadable segment (PTLOAD = 1).</div></li><li id="k-PtDynamic"><code><strong class="tok-constructor">PtDynamic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Dynamic linking information (PTDYNAMIC = 2).</div></li><li id="k-PtInterp"><code><strong class="tok-constructor">PtInterp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Program interpreter path (PTINTERP = 3).</div></li><li id="k-PtNote"><code><strong class="tok-constructor">PtNote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Auxiliary note information (PTNOTE = 4).</div></li><li id="k-PtShlib"><code><strong class="tok-constructor">PtShlib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Reserved shared library entry (PTSHLIB = 5).</div></li><li id="k-PtPhdr"><code><strong class="tok-constructor">PtPhdr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Program header table itself (PTPHDR = 6).</div></li><li id="k-PtTls"><code><strong class="tok-constructor">PtTls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Thread-local storage template (PTTLS = 7).</div></li><li id="k-PtGnuEhFrame"><code><strong class="tok-constructor">PtGnuEhFrame</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Exception handling frame header (PTGNUEHFRAME = 0x6474e550).</div></li><li id="k-PtGnuStack"><code><strong class="tok-constructor">PtGnuStack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Stack permissions (PTGNUSTACK = 0x6474e551).</div></li><li id="k-PtGnuRelro"><code><strong class="tok-constructor">PtGnuRelro</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Read-only after relocation (PTGNURELRO = 0x6474e552).</div></li><li id="k-PtGnuProperty"><code><strong class="tok-constructor">PtGnuProperty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">GNU property notes (PTGNUPROPERTY = 0x6474e553).</div></li><li id="k-PtOther"><code><strong class="tok-constructor">PtOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><div class="doc-child-prose">Any other program segment type code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ElfSectionType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfSectionType</strong></code><span class="doc-sig-links"><a href="#t-ElfSectionType" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L441" title="View source at line 441">Source</a></span></div>
<div class="doc-body">

ELF section header type (sh_type).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ShtNull"><code><strong class="tok-constructor">ShtNull</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Inactive section header (SHTNULL = 0).</div></li><li id="k-ShtProgbits"><code><strong class="tok-constructor">ShtProgbits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Program-defined contents (SHTPROGBITS = 1).</div></li><li id="k-ShtSymtab"><code><strong class="tok-constructor">ShtSymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Symbol table (SHTSYMTAB = 2).</div></li><li id="k-ShtStrtab"><code><strong class="tok-constructor">ShtStrtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">String table (SHTSTRTAB = 3).</div></li><li id="k-ShtRela"><code><strong class="tok-constructor">ShtRela</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Relocation entries with explicit addends (SHTRELA = 4).</div></li><li id="k-ShtHash"><code><strong class="tok-constructor">ShtHash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Symbol hash table (SHTHASH = 5).</div></li><li id="k-ShtDynamic"><code><strong class="tok-constructor">ShtDynamic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Dynamic linking information (SHTDYNAMIC = 6).</div></li><li id="k-ShtNote"><code><strong class="tok-constructor">ShtNote</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Auxiliary note records (SHTNOTE = 7).</div></li><li id="k-ShtNobits"><code><strong class="tok-constructor">ShtNobits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Zero-initialized section occupying no file bytes (SHTNOBITS = 8).</div></li><li id="k-ShtRel"><code><strong class="tok-constructor">ShtRel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Relocation entries without explicit addends (SHTREL = 9).</div></li><li id="k-ShtShlib"><code><strong class="tok-constructor">ShtShlib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Reserved (SHTSHLIB = 10).</div></li><li id="k-ShtDynsym"><code><strong class="tok-constructor">ShtDynsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Dynamic linker symbol table (SHTDYNSYM = 11).</div></li><li id="k-ShtInitArray"><code><strong class="tok-constructor">ShtInitArray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Array of initialization function pointers (SHTINITARRAY = 14).</div></li><li id="k-ShtFiniArray"><code><strong class="tok-constructor">ShtFiniArray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Array of finalization function pointers (SHTFINIARRAY = 15).</div></li><li id="k-ShtPreinitArray"><code><strong class="tok-constructor">ShtPreinitArray</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Array of pre-initialization pointers (SHTPREINITARRAY = 16).</div></li><li id="k-ShtGroup"><code><strong class="tok-constructor">ShtGroup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Section group (SHTGROUP = 17).</div></li><li id="k-ShtSymtabShndx"><code><strong class="tok-constructor">ShtSymtabShndx</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Extended symbol section index table (SHTSYMTABSHNDX = 18).</div></li><li id="k-ShtGnuHash"><code><strong class="tok-constructor">ShtGnuHash</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">GNU-style hash table (SHTGNUHASH = 0x6ffffff6).</div></li><li id="k-ShtGnuVerdef"><code><strong class="tok-constructor">ShtGnuVerdef</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">GNU symbol version definitions (SHTGNUVERDEF = 0x6ffffffd).</div></li><li id="k-ShtGnuVerneed"><code><strong class="tok-constructor">ShtGnuVerneed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">GNU symbol version requirements (SHTGNUVERNEED = 0x6ffffffe).</div></li><li id="k-ShtGnuVersym"><code><strong class="tok-constructor">ShtGnuVersym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">GNU symbol version table (SHTGNUVERSYM = 0x6fffffff).</div></li><li id="k-ShtOther"><code><strong class="tok-constructor">ShtOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><div class="doc-child-prose">Any other section type code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ElfSymType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfSymType</strong></code><span class="doc-sig-links"><a href="#t-ElfSymType" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L559" title="View source at line 559">Source</a></span></div>
<div class="doc-body">

Symbol type extracted from the lower nibble of st_info.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SttNotype"><code><strong class="tok-constructor">SttNotype</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Unspecified symbol type (STTNOTYPE = 0).</div></li><li id="k-SttObject"><code><strong class="tok-constructor">SttObject</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Data object (STTOBJECT = 1).</div></li><li id="k-SttFunc"><code><strong class="tok-constructor">SttFunc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Executable function (STTFUNC = 2).</div></li><li id="k-SttSection"><code><strong class="tok-constructor">SttSection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Section symbol (STTSECTION = 3).</div></li><li id="k-SttFile"><code><strong class="tok-constructor">SttFile</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Source file name symbol (STTFILE = 4).</div></li><li id="k-SttCommon"><code><strong class="tok-constructor">SttCommon</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Common data object (STTCOMMON = 5).</div></li><li id="k-SttTls"><code><strong class="tok-constructor">SttTls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Thread-local storage object (STTTLS = 6).</div></li><li id="k-SttOther"><code><strong class="tok-constructor">SttOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><div class="doc-child-prose">Other OS- or processor-specific symbol type.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ElfSymbol">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfSymbol</strong></code><span class="doc-sig-links"><a href="#t-ElfSymbol" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L964" title="View source at line 964">Source</a></span></div>
<div class="doc-body">

Parsed entry from a SHT_SYMTAB or SHT_DYNSYM section.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ElfSymbol"><code><strong class="tok-constructor">ElfSymbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a></code><div class="doc-child-prose">Construct an ElfSymbol from name, info, other, section index, value, size.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ElfType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ElfType</strong></code><span class="doc-sig-links"><a href="#t-ElfType" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

ELF object file type (e_type).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ElfTypeNone"><code><strong class="tok-constructor">ElfTypeNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code><div class="doc-child-prose">No file type (ETNONE = 0).</div></li><li id="k-ElfTypeRel"><code><strong class="tok-constructor">ElfTypeRel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code><div class="doc-child-prose">Relocatable object file (ETREL = 1).</div></li><li id="k-ElfTypeExec"><code><strong class="tok-constructor">ElfTypeExec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code><div class="doc-child-prose">Executable file (ETEXEC = 2).</div></li><li id="k-ElfTypeDyn"><code><strong class="tok-constructor">ElfTypeDyn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code><div class="doc-child-prose">Shared object or position-independent executable (ETDYN = 3).</div></li><li id="k-ElfTypeCore"><code><strong class="tok-constructor">ElfTypeCore</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code><div class="doc-child-prose">Core dump file (ETCORE = 4).</div></li><li id="k-ElfTypeOther"><code><strong class="tok-constructor">ElfTypeOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code><div class="doc-child-prose">Other or processor/OS-specific file type.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Named errors reported when parsing or inspecting an ELF binary.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Input ended before a required field or table at the given byte offset.</div></li><li id="k-BadMagic"><code><strong class="tok-constructor">BadMagic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">First four bytes do not match the 0x7f E L F magic sequence.</div></li><li id="k-UnsupportedClass"><code><strong class="tok-constructor">UnsupportedClass</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Identification byte EICLASS is neither ELFCLASS32 nor ELFCLASS64.</div></li><li id="k-UnsupportedData"><code><strong class="tok-constructor">UnsupportedData</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Identification byte EIDATA is neither ELFDATA2LSB nor ELFDATA2MSB.</div></li><li id="k-UnsupportedVersion"><code><strong class="tok-constructor">UnsupportedVersion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Identification byte EIVERSION is not EVCURRENT.</div></li><li id="k-InvalidHeader"><code><strong class="tok-constructor">InvalidHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Structural error in the ELF file header.</div></li><li id="k-InvalidSection"><code><strong class="tok-constructor">InvalidSection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Invalid section header or out-of-range section reference at index.</div></li><li id="k-InvalidProgram"><code><strong class="tok-constructor">InvalidProgram</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Invalid program header or out-of-range segment reference at index.</div></li><li id="k-NoSymbols"><code><strong class="tok-constructor">NoSymbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Requested symbol table section is absent.</div></li><li id="k-NobitsSection"><code><strong class="tok-constructor">NobitsSection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Attempted to read file bytes from a SHTNOBITS section.</div></li><li id="k-InvalidDynTag"><code><strong class="tok-constructor">InvalidDynTag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Requested a dynamic string lookup for a non-string dynamic tag.</div></li><li id="k-UnsupportedCompression"><code><strong class="tok-constructor">UnsupportedCompression</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Section carries SHFCOMPRESSED with an unsupported compression type.</div></li><li id="k-DecompressFailed"><code><strong class="tok-constructor">DecompressFailed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a></code><div class="doc-child-prose">Zlib decompression of a compressed section failed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-File">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code><span class="doc-sig-links"><a href="#t-File" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1085" title="View source at line 1085">Source</a></span></div>
<div class="doc-body">

Parsed ELF object or executable holding headers and backing bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-File"><code><strong class="tok-constructor">File</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a></code><div class="doc-child-prose">Construct an ElfFile from its file header, program headers, section headers, and backing bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Header">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code><span class="doc-sig-links"><a href="#t-Header" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L812" title="View source at line 812">Source</a></span></div>
<div class="doc-body">

Parsed ELF file header normalized across 32-bit and 64-bit formats.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Header"><code><strong class="tok-constructor">Header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a></code><div class="doc-child-prose">Construct an ElfHeader from class, data, version, OSABI, ABI version, byte order, type, machine, entry, flags.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ImportedSymbol">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ImportedSymbol</strong></code><span class="doc-sig-links"><a href="#t-ImportedSymbol" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1005" title="View source at line 1005">Source</a></span></div>
<div class="doc-body">

Dynamically imported symbol (STB_GLOBAL with SHN_UNDEF in SHT_DYNSYM).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ImportedSymbol"><code><strong class="tok-constructor">ImportedSymbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a></code><div class="doc-child-prose">Construct an ElfImportedSymbol from symbol name, version, and library name.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Machine">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Machine</strong></code><span class="doc-sig-links"><a href="#t-Machine" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

ELF machine architecture (e_machine).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ElfMachineNone"><code><strong class="tok-constructor">ElfMachineNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">Unknown machine (EMNONE = 0).</div></li><li id="k-ElfMachineSparc"><code><strong class="tok-constructor">ElfMachineSparc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">SPARC (EMSPARC = 2).</div></li><li id="k-ElfMachine386"><code><strong class="tok-constructor">ElfMachine386</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">Intel 80386 (EM386 = 3).</div></li><li id="k-ElfMachineMips"><code><strong class="tok-constructor">ElfMachineMips</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">MIPS (EMMIPS = 8).</div></li><li id="k-ElfMachinePpc"><code><strong class="tok-constructor">ElfMachinePpc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">PowerPC 32-bit (EMPPC = 20).</div></li><li id="k-ElfMachinePpc64"><code><strong class="tok-constructor">ElfMachinePpc64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">PowerPC 64-bit (EMPPC64 = 21).</div></li><li id="k-ElfMachineS390"><code><strong class="tok-constructor">ElfMachineS390</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">IBM S/390 (EMS390 = 22).</div></li><li id="k-ElfMachineArm"><code><strong class="tok-constructor">ElfMachineArm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">ARM 32-bit (EMARM = 40).</div></li><li id="k-ElfMachineX8664"><code><strong class="tok-constructor">ElfMachineX8664</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">AMD x86-64 (EMX8664 = 62).</div></li><li id="k-ElfMachineAarch64"><code><strong class="tok-constructor">ElfMachineAarch64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">ARM 64-bit AArch64 (EMAARCH64 = 183).</div></li><li id="k-ElfMachineRiscv"><code><strong class="tok-constructor">ElfMachineRiscv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">RISC-V (EMRISCV = 243).</div></li><li id="k-ElfMachineLoongArch"><code><strong class="tok-constructor">ElfMachineLoongArch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">LoongArch (EMLOONGARCH = 258).</div></li><li id="k-ElfMachineOther"><code><strong class="tok-constructor">ElfMachineOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><div class="doc-child-prose">Any other machine architecture code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OsAbi">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OsAbi</strong></code><span class="doc-sig-links"><a href="#t-OsAbi" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L331" title="View source at line 331">Source</a></span></div>
<div class="doc-body">

ELF OS/ABI identification (EI_OSABI).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ElfOsAbiNone"><code><strong class="tok-constructor">ElfOsAbiNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">System V / unspecified (0).</div></li><li id="k-ElfOsAbiNetBsd"><code><strong class="tok-constructor">ElfOsAbiNetBsd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">NetBSD (2).</div></li><li id="k-ElfOsAbiLinux"><code><strong class="tok-constructor">ElfOsAbiLinux</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">Linux / GNU (3).</div></li><li id="k-ElfOsAbiSolaris"><code><strong class="tok-constructor">ElfOsAbiSolaris</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">Solaris (6).</div></li><li id="k-ElfOsAbiFreeBsd"><code><strong class="tok-constructor">ElfOsAbiFreeBsd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">FreeBSD (9).</div></li><li id="k-ElfOsAbiOpenBsd"><code><strong class="tok-constructor">ElfOsAbiOpenBsd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">OpenBSD (12).</div></li><li id="k-ElfOsAbiArm"><code><strong class="tok-constructor">ElfOsAbiArm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">ARM ABI (97).</div></li><li id="k-ElfOsAbiStandalone"><code><strong class="tok-constructor">ElfOsAbiStandalone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">Standalone embedded application (255).</div></li><li id="k-ElfOsAbiOther"><code><strong class="tok-constructor">ElfOsAbiOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><div class="doc-child-prose">Any other OS/ABI code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ProgHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProgHeader</strong></code><span class="doc-sig-links"><a href="#t-ProgHeader" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L857" title="View source at line 857">Source</a></span></div>
<div class="doc-body">

Parsed ELF program header entry (segment).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ProgHeader"><code><strong class="tok-constructor">ProgHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a></code><div class="doc-child-prose">Construct an ElfProgHeader from type, flags, offset, vaddr, paddr, filesz, memsz, align.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Rel">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rel</strong></code><span class="doc-sig-links"><a href="#t-Rel" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1022" title="View source at line 1022">Source</a></span></div>
<div class="doc-body">

Relocation entry without explicit addend (SHT_REL).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rel"><code><strong class="tok-constructor">Rel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a></code><div class="doc-child-prose">Construct an ElfRel from offset, raw info, symbol index, and relocation type.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Rela">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rela</strong></code><span class="doc-sig-links"><a href="#t-Rela" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1043" title="View source at line 1043">Source</a></span></div>
<div class="doc-body">

Relocation entry with explicit signed addend (SHT_RELA).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rela"><code><strong class="tok-constructor">Rela</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a></code><div class="doc-child-prose">Construct an ElfRela from offset, raw info, signed addend, symbol index, and relocation type.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SectionHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SectionHeader</strong></code><span class="doc-sig-links"><a href="#t-SectionHeader" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L901" title="View source at line 901">Source</a></span></div>
<div class="doc-body">

Parsed ELF section header with resolved section name and compression metadata.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SectionHeader"><code><strong class="tok-constructor">SectionHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">ElfCompressionInfo</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a></code><div class="doc-child-prose">Construct an ElfSectionHeader from name, type, flags, addr, offset, size, link, info, addralign, entsize, file-size, compression.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SymBind">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SymBind</strong></code><span class="doc-sig-links"><a href="#t-SymBind" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L540" title="View source at line 540">Source</a></span></div>
<div class="doc-body">

Symbol binding extracted from the upper nibble of st_info.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StbLocal"><code><strong class="tok-constructor">StbLocal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code><div class="doc-child-prose">Local symbol not visible outside its object file (STBLOCAL = 0).</div></li><li id="k-StbGlobal"><code><strong class="tok-constructor">StbGlobal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code><div class="doc-child-prose">Global symbol visible across object files (STBGLOBAL = 1).</div></li><li id="k-StbWeak"><code><strong class="tok-constructor">StbWeak</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code><div class="doc-child-prose">Weak global symbol (STBWEAK = 2).</div></li><li id="k-StbOther"><code><strong class="tok-constructor">StbOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code><div class="doc-child-prose">Other OS- or processor-specific binding.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SymVis">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SymVis</strong></code><span class="doc-sig-links"><a href="#t-SymVis" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L590" title="View source at line 590">Source</a></span></div>
<div class="doc-body">

Symbol visibility extracted from the low two bits of st_other.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-StvDefault"><code><strong class="tok-constructor">StvDefault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code><div class="doc-child-prose">Default visibility (STVDEFAULT = 0).</div></li><li id="k-StvInternal"><code><strong class="tok-constructor">StvInternal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code><div class="doc-child-prose">Processor-specific internal visibility (STVINTERNAL = 1).</div></li><li id="k-StvHidden"><code><strong class="tok-constructor">StvHidden</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code><div class="doc-child-prose">Hidden from other components (STVHIDDEN = 2).</div></li><li id="k-StvProtected"><code><strong class="tok-constructor">StvProtected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code><div class="doc-child-prose">Visible but non-preemptible (STVPROTECTED = 3).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-abi-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">abi-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-abi-version" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L833" title="View source at line 833">Source</a></span></div>
<div class="doc-body">

ELF ABI version byte.

</div>
</article>

<article class="doc-entry" id="v-byte-order">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">byte-order</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a></code><span class="doc-sig-links"><a href="#v-byte-order" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L837" title="View source at line 837">Source</a></span></div>
<div class="doc-body">

Byte order used to decode multi-byte integers in this ELF file.

</div>
</article>

<article class="doc-entry" id="v-class-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">class-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-class-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Numeric EI_CLASS value for an ElfClass.

</div>
</article>

<article class="doc-entry" id="v-compress-zlib">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">compress-zlib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-compress-zlib" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Zlib compression identifier (ELFCOMPRESS_ZLIB).

</div>
</article>

<article class="doc-entry" id="v-data-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">data-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-data-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L226" title="View source at line 226">Source</a></span></div>
<div class="doc-body">

Numeric EI_DATA value for an ElfData.

</div>
</article>

<article class="doc-entry" id="v-dyn-raw-tag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dyn-raw-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dyn-raw-tag" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1077" title="View source at line 1077">Source</a></span></div>
<div class="doc-body">

Raw numeric d_tag value.

</div>
</article>

<article class="doc-entry" id="v-dyn-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dyn-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-dyn-string" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1978" title="View source at line 1978">Source</a></span></div>
<div class="doc-body">

Return the strings listed for a string-valued dynamic tag (DtNeeded, DtSoname, DtRpath, DtRunpath).

</div>
</article>

<article class="doc-entry" id="v-dyn-tag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dyn-tag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a></code><span class="doc-sig-links"><a href="#v-dyn-tag" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1073" title="View source at line 1073">Source</a></span></div>
<div class="doc-body">

Decoded dynamic tag.

</div>
</article>

<article class="doc-entry" id="v-dyn-tag-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dyn-tag-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dyn-tag-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L754" title="View source at line 754">Source</a></span></div>
<div class="doc-body">

Numeric d_tag code for an ElfDynTag.

</div>
</article>

<article class="doc-entry" id="v-dyn-val">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dyn-val</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dyn-val" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1081" title="View source at line 1081">Source</a></span></div>
<div class="doc-body">

Entry value or virtual address (d_val / d_ptr).

</div>
</article>

<article class="doc-entry" id="v-dyn-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dyn-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynTag" title="data/elf.DynTag">DynTag</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a>)</code><span class="doc-sig-links"><a href="#v-dyn-value" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1955" title="View source at line 1955">Source</a></span></div>
<div class="doc-body">

Return all values listed for the given tag in the SHT_DYNAMIC section.

</div>
</article>

<article class="doc-entry" id="v-dynamic-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dynamic-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-DynEntry" title="data/elf.DynEntry">DynEntry</a>)</code><span class="doc-sig-links"><a href="#v-dynamic-entries" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1933" title="View source at line 1933">Source</a></span></div>
<div class="doc-body">

Return all dynamic entries from the SHT_DYNAMIC section, or empty list if none exists.

</div>
</article>

<article class="doc-entry" id="v-dynamic-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dynamic-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a>)</code><span class="doc-sig-links"><a href="#v-dynamic-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1821" title="View source at line 1821">Source</a></span></div>
<div class="doc-body">

Return all symbols from the SHT_DYNSYM section, omitting the dummy symbol at index 0.

</div>
</article>

<article class="doc-entry" id="v-elf-class">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elf-class</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Class" title="data/elf.Class">Class</a></code><span class="doc-sig-links"><a href="#v-elf-class" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L817" title="View source at line 817">Source</a></span></div>
<div class="doc-body">

ELF class (32-bit or 64-bit).

</div>
</article>

<article class="doc-entry" id="v-elf-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elf-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Data" title="data/elf.Data">Data</a></code><span class="doc-sig-links"><a href="#v-elf-data" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L821" title="View source at line 821">Source</a></span></div>
<div class="doc-body">

ELF data encoding (LSB or MSB).

</div>
</article>

<article class="doc-entry" id="v-elf-rel-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elf-rel-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-elf-rel-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1039" title="View source at line 1039">Source</a></span></div>
<div class="doc-body">

Architecture-specific relocation type code.

</div>
</article>

<article class="doc-entry" id="v-elf-rela-addend">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elf-rela-addend</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-elf-rela-addend" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1056" title="View source at line 1056">Source</a></span></div>
<div class="doc-body">

Signed constant addend.

</div>
</article>

<article class="doc-entry" id="v-elf-rela-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elf-rela-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-elf-rela-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1064" title="View source at line 1064">Source</a></span></div>
<div class="doc-body">

Architecture-specific relocation type code.

</div>
</article>

<article class="doc-entry" id="v-elf-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elf-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a></code><span class="doc-sig-links"><a href="#v-elf-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L841" title="View source at line 841">Source</a></span></div>
<div class="doc-body">

Object file type (relocatable, executable, shared object, core).

</div>
</article>

<article class="doc-entry" id="v-entry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-entry" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L849" title="View source at line 849">Source</a></span></div>
<div class="doc-body">

Virtual address of the program entry point.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

Render a human-readable diagnostic for an ELF error.

</div>
</article>

<article class="doc-entry" id="v-file-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a></code><span class="doc-sig-links"><a href="#v-file-header" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1090" title="View source at line 1090">Source</a></span></div>
<div class="doc-body">

File header of a parsed ELF binary.

</div>
</article>

<article class="doc-entry" id="v-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-flags" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L853" title="View source at line 853">Source</a></span></div>
<div class="doc-body">

Processor-specific header flags.

</div>
</article>

<article class="doc-entry" id="v-imported-libraries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-libraries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-imported-libraries" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1992" title="View source at line 1992">Source</a></span></div>
<div class="doc-body">

Return the shared library names listed by DT_NEEDED entries.

</div>
</article>

<article class="doc-entry" id="v-imported-library">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-library</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-imported-library" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1018" title="View source at line 1018">Source</a></span></div>
<div class="doc-body">

Associated defining library name, or empty when unversioned.

</div>
</article>

<article class="doc-entry" id="v-imported-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-imported-name" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1010" title="View source at line 1010">Source</a></span></div>
<div class="doc-body">

Imported symbol name.

</div>
</article>

<article class="doc-entry" id="v-imported-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a>)</code><span class="doc-sig-links"><a href="#v-imported-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L2005" title="View source at line 2005">Source</a></span></div>
<div class="doc-body">

Return all global undefined symbols from SHT_DYNSYM expected to be resolved at dynamic load time.

</div>
</article>

<article class="doc-entry" id="v-imported-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ImportedSymbol" title="data/elf.ImportedSymbol">ImportedSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-imported-version" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1014" title="View source at line 1014">Source</a></span></div>
<div class="doc-body">

Associated symbol version string, or empty when unversioned.

</div>
</article>

<article class="doc-entry" id="v-machine">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">machine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a></code><span class="doc-sig-links"><a href="#v-machine" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L845" title="View source at line 845">Source</a></span></div>
<div class="doc-body">

Machine architecture.

</div>
</article>

<article class="doc-entry" id="v-machine-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">machine-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Machine" title="data/elf.Machine">Machine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-machine-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Numeric e_machine code for an ElfMachine.

</div>
</article>

<article class="doc-entry" id="v-osabi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">osabi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a></code><span class="doc-sig-links"><a href="#v-osabi" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L829" title="View source at line 829">Source</a></span></div>
<div class="doc-body">

ELF OS/ABI identification.

</div>
</article>

<article class="doc-entry" id="v-osabi-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">osabi-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-OsAbi" title="data/elf.OsAbi">OsAbi</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-osabi-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L365" title="View source at line 365">Source</a></span></div>
<div class="doc-body">

Numeric EI_OSABI code for an ElfOsAbi.

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1615" title="View source at line 1615">Source</a></span></div>
<div class="doc-body">

Parse an ELF32 or ELF64 binary from raw bytes.

</div>
</article>

<article class="doc-entry" id="v-pf-r">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pf-r</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pf-r" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Readable permission flag on a program header (PF_R).

</div>
</article>

<article class="doc-entry" id="v-pf-w">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pf-w</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pf-w" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Writable permission flag on a program header (PF_W).

</div>
</article>

<article class="doc-entry" id="v-pf-x">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pf-x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-pf-x" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Executable permission flag on a program header (PF_X).

</div>
</article>

<article class="doc-entry" id="v-prog-align">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-prog-align" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L890" title="View source at line 890">Source</a></span></div>
<div class="doc-body">

Segment alignment in bytes.

</div>
</article>

<article class="doc-entry" id="v-prog-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-prog-data" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1717" title="View source at line 1717">Source</a></span></div>
<div class="doc-body">

Read the file-backed bytes of a program header segment.

</div>
</article>

<article class="doc-entry" id="v-prog-filesz">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-filesz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-prog-filesz" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L882" title="View source at line 882">Source</a></span></div>
<div class="doc-body">

Segment size in the file in bytes.

</div>
</article>

<article class="doc-entry" id="v-prog-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-prog-flags" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L866" title="View source at line 866">Source</a></span></div>
<div class="doc-body">

Segment permission flags bitmask (pf-r, pf-w, pf-x).

</div>
</article>

<article class="doc-entry" id="v-prog-memsz">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-memsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-prog-memsz" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L886" title="View source at line 886">Source</a></span></div>
<div class="doc-body">

Segment size in memory in bytes.

</div>
</article>

<article class="doc-entry" id="v-prog-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-prog-offset" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L870" title="View source at line 870">Source</a></span></div>
<div class="doc-body">

File byte offset of the segment data.

</div>
</article>

<article class="doc-entry" id="v-prog-paddr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-paddr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-prog-paddr" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L878" title="View source at line 878">Source</a></span></div>
<div class="doc-body">

Physical memory address of the segment.

</div>
</article>

<article class="doc-entry" id="v-prog-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a></code><span class="doc-sig-links"><a href="#v-prog-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L862" title="View source at line 862">Source</a></span></div>
<div class="doc-body">

Segment type.

</div>
</article>

<article class="doc-entry" id="v-prog-type-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfProgType" title="data/elf.ElfProgType">ElfProgType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-prog-type-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

Numeric p_type code for an ElfProgType.

</div>
</article>

<article class="doc-entry" id="v-prog-vaddr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">prog-vaddr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-prog-vaddr" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L874" title="View source at line 874">Source</a></span></div>
<div class="doc-body">

Virtual memory address of the segment.

</div>
</article>

<article class="doc-entry" id="v-progs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">progs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ProgHeader" title="data/elf.ProgHeader">ProgHeader</a></code><span class="doc-sig-links"><a href="#v-progs" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1094" title="View source at line 1094">Source</a></span></div>
<div class="doc-body">

Program headers (segments) of a parsed ELF binary.

</div>
</article>

<article class="doc-entry" id="v-r-sym32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">r-sym32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-r-sym32" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L792" title="View source at line 792">Source</a></span></div>
<div class="doc-body">

Extract the symbol index from a 32-bit relocation r_info word.

</div>
</article>

<article class="doc-entry" id="v-r-sym64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">r-sym64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-r-sym64" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L800" title="View source at line 800">Source</a></span></div>
<div class="doc-body">

Extract the symbol index from a 64-bit relocation r_info word.

</div>
</article>

<article class="doc-entry" id="v-r-type32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">r-type32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-r-type32" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L796" title="View source at line 796">Source</a></span></div>
<div class="doc-body">

Extract the relocation type from a 32-bit relocation r_info word.

</div>
</article>

<article class="doc-entry" id="v-r-type64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">r-type64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-r-type64" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L804" title="View source at line 804">Source</a></span></div>
<div class="doc-body">

Extract the relocation type from a 64-bit relocation r_info word.

</div>
</article>

<article class="doc-entry" id="v-rel-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rel-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-rel-info" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1031" title="View source at line 1031">Source</a></span></div>
<div class="doc-body">

Raw r_info word.

</div>
</article>

<article class="doc-entry" id="v-rel-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rel-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-rel-offset" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1027" title="View source at line 1027">Source</a></span></div>
<div class="doc-body">

Offset to apply the relocation.

</div>
</article>

<article class="doc-entry" id="v-rel-sym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rel-sym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rel-sym" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1035" title="View source at line 1035">Source</a></span></div>
<div class="doc-body">

Symbol table index referenced by the relocation.

</div>
</article>

<article class="doc-entry" id="v-rela-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rela-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-rela-info" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1052" title="View source at line 1052">Source</a></span></div>
<div class="doc-body">

Raw r_info word.

</div>
</article>

<article class="doc-entry" id="v-rela-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rela-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-rela-offset" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1048" title="View source at line 1048">Source</a></span></div>
<div class="doc-body">

Offset to apply the relocation.

</div>
</article>

<article class="doc-entry" id="v-rela-sym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rela-sym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rela-sym" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1060" title="View source at line 1060">Source</a></span></div>
<div class="doc-body">

Symbol table index referenced by the relocation.

</div>
</article>

<article class="doc-entry" id="v-relocations-rel">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">relocations-rel</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rel" title="data/elf.Rel">Rel</a>)</code><span class="doc-sig-links"><a href="#v-relocations-rel" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1852" title="View source at line 1852">Source</a></span></div>
<div class="doc-body">

Parse all SHT_REL entries from a relocation section.

</div>
</article>

<article class="doc-entry" id="v-relocations-rela">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">relocations-rela</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Rela" title="data/elf.Rela">Rela</a>)</code><span class="doc-sig-links"><a href="#v-relocations-rela" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1893" title="View source at line 1893">Source</a></span></div>
<div class="doc-body">

Parse all SHT_RELA entries from a relocation section.

</div>
</article>

<article class="doc-entry" id="v-section">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a></code><span class="doc-sig-links"><a href="#v-section" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1662" title="View source at line 1662">Source</a></span></div>
<div class="doc-body">

Find the first section with the given name.

</div>
</article>

<article class="doc-entry" id="v-section-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-section-addr" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L918" title="View source at line 918">Source</a></span></div>
<div class="doc-body">

Virtual address of the section in memory.

</div>
</article>

<article class="doc-entry" id="v-section-addralign">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-addralign</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-section-addralign" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L938" title="View source at line 938">Source</a></span></div>
<div class="doc-body">

Required alignment in bytes (uncompressed alignment when compressed).

</div>
</article>

<article class="doc-entry" id="v-section-by-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-by-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a></code><span class="doc-sig-links"><a href="#v-section-by-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1674" title="View source at line 1674">Source</a></span></div>
<div class="doc-body">

Find the first section matching the given section type.

</div>
</article>

<article class="doc-entry" id="v-section-compressed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-compressed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-section-compressed" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L950" title="View source at line 950">Source</a></span></div>
<div class="doc-body">

Whether the section carries SHF_COMPRESSED.

</div>
</article>

<article class="doc-entry" id="v-section-compression-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-compression-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-section-compression-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L957" title="View source at line 957">Source</a></span></div>
<div class="doc-body">

Compression type code (0 when uncompressed, 1 for zlib).

</div>
</article>

<article class="doc-entry" id="v-section-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-section-data" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1686" title="View source at line 1686">Source</a></span></div>
<div class="doc-body">

Read the contents of an ELF section, automatically decompressing zlib SHF_COMPRESSED sections.

</div>
</article>

<article class="doc-entry" id="v-section-entsize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-entsize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-section-entsize" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L942" title="View source at line 942">Source</a></span></div>
<div class="doc-body">

Entry size in bytes for fixed-size tables.

</div>
</article>

<article class="doc-entry" id="v-section-file-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-file-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-section-file-size" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L946" title="View source at line 946">Source</a></span></div>
<div class="doc-body">

Number of bytes occupied by the section in the file.

</div>
</article>

<article class="doc-entry" id="v-section-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-section-flags" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L914" title="View source at line 914">Source</a></span></div>
<div class="doc-body">

Section flags bitmask.

</div>
</article>

<article class="doc-entry" id="v-section-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-section-info" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L934" title="View source at line 934">Source</a></span></div>
<div class="doc-body">

Extra section-specific information (sh_info).

</div>
</article>

<article class="doc-entry" id="v-section-link">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-section-link" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L930" title="View source at line 930">Source</a></span></div>
<div class="doc-body">

Linked section header index (sh_link).

</div>
</article>

<article class="doc-entry" id="v-section-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-section-name" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L906" title="View source at line 906">Source</a></span></div>
<div class="doc-body">

Resolved section name from the section header string table.

</div>
</article>

<article class="doc-entry" id="v-section-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-section-offset" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L922" title="View source at line 922">Source</a></span></div>
<div class="doc-body">

File byte offset of the section.

</div>
</article>

<article class="doc-entry" id="v-section-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-section-size" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L926" title="View source at line 926">Source</a></span></div>
<div class="doc-body">

Logical section size in bytes (uncompressed size when SHF_COMPRESSED is set).

</div>
</article>

<article class="doc-entry" id="v-section-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a></code><span class="doc-sig-links"><a href="#v-section-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L910" title="View source at line 910">Source</a></span></div>
<div class="doc-body">

Section type.

</div>
</article>

<article class="doc-entry" id="v-section-type-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSectionType" title="data/elf.ElfSectionType">ElfSectionType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-section-type-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L514" title="View source at line 514">Source</a></span></div>
<div class="doc-body">

Numeric sh_type code for an ElfSectionType.

</div>
</article>

<article class="doc-entry" id="v-sections">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SectionHeader" title="data/elf.SectionHeader">SectionHeader</a></code><span class="doc-sig-links"><a href="#v-sections" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1098" title="View source at line 1098">Source</a></span></div>
<div class="doc-body">

Section headers of a parsed ELF binary.

</div>
</article>

<article class="doc-entry" id="v-shf-alloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-alloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-alloc" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

Section occupies memory during execution (SHF_ALLOC).

</div>
</article>

<article class="doc-entry" id="v-shf-compressed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-compressed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-compressed" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Section data is compressed with a Chdr prefix (SHF_COMPRESSED).

</div>
</article>

<article class="doc-entry" id="v-shf-execinstr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-execinstr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-execinstr" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

Section contains executable instructions (SHF_EXECINSTR).

</div>
</article>

<article class="doc-entry" id="v-shf-group">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-group" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Section is a member of a section group (SHF_GROUP).

</div>
</article>

<article class="doc-entry" id="v-shf-info-link">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-info-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-info-link" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Section sh_info holds a section header index (SHF_INFO_LINK).

</div>
</article>

<article class="doc-entry" id="v-shf-link-order">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-link-order</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-link-order" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Section preserves special ordering requirements (SHF_LINK_ORDER).

</div>
</article>

<article class="doc-entry" id="v-shf-merge">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-merge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-merge" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

Section elements may be merged (SHF_MERGE).

</div>
</article>

<article class="doc-entry" id="v-shf-strings">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-strings</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-strings" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

Section contains NUL-terminated strings (SHF_STRINGS).

</div>
</article>

<article class="doc-entry" id="v-shf-tls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-tls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-tls" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Section holds thread-local storage (SHF_TLS).

</div>
</article>

<article class="doc-entry" id="v-shf-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shf-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-shf-write" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

Section contains writable data (SHF_WRITE).

</div>
</article>

<article class="doc-entry" id="v-shn-abs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shn-abs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shn-abs" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Absolute symbol section index (SHN_ABS).

</div>
</article>

<article class="doc-entry" id="v-shn-common">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shn-common</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shn-common" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Common symbol section index (SHN_COMMON).

</div>
</article>

<article class="doc-entry" id="v-shn-undef">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shn-undef</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shn-undef" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Undefined section index (SHN_UNDEF).

</div>
</article>

<article class="doc-entry" id="v-shn-xindex">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shn-xindex</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-shn-xindex" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L193" title="View source at line 193">Source</a></span></div>
<div class="doc-body">

Extended section index escape value (SHN_XINDEX).

</div>
</article>

<article class="doc-entry" id="v-st-bind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">st-bind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code><span class="doc-sig-links"><a href="#v-st-bind" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L609" title="View source at line 609">Source</a></span></div>
<div class="doc-body">

Extract the symbol binding from st_info (ST_BIND).

</div>
</article>

<article class="doc-entry" id="v-st-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">st-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-st-info" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L640" title="View source at line 640">Source</a></span></div>
<div class="doc-body">

Combine a symbol binding and symbol type into st_info (ST_INFO).

</div>
</article>

<article class="doc-entry" id="v-st-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">st-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><span class="doc-sig-links"><a href="#v-st-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L618" title="View source at line 618">Source</a></span></div>
<div class="doc-body">

Extract the symbol type from st_info (ST_TYPE).

</div>
</article>

<article class="doc-entry" id="v-st-visibility">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">st-visibility</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code><span class="doc-sig-links"><a href="#v-st-visibility" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L631" title="View source at line 631">Source</a></span></div>
<div class="doc-body">

Extract the symbol visibility from st_other (ST_VISIBILITY).

</div>
</article>

<article class="doc-entry" id="v-sym-bind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-bind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a></code><span class="doc-sig-links"><a href="#v-sym-bind" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L993" title="View source at line 993">Source</a></span></div>
<div class="doc-body">

Decoded symbol binding.

</div>
</article>

<article class="doc-entry" id="v-sym-bind-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-bind-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymBind" title="data/elf.SymBind">SymBind</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sym-bind-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Numeric binding value for an ElfSymBind.

</div>
</article>

<article class="doc-entry" id="v-sym-info">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sym-info" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L973" title="View source at line 973">Source</a></span></div>
<div class="doc-body">

Raw st_info byte encoding binding and type.

</div>
</article>

<article class="doc-entry" id="v-sym-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-sym-name" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L969" title="View source at line 969">Source</a></span></div>
<div class="doc-body">

Symbol name from the linked string table.

</div>
</article>

<article class="doc-entry" id="v-sym-other">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-other</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sym-other" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L977" title="View source at line 977">Source</a></span></div>
<div class="doc-body">

Raw st_other byte encoding symbol visibility.

</div>
</article>

<article class="doc-entry" id="v-sym-section">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sym-section" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L981" title="View source at line 981">Source</a></span></div>
<div class="doc-body">

Section header index (or special index such as shn-undef or shn-abs).

</div>
</article>

<article class="doc-entry" id="v-sym-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sym-size" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L989" title="View source at line 989">Source</a></span></div>
<div class="doc-body">

Symbol size in bytes.

</div>
</article>

<article class="doc-entry" id="v-sym-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a></code><span class="doc-sig-links"><a href="#v-sym-type" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L997" title="View source at line 997">Source</a></span></div>
<div class="doc-body">

Decoded symbol type.

</div>
</article>

<article class="doc-entry" id="v-sym-type-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymType" title="data/elf.ElfSymType">ElfSymType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sym-type-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L578" title="View source at line 578">Source</a></span></div>
<div class="doc-body">

Numeric type value for an ElfSymType.

</div>
</article>

<article class="doc-entry" id="v-sym-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sym-value" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L985" title="View source at line 985">Source</a></span></div>
<div class="doc-body">

Symbol value (address or offset).

</div>
</article>

<article class="doc-entry" id="v-sym-vis-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-vis-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sym-vis-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L601" title="View source at line 601">Source</a></span></div>
<div class="doc-body">

Numeric visibility code for an ElfSymVis.

</div>
</article>

<article class="doc-entry" id="v-sym-visibility">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-visibility</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-SymVis" title="data/elf.SymVis">SymVis</a></code><span class="doc-sig-links"><a href="#v-sym-visibility" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1001" title="View source at line 1001">Source</a></span></div>
<div class="doc-body">

Decoded symbol visibility.

</div>
</article>

<article class="doc-entry" id="v-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-File" title="data/elf.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfSymbol" title="data/elf.ElfSymbol">ElfSymbol</a>)</code><span class="doc-sig-links"><a href="#v-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L1817" title="View source at line 1817">Source</a></span></div>
<div class="doc-body">

Return all symbols from the SHT_SYMTAB section, omitting the dummy symbol at index 0.

</div>
</article>

<article class="doc-entry" id="v-type-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-ElfType" title="data/elf.ElfType">ElfType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-type-code" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L258" title="View source at line 258">Source</a></span></div>
<div class="doc-body">

Numeric e_type code for an ElfType.

</div>
</article>

<article class="doc-entry" id="v-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Header" title="data/elf.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-version" title="Permalink">#</a><a href="/packages/stdlib/data/elf/source/#L825" title="View source at line 825">Source</a></span></div>
<div class="doc-body">

ELF identification version byte.

</div>
</article>
