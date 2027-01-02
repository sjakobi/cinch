# data/pe

Bounds-checked PE32, PE32+ and COFF binary parser for headers, data directories, sections, COFF symbols, imports and exports.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/pe</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/pe/source/">View source</a><a href="/packages/search/?q=%2Bdata/pe">Search module</a><a href="/reference-sources/data/pe.cinch" download="pe.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/bytes](bytes.md), [data/list](list.md), [data/machine](machine.md), [data/nat](nat.md), [data/option](option.md), [data/result](result.md), [data/string](string.md), [text/binary](../text/binary.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure bounds-checked parser for PE32, PE32+, and COFF object/executable files.
Supports DOS header and PE signature validation, COFF file headers, PE32 and PE32+
optional headers with data directories, section headers and section data, COFF symbol
and string tables (including auxiliary record skipping and long /offset section names),
import directories and imported libraries/symbols, and export directories.

</details>

<details class="doc-synopsis"><summary>Synopsis (123 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-DataDirectory">DataDirectory</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DataDirectory</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Export">Export</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Export</strong></code></li><li><a class="syn-name" href="#t-ExportDirectory">ExportDirectory</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ExportDirectory</strong></code></li><li><a class="syn-name" href="#t-File">File</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code></li><li><a class="syn-name" href="#t-FileHeader">FileHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FileHeader</strong></code></li><li><a class="syn-name" href="#t-ImportDirectory">ImportDirectory</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ImportDirectory</strong></code></li><li><a class="syn-name" href="#t-Machine">Machine</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Machine</strong></code></li><li><a class="syn-name" href="#t-OptionalHeader">OptionalHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptionalHeader</strong></code></li><li><a class="syn-name" href="#t-OptionalHeader32">OptionalHeader32</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptionalHeader32</strong></code></li><li><a class="syn-name" href="#t-OptionalHeader64">OptionalHeader64</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptionalHeader64</strong></code></li><li><a class="syn-name" href="#t-PeImportSymbol">PeImportSymbol</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PeImportSymbol</strong></code></li><li><a class="syn-name" href="#t-PeSymbol">PeSymbol</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PeSymbol</strong></code></li><li><a class="syn-name" href="#t-Section">Section</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Section</strong></code></li><li><a class="syn-name" href="#t-Subsystem">Subsystem</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Subsystem</strong></code></li><li><a class="syn-name" href="#v-data-directory">data-directory</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">data-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a></code></li><li><a class="syn-name" href="#v-dd-size">dd-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dd-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dd-virtual-address">dd-virtual-address</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dd-virtual-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dir-basereloc">dir-basereloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-basereloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-clr">dir-clr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-clr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-debug">dir-debug</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-debug</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-exception">dir-exception</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-exception</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-export">dir-export</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-export</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-iat">dir-iat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-iat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-import">dir-import</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-import</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-resource">dir-resource</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-resource</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-security">dir-security</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-security</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-dir-tls">dir-tls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dir-tls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-expdir-base">expdir-base</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">expdir-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-expdir-entries">expdir-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">expdir-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a></code></li><li><a class="syn-name" href="#v-expdir-name">expdir-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">expdir-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-expdir-num-functions">expdir-num-functions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">expdir-num-functions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-expdir-num-names">expdir-num-names</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">expdir-num-names</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-export-forwarder">export-forwarder</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">export-forwarder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-export-name">export-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">export-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-export-ordinal">export-ordinal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">export-ordinal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-export-rva">export-rva</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">export-rva</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-exports">exports</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">exports</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a>)</code></li><li><a class="syn-name" href="#v-fh-characteristics">fh-characteristics</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fh-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-fh-machine">fh-machine</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fh-machine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code></li><li><a class="syn-name" href="#v-fh-num-sections">fh-num-sections</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fh-num-sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-fh-num-symbols">fh-num-symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fh-num-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-fh-optional-header-size">fh-optional-header-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fh-optional-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-fh-symbol-table-ptr">fh-symbol-table-ptr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fh-symbol-table-ptr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-fh-timestamp">fh-timestamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fh-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-file-dll">file-dll</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-dll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-file-executable-image">file-executable-image</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-executable-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-file-header">file-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a></code></li><li><a class="syn-name" href="#v-file-large-address-aware">file-large-address-aware</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-large-address-aware</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-file-machine32">file-machine32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-machine32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-file-relocs-stripped">file-relocs-stripped</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">file-relocs-stripped</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-imp-dll">imp-dll</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imp-dll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-imp-first-thunk">imp-first-thunk</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imp-first-thunk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-imp-forwarder-chain">imp-forwarder-chain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imp-forwarder-chain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-imp-name-rva">imp-name-rva</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imp-name-rva</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-imp-orig-first-thunk">imp-orig-first-thunk</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imp-orig-first-thunk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-imp-timestamp">imp-timestamp</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imp-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-import-directories">import-directories</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">import-directories</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a>)</code></li><li><a class="syn-name" href="#v-imported-libraries">imported-libraries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-libraries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-imported-symbol-entries">imported-symbol-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-symbol-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a>)</code></li><li><a class="syn-name" href="#v-imported-symbols">imported-symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">imported-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-impsym-by-ordinal">impsym-by-ordinal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">impsym-by-ordinal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-impsym-dll">impsym-dll</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">impsym-dll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-impsym-hint">impsym-hint</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">impsym-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-impsym-name">impsym-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">impsym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-impsym-ordinal">impsym-ordinal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">impsym-ordinal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-machine-code">machine-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">machine-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-magic-pe32">magic-pe32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">magic-pe32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-magic-pe64">magic-pe64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">magic-pe64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-opt32-checksum">opt32-checksum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-checksum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-data-directories">opt32-data-directories</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-data-directories</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a></code></li><li><a class="syn-name" href="#v-opt32-dll-characteristics">opt32-dll-characteristics</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-dll-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-opt32-entry-point">opt32-entry-point</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-entry-point</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-file-alignment">opt32-file-alignment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-file-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-image-base">opt32-image-base</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-image-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-magic">opt32-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-opt32-num-rva-and-sizes">opt32-num-rva-and-sizes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-num-rva-and-sizes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-section-alignment">opt32-section-alignment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-section-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-size-of-headers">opt32-size-of-headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-size-of-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-size-of-image">opt32-size-of-image</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-size-of-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt32-subsystem">opt32-subsystem</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt32-subsystem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code></li><li><a class="syn-name" href="#v-opt64-checksum">opt64-checksum</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-checksum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt64-data-directories">opt64-data-directories</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-data-directories</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a></code></li><li><a class="syn-name" href="#v-opt64-dll-characteristics">opt64-dll-characteristics</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-dll-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-opt64-entry-point">opt64-entry-point</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-entry-point</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt64-file-alignment">opt64-file-alignment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-file-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt64-image-base">opt64-image-base</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-image-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-opt64-magic">opt64-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-opt64-num-rva-and-sizes">opt64-num-rva-and-sizes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-num-rva-and-sizes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt64-section-alignment">opt64-section-alignment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-section-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt64-size-of-headers">opt64-size-of-headers</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-size-of-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt64-size-of-image">opt64-size-of-image</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-size-of-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-opt64-subsystem">opt64-subsystem</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">opt64-subsystem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code></li><li><a class="syn-name" href="#v-optional-header">optional-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">optional-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader" title="data/pe.OptionalHeader">OptionalHeader</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a></code></li><li><a class="syn-name" href="#v-pe-section-data">pe-section-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pe-section-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-scn-cnt-code">scn-cnt-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scn-cnt-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-scn-cnt-initialized-data">scn-cnt-initialized-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scn-cnt-initialized-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-scn-cnt-uninitialized-data">scn-cnt-uninitialized-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scn-cnt-uninitialized-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-scn-mem-discardable">scn-mem-discardable</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scn-mem-discardable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-scn-mem-execute">scn-mem-execute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scn-mem-execute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-scn-mem-read">scn-mem-read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scn-mem-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-scn-mem-write">scn-mem-write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scn-mem-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-characteristics">sec-characteristics</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-line-ptr">sec-line-ptr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-line-ptr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-name">sec-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-sec-num-lines">sec-num-lines</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-num-lines</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-sec-num-relocs">sec-num-relocs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-num-relocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-sec-offset">sec-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-reloc-ptr">sec-reloc-ptr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-reloc-ptr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-size">sec-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-virtual-address">sec-virtual-address</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-virtual-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-virtual-size">sec-virtual-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-virtual-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-section">section</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a></code></li><li><a class="syn-name" href="#v-sections">sections</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a></code></li><li><a class="syn-name" href="#v-subsystem-code">subsystem-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">subsystem-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-sym-name">sym-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-sym-section-number">sym-section-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-section-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code></li><li><a class="syn-name" href="#v-sym-storage-class">sym-storage-class</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-storage-class</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-sym-type">sym-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-sym-value">sym-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sym-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-symbols">symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-DataDirectory">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DataDirectory</strong></code><span class="doc-sig-links"><a href="#t-DataDirectory" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L321" title="View source at line 321">Source</a></span></div>
<div class="doc-body">

One entry in the optional header DataDirectory array.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DataDirectory"><code><strong class="tok-constructor">DataDirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a></code><div class="doc-child-prose">Construct a PeDataDirectory from relative virtual address and byte size.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

Named errors reported when parsing or inspecting a PE or COFF binary.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a></code><div class="doc-child-prose">Input ended before a required field or table at the given byte offset.</div></li><li id="k-BadSignature"><code><strong class="tok-constructor">BadSignature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a></code><div class="doc-child-prose">DOS header is present but the PE\0\0 signature is missing or invalid.</div></li><li id="k-UnsupportedMachine"><code><strong class="tok-constructor">UnsupportedMachine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a></code><div class="doc-child-prose">COFF machine architecture code is not recognized.</div></li><li id="k-UnsupportedOptionalMagic"><code><strong class="tok-constructor">UnsupportedOptionalMagic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a></code><div class="doc-child-prose">Optional header magic is neither PE32 (0x10b) nor PE32+ (0x20b).</div></li><li id="k-InvalidHeader"><code><strong class="tok-constructor">InvalidHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a></code><div class="doc-child-prose">Structural error in the DOS, COFF, or optional header.</div></li><li id="k-InvalidSection"><code><strong class="tok-constructor">InvalidSection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a></code><div class="doc-child-prose">Invalid section bounds or name in the named section.</div></li><li id="k-InvalidTable"><code><strong class="tok-constructor">InvalidTable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a></code><div class="doc-child-prose">Invalid symbol, string, import, or export table structure.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Export">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Export</strong></code><span class="doc-sig-links"><a href="#t-Export" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L583" title="View source at line 583">Source</a></span></div>
<div class="doc-body">

One named export entry from the PE Export Directory.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Export"><code><strong class="tok-constructor">Export</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a></code><div class="doc-child-prose">Construct a PeExport from exported name, ordinal, RVA, and optional forwarder string.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ExportDirectory">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ExportDirectory</strong></code><span class="doc-sig-links"><a href="#t-ExportDirectory" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L604" title="View source at line 604">Source</a></span></div>
<div class="doc-body">

Parsed PE Export Directory Table.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ExportDirectory"><code><strong class="tok-constructor">ExportDirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a></code><div class="doc-child-prose">Construct a PeExportDirectory from DLL name, ordinal base, function count, name count, and export entries.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-File">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code><span class="doc-sig-links"><a href="#t-File" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L629" title="View source at line 629">Source</a></span></div>
<div class="doc-body">

Parsed PE or COFF file holding headers, sections, symbols, string table, and raw bytes.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-File"><code><strong class="tok-constructor">File</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader" title="data/pe.OptionalHeader">OptionalHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a></code><div class="doc-child-prose">Construct a PeFile from file header, optional header, sections, symbols, string table, and backing bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FileHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FileHeader</strong></code><span class="doc-sig-links"><a href="#t-FileHeader" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L288" title="View source at line 288">Source</a></span></div>
<div class="doc-body">

COFF file header (20 bytes).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FileHeader"><code><strong class="tok-constructor">FileHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a></code><div class="doc-child-prose">Construct a PeFileHeader from machine, num sections, timestamp, symtab ptr, num symbols, optional header size, characteristics.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ImportDirectory">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ImportDirectory</strong></code><span class="doc-sig-links"><a href="#t-ImportDirectory" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L529" title="View source at line 529">Source</a></span></div>
<div class="doc-body">

Parsed entry from the PE Import Directory Table.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ImportDirectory"><code><strong class="tok-constructor">ImportDirectory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a></code><div class="doc-child-prose">Construct a PeImportDirectory from original first thunk, timestamp, forwarder chain, name RVA, first thunk, and resolved DLL name.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Machine">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Machine</strong></code><span class="doc-sig-links"><a href="#t-Machine" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L193" title="View source at line 193">Source</a></span></div>
<div class="doc-body">

COFF target machine architecture.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PeMachineUnknown"><code><strong class="tok-constructor">PeMachineUnknown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">Unknown or machine-independent (0x0).</div></li><li id="k-PeMachineI386"><code><strong class="tok-constructor">PeMachineI386</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">Intel 386 (0x14c).</div></li><li id="k-PeMachineAmd64"><code><strong class="tok-constructor">PeMachineAmd64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">AMD64 / x86-64 (0x8664).</div></li><li id="k-PeMachineArm"><code><strong class="tok-constructor">PeMachineArm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">ARM little-endian (0x1c0).</div></li><li id="k-PeMachineArmnt"><code><strong class="tok-constructor">PeMachineArmnt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">ARM Thumb-2 little-endian (0x1c4).</div></li><li id="k-PeMachineArm64"><code><strong class="tok-constructor">PeMachineArm64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">ARM64 / AArch64 (0xaa64).</div></li><li id="k-PeMachineRiscv32"><code><strong class="tok-constructor">PeMachineRiscv32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">RISC-V 32-bit (0x5032).</div></li><li id="k-PeMachineRiscv64"><code><strong class="tok-constructor">PeMachineRiscv64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">RISC-V 64-bit (0x5064).</div></li><li id="k-PeMachineOther"><code><strong class="tok-constructor">PeMachineOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><div class="doc-child-prose">Any other machine architecture code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OptionalHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptionalHeader</strong></code><span class="doc-sig-links"><a href="#t-OptionalHeader" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L354" title="View source at line 354">Source</a></span></div>
<div class="doc-body">

Optional header present in a PE image, or absent in a COFF object file.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OptNone"><code><strong class="tok-constructor">OptNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader" title="data/pe.OptionalHeader">OptionalHeader</a></code><div class="doc-child-prose">No optional header (SizeOfOptionalHeader == 0).</div></li><li id="k-Opt32"><code><strong class="tok-constructor">Opt32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader" title="data/pe.OptionalHeader">OptionalHeader</a></code><div class="doc-child-prose">32-bit PE32 optional header (magic 0x10b).</div></li><li id="k-Opt64"><code><strong class="tok-constructor">Opt64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader" title="data/pe.OptionalHeader">OptionalHeader</a></code><div class="doc-child-prose">64-bit PE32+ optional header (magic 0x20b).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OptionalHeader32">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptionalHeader32</strong></code><span class="doc-sig-links"><a href="#t-OptionalHeader32" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L344" title="View source at line 344">Source</a></span></div>
<div class="doc-body">

Parsed 32-bit PE32 optional header.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OptionalHeader32"><code><strong class="tok-constructor">OptionalHeader32</strong>: <span class="tok-constructor">PeOptStd</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">PeOptWin</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a></code><div class="doc-child-prose">Construct a PeOptionalHeader32 from standard fields, base of data, 32-bit image base, Windows fields, and data directories.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-OptionalHeader64">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">OptionalHeader64</strong></code><span class="doc-sig-links"><a href="#t-OptionalHeader64" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L349" title="View source at line 349">Source</a></span></div>
<div class="doc-body">

Parsed 64-bit PE32+ optional header.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-OptionalHeader64"><code><strong class="tok-constructor">OptionalHeader64</strong>: <span class="tok-constructor">PeOptStd</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <span class="tok-constructor">PeOptWin</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a></code><div class="doc-child-prose">Construct a PeOptionalHeader64 from standard fields, 64-bit image base, Windows fields, and data directories.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PeImportSymbol">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PeImportSymbol</strong></code><span class="doc-sig-links"><a href="#t-PeImportSymbol" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L558" title="View source at line 558">Source</a></span></div>
<div class="doc-body">

Structured imported function entry from a PE Import Lookup Table.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PeImportSymbol"><code><strong class="tok-constructor">PeImportSymbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a></code><div class="doc-child-prose">Construct a PeImportSymbol from DLL name, function name (empty if ordinal), hint, ordinal, and by-ordinal flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PeSymbol">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PeSymbol</strong></code><span class="doc-sig-links"><a href="#t-PeSymbol" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L504" title="View source at line 504">Source</a></span></div>
<div class="doc-body">

Parsed COFF symbol with auxiliary symbol records already skipped.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PeSymbol"><code><strong class="tok-constructor">PeSymbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a></code><div class="doc-child-prose">Construct a PeSymbol from name, value, signed section number, type, storage class.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Section">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Section</strong></code><span class="doc-sig-links"><a href="#t-Section" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L459" title="View source at line 459">Source</a></span></div>
<div class="doc-body">

Parsed PE/COFF section header with resolved section name.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Section"><code><strong class="tok-constructor">Section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a></code><div class="doc-child-prose">Construct a PeSection from name, virtual size, virtual address, raw size, raw offset, reloc ptr, line ptr, num relocs, num lines, characteristics.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Subsystem">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Subsystem</strong></code><span class="doc-sig-links"><a href="#t-Subsystem" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

Windows subsystem required to run a PE image.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PeSubsystemUnknown"><code><strong class="tok-constructor">PeSubsystemUnknown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><div class="doc-child-prose">Unknown subsystem (0).</div></li><li id="k-PeSubsystemNative"><code><strong class="tok-constructor">PeSubsystemNative</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><div class="doc-child-prose">Device drivers and native processes (1).</div></li><li id="k-PeSubsystemWindowsGui"><code><strong class="tok-constructor">PeSubsystemWindowsGui</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><div class="doc-child-prose">Graphical user interface subsystem (2).</div></li><li id="k-PeSubsystemWindowsCui"><code><strong class="tok-constructor">PeSubsystemWindowsCui</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><div class="doc-child-prose">Character-mode console subsystem (3).</div></li><li id="k-PeSubsystemPosixCui"><code><strong class="tok-constructor">PeSubsystemPosixCui</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><div class="doc-child-prose">POSIX character-mode subsystem (7).</div></li><li id="k-PeSubsystemEfiApplication"><code><strong class="tok-constructor">PeSubsystemEfiApplication</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><div class="doc-child-prose">EFI application (10).</div></li><li id="k-PeSubsystemOther"><code><strong class="tok-constructor">PeSubsystemOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><div class="doc-child-prose">Any other subsystem code.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-data-directory">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">data-directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a></code><span class="doc-sig-links"><a href="#v-data-directory" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1104" title="View source at line 1104">Source</a></span></div>
<div class="doc-body">

Return the DataDirectory entry at index (e.g. pe-dir-export or pe-dir-import), if present.

</div>
</article>

<article class="doc-entry" id="v-dd-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dd-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dd-size" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L330" title="View source at line 330">Source</a></span></div>
<div class="doc-body">

Byte size of the table.

</div>
</article>

<article class="doc-entry" id="v-dd-virtual-address">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dd-virtual-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dd-virtual-address" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L326" title="View source at line 326">Source</a></span></div>
<div class="doc-body">

Relative virtual address (RVA) of the table.

</div>
</article>

<article class="doc-entry" id="v-dir-basereloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-basereloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-basereloc" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Base relocation table data directory index (5).

</div>
</article>

<article class="doc-entry" id="v-dir-clr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-clr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-clr" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L141" title="View source at line 141">Source</a></span></div>
<div class="doc-body">

CLR runtime header data directory index (14).

</div>
</article>

<article class="doc-entry" id="v-dir-debug">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-debug</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-debug" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L129" title="View source at line 129">Source</a></span></div>
<div class="doc-body">

Debug data directory index (6).

</div>
</article>

<article class="doc-entry" id="v-dir-exception">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-exception</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-exception" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L117" title="View source at line 117">Source</a></span></div>
<div class="doc-body">

Exception table data directory index (3).

</div>
</article>

<article class="doc-entry" id="v-dir-export">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-export</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-export" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L105" title="View source at line 105">Source</a></span></div>
<div class="doc-body">

Export table data directory index (0).

</div>
</article>

<article class="doc-entry" id="v-dir-iat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-iat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-iat" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L137" title="View source at line 137">Source</a></span></div>
<div class="doc-body">

Import address table data directory index (12).

</div>
</article>

<article class="doc-entry" id="v-dir-import">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-import</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-import" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

Import table data directory index (1).

</div>
</article>

<article class="doc-entry" id="v-dir-resource">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-resource</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-resource" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L113" title="View source at line 113">Source</a></span></div>
<div class="doc-body">

Resource table data directory index (2).

</div>
</article>

<article class="doc-entry" id="v-dir-security">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-security</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-security" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L121" title="View source at line 121">Source</a></span></div>
<div class="doc-body">

Certificate/security table data directory index (4).

</div>
</article>

<article class="doc-entry" id="v-dir-tls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dir-tls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-dir-tls" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Thread-local storage data directory index (9).

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L82" title="View source at line 82">Source</a></span></div>
<div class="doc-body">

Render a human-readable diagnostic for a PE error.

</div>
</article>

<article class="doc-entry" id="v-expdir-base">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">expdir-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-expdir-base" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L613" title="View source at line 613">Source</a></span></div>
<div class="doc-body">

Starting ordinal number (Base).

</div>
</article>

<article class="doc-entry" id="v-expdir-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">expdir-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a></code><span class="doc-sig-links"><a href="#v-expdir-entries" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L625" title="View source at line 625">Source</a></span></div>
<div class="doc-body">

Named export entries in Export Name Pointer Table order.

</div>
</article>

<article class="doc-entry" id="v-expdir-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">expdir-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-expdir-name" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L609" title="View source at line 609">Source</a></span></div>
<div class="doc-body">

Internal DLL name stored in the export directory.

</div>
</article>

<article class="doc-entry" id="v-expdir-num-functions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">expdir-num-functions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-expdir-num-functions" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L617" title="View source at line 617">Source</a></span></div>
<div class="doc-body">

Total number of entries in the Export Address Table.

</div>
</article>

<article class="doc-entry" id="v-expdir-num-names">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">expdir-num-names</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-expdir-num-names" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L621" title="View source at line 621">Source</a></span></div>
<div class="doc-body">

Number of named exports in the Export Name Pointer Table.

</div>
</article>

<article class="doc-entry" id="v-export-forwarder">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">export-forwarder</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-export-forwarder" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L600" title="View source at line 600">Source</a></span></div>
<div class="doc-body">

Forwarder string when the export forwards to another DLL, or None.

</div>
</article>

<article class="doc-entry" id="v-export-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">export-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-export-name" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L588" title="View source at line 588">Source</a></span></div>
<div class="doc-body">

Exported symbol name.

</div>
</article>

<article class="doc-entry" id="v-export-ordinal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">export-ordinal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-export-ordinal" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L592" title="View source at line 592">Source</a></span></div>
<div class="doc-body">

Exported ordinal (ordinal base + unbiased ordinal).

</div>
</article>

<article class="doc-entry" id="v-export-rva">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">export-rva</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Export" title="data/pe.Export">Export</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-export-rva" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L596" title="View source at line 596">Source</a></span></div>
<div class="doc-body">

Relative virtual address of the exported function or data.

</div>
</article>

<article class="doc-entry" id="v-exports">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">exports</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ExportDirectory" title="data/pe.ExportDirectory">ExportDirectory</a>)</code><span class="doc-sig-links"><a href="#v-exports" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1332" title="View source at line 1332">Source</a></span></div>
<div class="doc-body">

Parse the PE Export Directory Table (IMAGE_DIRECTORY_ENTRY_EXPORT), or None when absent.

</div>
</article>

<article class="doc-entry" id="v-fh-characteristics">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fh-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-fh-characteristics" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Image characteristics bitmask.

</div>
</article>

<article class="doc-entry" id="v-fh-machine">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fh-machine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a></code><span class="doc-sig-links"><a href="#v-fh-machine" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L293" title="View source at line 293">Source</a></span></div>
<div class="doc-body">

Target machine architecture.

</div>
</article>

<article class="doc-entry" id="v-fh-num-sections">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fh-num-sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-fh-num-sections" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L297" title="View source at line 297">Source</a></span></div>
<div class="doc-body">

Number of section headers.

</div>
</article>

<article class="doc-entry" id="v-fh-num-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fh-num-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fh-num-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Number of entries in the COFF symbol table.

</div>
</article>

<article class="doc-entry" id="v-fh-optional-header-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fh-optional-header-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-fh-optional-header-size" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L313" title="View source at line 313">Source</a></span></div>
<div class="doc-body">

Byte size of the optional header (0 for COFF object files).

</div>
</article>

<article class="doc-entry" id="v-fh-symbol-table-ptr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fh-symbol-table-ptr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fh-symbol-table-ptr" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L305" title="View source at line 305">Source</a></span></div>
<div class="doc-body">

File offset of the COFF symbol table, or 0 if absent.

</div>
</article>

<article class="doc-entry" id="v-fh-timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fh-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fh-timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L301" title="View source at line 301">Source</a></span></div>
<div class="doc-body">

Low 32 bits of the file creation Unix timestamp.

</div>
</article>

<article class="doc-entry" id="v-file-dll">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-dll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-file-dll" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

File characteristic: image is a dynamic-link library (0x2000).

</div>
</article>

<article class="doc-entry" id="v-file-executable-image">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-executable-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-file-executable-image" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L149" title="View source at line 149">Source</a></span></div>
<div class="doc-body">

File characteristic: image is executable (0x0002).

</div>
</article>

<article class="doc-entry" id="v-file-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-FileHeader" title="data/pe.FileHeader">FileHeader</a></code><span class="doc-sig-links"><a href="#v-file-header" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L634" title="View source at line 634">Source</a></span></div>
<div class="doc-body">

COFF file header of a parsed PE binary.

</div>
</article>

<article class="doc-entry" id="v-file-large-address-aware">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-large-address-aware</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-file-large-address-aware" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L153" title="View source at line 153">Source</a></span></div>
<div class="doc-body">

File characteristic: application handles addresses above 2 GiB (0x0020).

</div>
</article>

<article class="doc-entry" id="v-file-machine32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-machine32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-file-machine32" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

File characteristic: 32-bit word architecture (0x0100).

</div>
</article>

<article class="doc-entry" id="v-file-relocs-stripped">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">file-relocs-stripped</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-file-relocs-stripped" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L145" title="View source at line 145">Source</a></span></div>
<div class="doc-body">

File characteristic: base relocations stripped (0x0001).

</div>
</article>

<article class="doc-entry" id="v-imp-dll">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imp-dll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-imp-dll" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L554" title="View source at line 554">Source</a></span></div>
<div class="doc-body">

Resolved imported DLL name.

</div>
</article>

<article class="doc-entry" id="v-imp-first-thunk">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imp-first-thunk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-imp-first-thunk" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L550" title="View source at line 550">Source</a></span></div>
<div class="doc-body">

RVA of the Import Address Table (FirstThunk).

</div>
</article>

<article class="doc-entry" id="v-imp-forwarder-chain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imp-forwarder-chain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-imp-forwarder-chain" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L542" title="View source at line 542">Source</a></span></div>
<div class="doc-body">

Index of first forwarder reference.

</div>
</article>

<article class="doc-entry" id="v-imp-name-rva">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imp-name-rva</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-imp-name-rva" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L546" title="View source at line 546">Source</a></span></div>
<div class="doc-body">

RVA of the imported DLL name string.

</div>
</article>

<article class="doc-entry" id="v-imp-orig-first-thunk">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imp-orig-first-thunk</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-imp-orig-first-thunk" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L534" title="View source at line 534">Source</a></span></div>
<div class="doc-body">

RVA of the Import Lookup Table (OriginalFirstThunk).

</div>
</article>

<article class="doc-entry" id="v-imp-timestamp">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imp-timestamp</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-imp-timestamp" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L538" title="View source at line 538">Source</a></span></div>
<div class="doc-body">

Binding timestamp.

</div>
</article>

<article class="doc-entry" id="v-import-directories">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">import-directories</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-ImportDirectory" title="data/pe.ImportDirectory">ImportDirectory</a>)</code><span class="doc-sig-links"><a href="#v-import-directories" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1187" title="View source at line 1187">Source</a></span></div>
<div class="doc-body">

Parse all entries in the PE Import Directory Table (IMAGE_DIRECTORY_ENTRY_IMPORT).

</div>
</article>

<article class="doc-entry" id="v-imported-libraries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-libraries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-imported-libraries" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1211" title="View source at line 1211">Source</a></span></div>
<div class="doc-body">

Return the names of all DLLs referenced in the PE Import Directory.

</div>
</article>

<article class="doc-entry" id="v-imported-symbol-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-symbol-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a>)</code><span class="doc-sig-links"><a href="#v-imported-symbol-entries" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1282" title="View source at line 1282">Source</a></span></div>
<div class="doc-body">

Return structured imported symbol entries across all imported DLLs (including ordinal imports).

</div>
</article>

<article class="doc-entry" id="v-imported-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">imported-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-imported-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1299" title="View source at line 1299">Source</a></span></div>
<div class="doc-body">

Return all named imported symbols formatted as "symbol:dll".

</div>
</article>

<article class="doc-entry" id="v-impsym-by-ordinal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">impsym-by-ordinal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-impsym-by-ordinal" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L579" title="View source at line 579">Source</a></span></div>
<div class="doc-body">

True when imported by ordinal rather than by name.

</div>
</article>

<article class="doc-entry" id="v-impsym-dll">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">impsym-dll</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-impsym-dll" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L563" title="View source at line 563">Source</a></span></div>
<div class="doc-body">

Name of the imported DLL.

</div>
</article>

<article class="doc-entry" id="v-impsym-hint">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">impsym-hint</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-impsym-hint" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L571" title="View source at line 571">Source</a></span></div>
<div class="doc-body">

Hint index into the DLL's export name pointer table (0 when imported by ordinal).

</div>
</article>

<article class="doc-entry" id="v-impsym-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">impsym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-impsym-name" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L567" title="View source at line 567">Source</a></span></div>
<div class="doc-body">

Imported function name, or empty string when imported by ordinal.

</div>
</article>

<article class="doc-entry" id="v-impsym-ordinal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">impsym-ordinal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeImportSymbol" title="data/pe.PeImportSymbol">PeImportSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-impsym-ordinal" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L575" title="View source at line 575">Source</a></span></div>
<div class="doc-body">

Imported ordinal number (0 when imported by name).

</div>
</article>

<article class="doc-entry" id="v-machine-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">machine-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Machine" title="data/pe.Machine">Machine</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-machine-code" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Numeric COFF machine code for a PeMachine.

</div>
</article>

<article class="doc-entry" id="v-magic-pe32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">magic-pe32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-magic-pe32" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Optional header magic for 32-bit PE32 images (0x10b).

</div>
</article>

<article class="doc-entry" id="v-magic-pe64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">magic-pe64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-magic-pe64" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L101" title="View source at line 101">Source</a></span></div>
<div class="doc-body">

Optional header magic for 64-bit PE32+ images (0x20b).

</div>
</article>

<article class="doc-entry" id="v-opt32-checksum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-checksum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-checksum" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L391" title="View source at line 391">Source</a></span></div>
<div class="doc-body">

Image checksum for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-data-directories">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-data-directories</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a></code><span class="doc-sig-links"><a href="#v-opt32-data-directories" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L407" title="View source at line 407">Source</a></span></div>
<div class="doc-body">

Parsed data directory entries for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-dll-characteristics">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-dll-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-opt32-dll-characteristics" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L399" title="View source at line 399">Source</a></span></div>
<div class="doc-body">

DLL characteristics bitmask for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-entry-point">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-entry-point</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-entry-point" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Entry point RVA for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-file-alignment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-file-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-file-alignment" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L379" title="View source at line 379">Source</a></span></div>
<div class="doc-body">

Section alignment in the file for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-image-base">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-image-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-image-base" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L371" title="View source at line 371">Source</a></span></div>
<div class="doc-body">

Preferred 32-bit image load address for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-opt32-magic" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Optional header magic for PE32 (0x10b).

</div>
</article>

<article class="doc-entry" id="v-opt32-num-rva-and-sizes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-num-rva-and-sizes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-num-rva-and-sizes" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L403" title="View source at line 403">Source</a></span></div>
<div class="doc-body">

Declared count of data directory entries for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-section-alignment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-section-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-section-alignment" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L375" title="View source at line 375">Source</a></span></div>
<div class="doc-body">

Section alignment in memory for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-size-of-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-size-of-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-size-of-headers" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L387" title="View source at line 387">Source</a></span></div>
<div class="doc-body">

Combined header size for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-size-of-image">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-size-of-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt32-size-of-image" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L383" title="View source at line 383">Source</a></span></div>
<div class="doc-body">

Total image size in memory for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt32-subsystem">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt32-subsystem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader32" title="data/pe.OptionalHeader32">OptionalHeader32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><span class="doc-sig-links"><a href="#v-opt32-subsystem" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L395" title="View source at line 395">Source</a></span></div>
<div class="doc-body">

Required subsystem for PE32.

</div>
</article>

<article class="doc-entry" id="v-opt64-checksum">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-checksum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt64-checksum" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L439" title="View source at line 439">Source</a></span></div>
<div class="doc-body">

Image checksum for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-data-directories">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-data-directories</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-DataDirectory" title="data/pe.DataDirectory">DataDirectory</a></code><span class="doc-sig-links"><a href="#v-opt64-data-directories" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L455" title="View source at line 455">Source</a></span></div>
<div class="doc-body">

Parsed data directory entries for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-dll-characteristics">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-dll-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-opt64-dll-characteristics" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L447" title="View source at line 447">Source</a></span></div>
<div class="doc-body">

DLL characteristics bitmask for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-entry-point">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-entry-point</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt64-entry-point" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L415" title="View source at line 415">Source</a></span></div>
<div class="doc-body">

Entry point RVA for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-file-alignment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-file-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt64-file-alignment" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L427" title="View source at line 427">Source</a></span></div>
<div class="doc-body">

Section alignment in the file for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-image-base">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-image-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-opt64-image-base" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L419" title="View source at line 419">Source</a></span></div>
<div class="doc-body">

Preferred 64-bit image load address for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-opt64-magic" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L411" title="View source at line 411">Source</a></span></div>
<div class="doc-body">

Optional header magic for PE32+ (0x20b).

</div>
</article>

<article class="doc-entry" id="v-opt64-num-rva-and-sizes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-num-rva-and-sizes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt64-num-rva-and-sizes" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L451" title="View source at line 451">Source</a></span></div>
<div class="doc-body">

Declared count of data directory entries for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-section-alignment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-section-alignment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt64-section-alignment" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L423" title="View source at line 423">Source</a></span></div>
<div class="doc-body">

Section alignment in memory for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-size-of-headers">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-size-of-headers</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt64-size-of-headers" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L435" title="View source at line 435">Source</a></span></div>
<div class="doc-body">

Combined header size for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-size-of-image">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-size-of-image</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-opt64-size-of-image" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L431" title="View source at line 431">Source</a></span></div>
<div class="doc-body">

Total image size in memory for PE32+.

</div>
</article>

<article class="doc-entry" id="v-opt64-subsystem">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">opt64-subsystem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader64" title="data/pe.OptionalHeader64">OptionalHeader64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a></code><span class="doc-sig-links"><a href="#v-opt64-subsystem" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L443" title="View source at line 443">Source</a></span></div>
<div class="doc-body">

Required subsystem for PE32+.

</div>
</article>

<article class="doc-entry" id="v-optional-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">optional-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-OptionalHeader" title="data/pe.OptionalHeader">OptionalHeader</a></code><span class="doc-sig-links"><a href="#v-optional-header" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L638" title="View source at line 638">Source</a></span></div>
<div class="doc-body">

Optional header of a parsed PE binary (PeOptNone for COFF object files).

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1037" title="View source at line 1037">Source</a></span></div>
<div class="doc-body">

Parse a PE32, PE32+, or COFF binary from raw bytes.

</div>
</article>

<article class="doc-entry" id="v-pe-section-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pe-section-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Error" title="data/pe.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-pe-section-data" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1096" title="View source at line 1096">Source</a></span></div>
<div class="doc-body">

Read the raw bytes of a PE section.

</div>
</article>

<article class="doc-entry" id="v-scn-cnt-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scn-cnt-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-scn-cnt-code" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Section characteristic: contains executable code (0x00000020).

</div>
</article>

<article class="doc-entry" id="v-scn-cnt-initialized-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scn-cnt-initialized-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-scn-cnt-initialized-data" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Section characteristic: contains initialized data (0x00000040).

</div>
</article>

<article class="doc-entry" id="v-scn-cnt-uninitialized-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scn-cnt-uninitialized-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-scn-cnt-uninitialized-data" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Section characteristic: contains uninitialized data (0x00000080).

</div>
</article>

<article class="doc-entry" id="v-scn-mem-discardable">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scn-mem-discardable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-scn-mem-discardable" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Section characteristic: section can be discarded (0x02000000).

</div>
</article>

<article class="doc-entry" id="v-scn-mem-execute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scn-mem-execute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-scn-mem-execute" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Section characteristic: section can be executed as code (0x20000000).

</div>
</article>

<article class="doc-entry" id="v-scn-mem-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scn-mem-read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-scn-mem-read" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Section characteristic: section can be read (0x40000000).

</div>
</article>

<article class="doc-entry" id="v-scn-mem-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scn-mem-write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-scn-mem-write" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

Section characteristic: section can be written (0x80000000).

</div>
</article>

<article class="doc-entry" id="v-sec-characteristics">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-characteristics</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-characteristics" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L500" title="View source at line 500">Source</a></span></div>
<div class="doc-body">

Section characteristics bitmask.

</div>
</article>

<article class="doc-entry" id="v-sec-line-ptr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-line-ptr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-line-ptr" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L488" title="View source at line 488">Source</a></span></div>
<div class="doc-body">

File offset of COFF line numbers.

</div>
</article>

<article class="doc-entry" id="v-sec-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-sec-name" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L464" title="View source at line 464">Source</a></span></div>
<div class="doc-body">

Resolved section name (including /offset COFF string table lookup).

</div>
</article>

<article class="doc-entry" id="v-sec-num-lines">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-num-lines</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-sec-num-lines" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L496" title="View source at line 496">Source</a></span></div>
<div class="doc-body">

Number of line number entries.

</div>
</article>

<article class="doc-entry" id="v-sec-num-relocs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-num-relocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-sec-num-relocs" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L492" title="View source at line 492">Source</a></span></div>
<div class="doc-body">

Number of relocation entries.

</div>
</article>

<article class="doc-entry" id="v-sec-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-offset" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

File byte offset of the section data (PointerToRawData).

</div>
</article>

<article class="doc-entry" id="v-sec-reloc-ptr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-reloc-ptr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-reloc-ptr" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L484" title="View source at line 484">Source</a></span></div>
<div class="doc-body">

File offset of relocation entries.

</div>
</article>

<article class="doc-entry" id="v-sec-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-size" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Size of the initialized section data on disk (SizeOfRawData).

</div>
</article>

<article class="doc-entry" id="v-sec-virtual-address">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-virtual-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-virtual-address" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Relative virtual address of the section.

</div>
</article>

<article class="doc-entry" id="v-sec-virtual-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-virtual-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-virtual-size" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L468" title="View source at line 468">Source</a></span></div>
<div class="doc-body">

Total size of the section when loaded into memory.

</div>
</article>

<article class="doc-entry" id="v-section">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a></code><span class="doc-sig-links"><a href="#v-section" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L1084" title="View source at line 1084">Source</a></span></div>
<div class="doc-body">

Find the first section with the given name.

</div>
</article>

<article class="doc-entry" id="v-sections">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Section" title="data/pe.Section">Section</a></code><span class="doc-sig-links"><a href="#v-sections" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L642" title="View source at line 642">Source</a></span></div>
<div class="doc-body">

Section headers of a parsed PE binary.

</div>
</article>

<article class="doc-entry" id="v-subsystem-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">subsystem-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-Subsystem" title="data/pe.Subsystem">Subsystem</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-subsystem-code" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Numeric subsystem code for a PeSubsystem.

</div>
</article>

<article class="doc-entry" id="v-sym-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-sym-name" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L509" title="View source at line 509">Source</a></span></div>
<div class="doc-body">

Resolved COFF symbol name.

</div>
</article>

<article class="doc-entry" id="v-sym-section-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-section-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I16">I16</a></code><span class="doc-sig-links"><a href="#v-sym-section-number" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L517" title="View source at line 517">Source</a></span></div>
<div class="doc-body">

Signed 1-based section number (0 = undefined, -1 = absolute, -2 = debug).

</div>
</article>

<article class="doc-entry" id="v-sym-storage-class">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-storage-class</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-sym-storage-class" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L525" title="View source at line 525">Source</a></span></div>
<div class="doc-body">

COFF symbol storage class byte.

</div>
</article>

<article class="doc-entry" id="v-sym-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-sym-type" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L521" title="View source at line 521">Source</a></span></div>
<div class="doc-body">

COFF symbol type word.

</div>
</article>

<article class="doc-entry" id="v-sym-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sym-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sym-value" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L513" title="View source at line 513">Source</a></span></div>
<div class="doc-body">

Symbol value.

</div>
</article>

<article class="doc-entry" id="v-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-File" title="data/pe.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/pe/#t-PeSymbol" title="data/pe.PeSymbol">PeSymbol</a></code><span class="doc-sig-links"><a href="#v-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/pe/source/#L646" title="View source at line 646">Source</a></span></div>
<div class="doc-body">

COFF symbols with auxiliary records omitted.

</div>
</article>
