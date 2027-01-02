# data/mach-o

Bounds-checked Mach-O 32/64 (little/big-endian) and Universal/Fat binary parser for load commands, segments, sections, symbols and dylibs.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/mach-o</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/mach-o/source/">View source</a><a href="/packages/search/?q=%2Bdata/mach-o">Search module</a><a href="/reference-sources/data/mach-o.cinch" download="mach-o.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/bytes](bytes.md), [data/list](list.md), [data/machine](machine.md), [data/nat](nat.md), [data/option](option.md), [data/result](result.md), [data/string](string.md), [text/binary](../text/binary.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure bounds-checked parser for Mach-O 32-bit, 64-bit, and universal (fat) binaries.
Supports little-endian and big-endian byte orders, file headers, load commands
(Segment, Segment64, Symtab, Dysymtab, Dylib, Dylinker, Uuid, Rpath), sections,
symbol tables, imported libraries and symbols, and multi-architecture fat archives.

</details>

<details class="doc-synopsis"><summary>Synopsis (116 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Cpu">Cpu</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cpu</strong></code></li><li><a class="syn-name" href="#t-Dylib">Dylib</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dylib</strong></code></li><li><a class="syn-name" href="#t-Dylinker">Dylinker</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dylinker</strong></code></li><li><a class="syn-name" href="#t-Dysymtab">Dysymtab</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dysymtab</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-FatArch">FatArch</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FatArch</strong></code></li><li><a class="syn-name" href="#t-FatFile">FatFile</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FatFile</strong></code></li><li><a class="syn-name" href="#t-File">File</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code></li><li><a class="syn-name" href="#t-Header">Header</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code></li><li><a class="syn-name" href="#t-LoadCmd">LoadCmd</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LoadCmd</strong></code></li><li><a class="syn-name" href="#t-MachOSymbol">MachOSymbol</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MachOSymbol</strong></code></li><li><a class="syn-name" href="#t-MachOType">MachOType</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MachOType</strong></code></li><li><a class="syn-name" href="#t-Section">Section</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Section</strong></code></li><li><a class="syn-name" href="#t-Segment">Segment</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Segment</strong></code></li><li><a class="syn-name" href="#t-Symtab">Symtab</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Symtab</strong></code></li><li><a class="syn-name" href="#v-dylib-cmd">dylib-cmd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dylib-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dylib-compat-version">dylib-compat-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dylib-compat-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dylib-current-version">dylib-current-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dylib-current-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dylib-name">dylib-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dylib-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-dylib-time">dylib-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dylib-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dylinker-cmd">dylinker-cmd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dylinker-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylinker" title="data/mach-o.Dylinker">Dylinker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dylinker-name">dylinker-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dylinker-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylinker" title="data/mach-o.Dylinker">Dylinker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-dysym-iextdefsym">dysym-iextdefsym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-iextdefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dysym-ilocalsym">dysym-ilocalsym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-ilocalsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dysym-indirectoff">dysym-indirectoff</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-indirectoff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dysym-iundefsym">dysym-iundefsym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-iundefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dysym-nextdefsym">dysym-nextdefsym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-nextdefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dysym-nindirectsyms">dysym-nindirectsyms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-nindirectsyms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dysym-nlocalsym">dysym-nlocalsym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-nlocalsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-dysym-nundefsym">dysym-nundefsym</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dysym-nundefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-fat-arch-align">fat-arch-align</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fat-arch-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-fat-arch-cpu">fat-arch-cpu</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fat-arch-cpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code></li><li><a class="syn-name" href="#v-fat-arch-file">fat-arch-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fat-arch-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a></code></li><li><a class="syn-name" href="#v-fat-arch-offset">fat-arch-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fat-arch-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-fat-arch-size">fat-arch-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fat-arch-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-fat-arch-subcpu">fat-arch-subcpu</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fat-arch-subcpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-dysymtab">lc-dysymtab</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-dysymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-id-dylib">lc-id-dylib</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-id-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-id-dylinker">lc-id-dylinker</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-id-dylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-load-dylib">lc-load-dylib</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-load-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-load-dylinker">lc-load-dylinker</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-load-dylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-load-weak-dylib">lc-load-weak-dylib</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-load-weak-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-reexport-dylib">lc-reexport-dylib</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-reexport-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-rpath">lc-rpath</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-rpath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-segment">lc-segment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-segment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-segment64">lc-segment64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-segment64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-symtab">lc-symtab</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-symtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-thread">lc-thread</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-thread</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-unix-thread">lc-unix-thread</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-unix-thread</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-lc-uuid">lc-uuid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lc-uuid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-byte-order">macho-byte-order</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-byte-order</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a></code></li><li><a class="syn-name" href="#v-macho-cmdsz">macho-cmdsz</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-cmdsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-cpu">macho-cpu</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-cpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code></li><li><a class="syn-name" href="#v-macho-cpu-code">macho-cpu-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-cpu-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-dylibs">macho-dylibs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-dylibs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a></code></li><li><a class="syn-name" href="#v-macho-dylinker">macho-dylinker</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-dylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-macho-dysymtab">macho-dysymtab</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-dysymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a></code></li><li><a class="syn-name" href="#v-macho-error-message">macho-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-macho-fat-arches">macho-fat-arches</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-fat-arches</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatFile" title="data/mach-o.FatFile">FatFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a></code></li><li><a class="syn-name" href="#v-macho-fat-magic">macho-fat-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-fat-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatFile" title="data/mach-o.FatFile">FatFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-file-type">macho-file-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-file-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a></code></li><li><a class="syn-name" href="#v-macho-flags">macho-flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-header">macho-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a></code></li><li><a class="syn-name" href="#v-macho-imported-libraries">macho-imported-libraries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-imported-libraries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-macho-imported-symbols">macho-imported-symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-imported-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-macho-is64">macho-is64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-is64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-macho-loads">macho-loads</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-loads</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code></li><li><a class="syn-name" href="#v-macho-magic">macho-magic</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-magic-fat">macho-magic-fat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-magic-fat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-magic32">macho-magic32</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-magic32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-magic64">macho-magic64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-magic64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-ncmd">macho-ncmd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-ncmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-parse">macho-parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a></code></li><li><a class="syn-name" href="#v-macho-parse-fat">macho-parse-fat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-parse-fat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatFile" title="data/mach-o.FatFile">FatFile</a></code></li><li><a class="syn-name" href="#v-macho-rpaths">macho-rpaths</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-rpaths</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-macho-section">macho-section</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a></code></li><li><a class="syn-name" href="#v-macho-section-data">macho-section-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-section-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-macho-sections">macho-sections</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a></code></li><li><a class="syn-name" href="#v-macho-segment">macho-segment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-segment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a></code></li><li><a class="syn-name" href="#v-macho-segment-data">macho-segment-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-segment-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-macho-segments">macho-segments</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-segments</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a></code></li><li><a class="syn-name" href="#v-macho-subcpu">macho-subcpu</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-subcpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-symbols">macho-symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a></code></li><li><a class="syn-name" href="#v-macho-symtab">macho-symtab</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-symtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a></code></li><li><a class="syn-name" href="#v-macho-type-code">macho-type-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-macho-uuid">macho-uuid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-uuid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-msym-desc">msym-desc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msym-desc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-msym-name">msym-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-msym-sect">msym-sect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msym-sect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-msym-type">msym-type</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msym-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-msym-value">msym-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">msym-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sec-addr">sec-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-sec-align">sec-align</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-flags">sec-flags</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-name">sec-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-sec-nreloc">sec-nreloc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-nreloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-offset">sec-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-reloff">sec-reloff</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-reloff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sec-seg">sec-seg</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-seg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-sec-size">sec-size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sec-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-seg-addr">seg-addr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-seg-cmd">seg-cmd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-seg-filesz">seg-filesz</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-filesz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-seg-flag">seg-flag</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-flag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-seg-len">seg-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-seg-maxprot">seg-maxprot</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-maxprot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-seg-memsz">seg-memsz</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-memsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-seg-name">seg-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-seg-nsect">seg-nsect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-nsect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-seg-offset">seg-offset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-seg-prot">seg-prot</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seg-prot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-symtab-nsyms">symtab-nsyms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symtab-nsyms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-symtab-stroff">symtab-stroff</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symtab-stroff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-symtab-strsize">symtab-strsize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symtab-strsize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-symtab-symoff">symtab-symoff</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symtab-symoff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-symtab-syms">symtab-syms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symtab-syms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Cpu">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cpu</strong></code><span class="doc-sig-links"><a href="#t-Cpu" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L158" title="View source at line 158">Source</a></span></div>
<div class="doc-body">

Mach-O target CPU architecture.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Cpu386"><code><strong class="tok-constructor">Cpu386</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><div class="doc-child-prose">Intel x86 32-bit (7).</div></li><li id="k-CpuAmd64"><code><strong class="tok-constructor">CpuAmd64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><div class="doc-child-prose">AMD64 / x86-64 (0x01000007).</div></li><li id="k-CpuArm"><code><strong class="tok-constructor">CpuArm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><div class="doc-child-prose">ARM 32-bit (12).</div></li><li id="k-CpuArm64"><code><strong class="tok-constructor">CpuArm64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><div class="doc-child-prose">ARM 64-bit / AArch64 (0x0100000c).</div></li><li id="k-CpuPpc"><code><strong class="tok-constructor">CpuPpc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><div class="doc-child-prose">PowerPC 32-bit (18).</div></li><li id="k-CpuPpc64"><code><strong class="tok-constructor">CpuPpc64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><div class="doc-child-prose">PowerPC 64-bit (0x01000012).</div></li><li id="k-CpuOther"><code><strong class="tok-constructor">CpuOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><div class="doc-child-prose">Any other CPU architecture code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Dylib">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dylib</strong></code><span class="doc-sig-links"><a href="#t-Dylib" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L450" title="View source at line 450">Source</a></span></div>
<div class="doc-body">

Parsed dynamic library load command (LC_LOAD_DYLIB, LC_ID_DYLIB, etc.).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Dylib"><code><strong class="tok-constructor">Dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a></code><div class="doc-child-prose">Construct a MachODylib from cmd code, library path, timestamp, current version, compat version.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Dylinker">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dylinker</strong></code><span class="doc-sig-links"><a href="#t-Dylinker" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L475" title="View source at line 475">Source</a></span></div>
<div class="doc-body">

Parsed LC_LOAD_DYLINKER or LC_ID_DYLINKER command.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Dylinker"><code><strong class="tok-constructor">Dylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylinker" title="data/mach-o.Dylinker">Dylinker</a></code><div class="doc-child-prose">Construct a MachODylinker from cmd code and dynamic linker path.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Dysymtab">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Dysymtab</strong></code><span class="doc-sig-links"><a href="#t-Dysymtab" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L413" title="View source at line 413">Source</a></span></div>
<div class="doc-body">

Parsed LC_DYSYMTAB dynamic symbol table index ranges.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Dysymtab"><code><strong class="tok-constructor">Dysymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a></code><div class="doc-child-prose">Construct a MachODysymtab from local/extdef/undef/indirect index and count pairs.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L58" title="View source at line 58">Source</a></span></div>
<div class="doc-body">

Named errors reported when parsing or inspecting a Mach-O or fat binary.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a></code><div class="doc-child-prose">Input ended before a required field or table at the given byte offset.</div></li><li id="k-BadMagic"><code><strong class="tok-constructor">BadMagic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a></code><div class="doc-child-prose">First four bytes do not match any valid 32-bit or 64-bit Mach-O magic.</div></li><li id="k-NotFat"><code><strong class="tok-constructor">NotFat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a></code><div class="doc-child-prose">First four bytes do not match the universal fat binary magic (0xcafebabe).</div></li><li id="k-InvalidCommand"><code><strong class="tok-constructor">InvalidCommand</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a></code><div class="doc-child-prose">Malformed or out-of-bounds load command at the given index.</div></li><li id="k-InvalidSection"><code><strong class="tok-constructor">InvalidSection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a></code><div class="doc-child-prose">Invalid section offset or size for the named section.</div></li><li id="k-InvalidFatArch"><code><strong class="tok-constructor">InvalidFatArch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a></code><div class="doc-child-prose">Invalid or overlapping fat architecture entry at the given index.</div></li><li id="k-NoSymtab"><code><strong class="tok-constructor">NoSymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a></code><div class="doc-child-prose">Symbol table or dynamic symbol table is absent.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FatArch">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FatArch</strong></code><span class="doc-sig-links"><a href="#t-FatArch" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L536" title="View source at line 536">Source</a></span></div>
<div class="doc-body">

One architecture slice inside a universal (fat) Mach-O archive.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FatArch"><code><strong class="tok-constructor">FatArch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a></code><div class="doc-child-prose">Construct a MachOFatArch from cpu, subcpu, offset, size, align, and parsed MachOFile.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FatFile">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FatFile</strong></code><span class="doc-sig-links"><a href="#t-FatFile" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L565" title="View source at line 565">Source</a></span></div>
<div class="doc-body">

Parsed universal (fat) Mach-O archive containing one or more architectures.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FatFile"><code><strong class="tok-constructor">FatFile</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatFile" title="data/mach-o.FatFile">FatFile</a></code><div class="doc-child-prose">Construct a MachOFatFile from its magic word and list of architecture slices.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-File">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">File</strong></code><span class="doc-sig-links"><a href="#t-File" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L507" title="View source at line 507">Source</a></span></div>
<div class="doc-body">

Parsed single-architecture Mach-O binary.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-File"><code><strong class="tok-constructor">File</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a></code><div class="doc-child-prose">Construct a MachOFile from header, loads, segments, sections, symtab, dysymtab, and backing bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Header">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code><span class="doc-sig-links"><a href="#t-Header" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L232" title="View source at line 232">Source</a></span></div>
<div class="doc-body">

Parsed Mach-O file header normalized across 32-bit and 64-bit formats.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Header"><code><strong class="tok-constructor">Header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a></code><div class="doc-child-prose">Construct a MachOHeader from magic, byte order, is64, cpu, subcpu, file type, ncmd, cmdsz, flags.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-LoadCmd">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">LoadCmd</strong></code><span class="doc-sig-links"><a href="#t-LoadCmd" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L488" title="View source at line 488">Source</a></span></div>
<div class="doc-body">

Decoded Mach-O load command.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-LoadSegment"><code><strong class="tok-constructor">LoadSegment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">LCSEGMENT or LCSEGMENT64 command.</div></li><li id="k-LoadSymtab"><code><strong class="tok-constructor">LoadSymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">LCSYMTAB command.</div></li><li id="k-LoadDysymtab"><code><strong class="tok-constructor">LoadDysymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">LCDYSYMTAB command.</div></li><li id="k-LoadDylib"><code><strong class="tok-constructor">LoadDylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">Dynamic library command (LCLOADDYLIB, LCIDDYLIB, weak/reexport).</div></li><li id="k-LoadDylinker"><code><strong class="tok-constructor">LoadDylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylinker" title="data/mach-o.Dylinker">Dylinker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">Dynamic linker command (LCLOADDYLINKER, LCIDDYLINKER).</div></li><li id="k-LoadUuid"><code><strong class="tok-constructor">LoadUuid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">LCUUID command carrying the 16-byte binary UUID.</div></li><li id="k-LoadRpath"><code><strong class="tok-constructor">LoadRpath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">LCRPATH command carrying one runtime search path.</div></li><li id="k-LoadRaw"><code><strong class="tok-constructor">LoadRaw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><div class="doc-child-prose">Uninterpreted load command carrying its command code and raw bytes.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MachOSymbol">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MachOSymbol</strong></code><span class="doc-sig-links"><a href="#t-MachOSymbol" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L363" title="View source at line 363">Source</a></span></div>
<div class="doc-body">

Parsed Mach-O nlist / nlist_64 symbol entry.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MachOSymbol"><code><strong class="tok-constructor">MachOSymbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a></code><div class="doc-child-prose">Construct a MachOSymbol from name, ntype, nsect, ndesc, nvalue.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MachOType">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MachOType</strong></code><span class="doc-sig-links"><a href="#t-MachOType" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Mach-O object file type.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MachOTypeObj"><code><strong class="tok-constructor">MachOTypeObj</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a></code><div class="doc-child-prose">Relocatable object file (MHOBJECT = 1).</div></li><li id="k-MachOTypeExec"><code><strong class="tok-constructor">MachOTypeExec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a></code><div class="doc-child-prose">Demand paged executable file (MHEXECUTE = 2).</div></li><li id="k-MachOTypeDylib"><code><strong class="tok-constructor">MachOTypeDylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a></code><div class="doc-child-prose">Dynamically bound shared library (MHDYLIB = 6).</div></li><li id="k-MachOTypeBundle"><code><strong class="tok-constructor">MachOTypeBundle</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a></code><div class="doc-child-prose">Dynamically bound bundle file (MHBUNDLE = 8).</div></li><li id="k-MachOTypeOther"><code><strong class="tok-constructor">MachOTypeOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a></code><div class="doc-child-prose">Any other Mach-O file type code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Section">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Section</strong></code><span class="doc-sig-links"><a href="#t-Section" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L322" title="View source at line 322">Source</a></span></div>
<div class="doc-body">

Parsed Mach-O section header normalized across 32-bit and 64-bit segments.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Section"><code><strong class="tok-constructor">Section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a></code><div class="doc-child-prose">Construct a MachOSection from name, seg, addr, size, offset, align, reloff, nreloc, flags.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Segment">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Segment</strong></code><span class="doc-sig-links"><a href="#t-Segment" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L273" title="View source at line 273">Source</a></span></div>
<div class="doc-body">

Parsed LC_SEGMENT or LC_SEGMENT_64 header normalized to 64-bit fields.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Segment"><code><strong class="tok-constructor">Segment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a></code><div class="doc-child-prose">Construct a MachOSegment from cmd, len, name, addr, memsz, offset, filesz, maxprot, prot, nsect, flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Symtab">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Symtab</strong></code><span class="doc-sig-links"><a href="#t-Symtab" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L388" title="View source at line 388">Source</a></span></div>
<div class="doc-body">

Parsed LC_SYMTAB command with decoded symbols.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Symtab"><code><strong class="tok-constructor">Symtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a></code><div class="doc-child-prose">Construct a MachOSymtab from symoff, nsyms, stroff, strsize, and symbol list.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-dylib-cmd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dylib-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dylib-cmd" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L455" title="View source at line 455">Source</a></span></div>
<div class="doc-body">

Load command type code.

</div>
</article>

<article class="doc-entry" id="v-dylib-compat-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dylib-compat-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dylib-compat-version" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L471" title="View source at line 471">Source</a></span></div>
<div class="doc-body">

Compatibility version packed as major.minor.patch.

</div>
</article>

<article class="doc-entry" id="v-dylib-current-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dylib-current-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dylib-current-version" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L467" title="View source at line 467">Source</a></span></div>
<div class="doc-body">

Current library version packed as major.minor.patch.

</div>
</article>

<article class="doc-entry" id="v-dylib-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dylib-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-dylib-name" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L459" title="View source at line 459">Source</a></span></div>
<div class="doc-body">

Library path name.

</div>
</article>

<article class="doc-entry" id="v-dylib-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dylib-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dylib-time" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L463" title="View source at line 463">Source</a></span></div>
<div class="doc-body">

Build timestamp.

</div>
</article>

<article class="doc-entry" id="v-dylinker-cmd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dylinker-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylinker" title="data/mach-o.Dylinker">Dylinker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dylinker-cmd" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L480" title="View source at line 480">Source</a></span></div>
<div class="doc-body">

Load command type code.

</div>
</article>

<article class="doc-entry" id="v-dylinker-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dylinker-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylinker" title="data/mach-o.Dylinker">Dylinker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-dylinker-name" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L484" title="View source at line 484">Source</a></span></div>
<div class="doc-body">

Dynamic linker path name.

</div>
</article>

<article class="doc-entry" id="v-dysym-iextdefsym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-iextdefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-iextdefsym" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L426" title="View source at line 426">Source</a></span></div>
<div class="doc-body">

Start index of externally defined symbols.

</div>
</article>

<article class="doc-entry" id="v-dysym-ilocalsym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-ilocalsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-ilocalsym" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L418" title="View source at line 418">Source</a></span></div>
<div class="doc-body">

Start index of local symbols.

</div>
</article>

<article class="doc-entry" id="v-dysym-indirectoff">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-indirectoff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-indirectoff" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L442" title="View source at line 442">Source</a></span></div>
<div class="doc-body">

File offset of indirect symbol table.

</div>
</article>

<article class="doc-entry" id="v-dysym-iundefsym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-iundefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-iundefsym" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L434" title="View source at line 434">Source</a></span></div>
<div class="doc-body">

Start index of undefined symbols.

</div>
</article>

<article class="doc-entry" id="v-dysym-nextdefsym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-nextdefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-nextdefsym" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L430" title="View source at line 430">Source</a></span></div>
<div class="doc-body">

Number of externally defined symbols.

</div>
</article>

<article class="doc-entry" id="v-dysym-nindirectsyms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-nindirectsyms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-nindirectsyms" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

Number of indirect symbol table entries.

</div>
</article>

<article class="doc-entry" id="v-dysym-nlocalsym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-nlocalsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-nlocalsym" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L422" title="View source at line 422">Source</a></span></div>
<div class="doc-body">

Number of local symbols.

</div>
</article>

<article class="doc-entry" id="v-dysym-nundefsym">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dysym-nundefsym</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-dysym-nundefsym" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L438" title="View source at line 438">Source</a></span></div>
<div class="doc-body">

Number of undefined symbols.

</div>
</article>

<article class="doc-entry" id="v-fat-arch-align">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fat-arch-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fat-arch-align" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L557" title="View source at line 557">Source</a></span></div>
<div class="doc-body">

Alignment power of two of the slice.

</div>
</article>

<article class="doc-entry" id="v-fat-arch-cpu">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fat-arch-cpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><span class="doc-sig-links"><a href="#v-fat-arch-cpu" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L541" title="View source at line 541">Source</a></span></div>
<div class="doc-body">

Architecture CPU type.

</div>
</article>

<article class="doc-entry" id="v-fat-arch-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fat-arch-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a></code><span class="doc-sig-links"><a href="#v-fat-arch-file" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L561" title="View source at line 561">Source</a></span></div>
<div class="doc-body">

Parsed Mach-O binary for this architecture slice.

</div>
</article>

<article class="doc-entry" id="v-fat-arch-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fat-arch-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fat-arch-offset" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L549" title="View source at line 549">Source</a></span></div>
<div class="doc-body">

Byte offset of the slice in the fat archive.

</div>
</article>

<article class="doc-entry" id="v-fat-arch-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fat-arch-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fat-arch-size" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L553" title="View source at line 553">Source</a></span></div>
<div class="doc-body">

Byte size of the slice in the fat archive.

</div>
</article>

<article class="doc-entry" id="v-fat-arch-subcpu">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fat-arch-subcpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-fat-arch-subcpu" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L545" title="View source at line 545">Source</a></span></div>
<div class="doc-body">

Architecture CPU subtype.

</div>
</article>

<article class="doc-entry" id="v-lc-dysymtab">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-dysymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-dysymtab" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L118" title="View source at line 118">Source</a></span></div>
<div class="doc-body">

LC_DYSYMTAB load command code (0xb).

</div>
</article>

<article class="doc-entry" id="v-lc-id-dylib">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-id-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-id-dylib" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L126" title="View source at line 126">Source</a></span></div>
<div class="doc-body">

LC_ID_DYLIB load command code (0xd).

</div>
</article>

<article class="doc-entry" id="v-lc-id-dylinker">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-id-dylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-id-dylinker" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

LC_ID_DYLINKER load command code (0xf).

</div>
</article>

<article class="doc-entry" id="v-lc-load-dylib">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-load-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-load-dylib" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L122" title="View source at line 122">Source</a></span></div>
<div class="doc-body">

LC_LOAD_DYLIB load command code (0xc).

</div>
</article>

<article class="doc-entry" id="v-lc-load-dylinker">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-load-dylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-load-dylinker" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L130" title="View source at line 130">Source</a></span></div>
<div class="doc-body">

LC_LOAD_DYLINKER load command code (0xe).

</div>
</article>

<article class="doc-entry" id="v-lc-load-weak-dylib">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-load-weak-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-load-weak-dylib" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L146" title="View source at line 146">Source</a></span></div>
<div class="doc-body">

LC_LOAD_WEAK_DYLIB load command code (0x80000018).

</div>
</article>

<article class="doc-entry" id="v-lc-reexport-dylib">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-reexport-dylib</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-reexport-dylib" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L154" title="View source at line 154">Source</a></span></div>
<div class="doc-body">

LC_REEXPORT_DYLIB load command code (0x8000001f).

</div>
</article>

<article class="doc-entry" id="v-lc-rpath">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-rpath</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-rpath" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L150" title="View source at line 150">Source</a></span></div>
<div class="doc-body">

LC_RPATH load command code (0x8000001c).

</div>
</article>

<article class="doc-entry" id="v-lc-segment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-segment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-segment" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L102" title="View source at line 102">Source</a></span></div>
<div class="doc-body">

LC_SEGMENT load command code (0x1).

</div>
</article>

<article class="doc-entry" id="v-lc-segment64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-segment64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-segment64" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L138" title="View source at line 138">Source</a></span></div>
<div class="doc-body">

LC_SEGMENT_64 load command code (0x19).

</div>
</article>

<article class="doc-entry" id="v-lc-symtab">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-symtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-symtab" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L106" title="View source at line 106">Source</a></span></div>
<div class="doc-body">

LC_SYMTAB load command code (0x2).

</div>
</article>

<article class="doc-entry" id="v-lc-thread">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-thread</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-thread" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L110" title="View source at line 110">Source</a></span></div>
<div class="doc-body">

LC_THREAD load command code (0x4).

</div>
</article>

<article class="doc-entry" id="v-lc-unix-thread">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-unix-thread</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-unix-thread" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L114" title="View source at line 114">Source</a></span></div>
<div class="doc-body">

LC_UNIXTHREAD load command code (0x5).

</div>
</article>

<article class="doc-entry" id="v-lc-uuid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lc-uuid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-lc-uuid" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L142" title="View source at line 142">Source</a></span></div>
<div class="doc-body">

LC_UUID load command code (0x1b).

</div>
</article>

<article class="doc-entry" id="v-macho-byte-order">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-byte-order</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/binary/#t-ByteOrder" title="text/binary.ByteOrder">ByteOrder</a></code><span class="doc-sig-links"><a href="#v-macho-byte-order" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L241" title="View source at line 241">Source</a></span></div>
<div class="doc-body">

Byte order used by this Mach-O binary.

</div>
</article>

<article class="doc-entry" id="v-macho-cmdsz">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-cmdsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-cmdsz" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L265" title="View source at line 265">Source</a></span></div>
<div class="doc-body">

Total byte size of all load commands.

</div>
</article>

<article class="doc-entry" id="v-macho-cpu">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-cpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a></code><span class="doc-sig-links"><a href="#v-macho-cpu" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

Target CPU architecture.

</div>
</article>

<article class="doc-entry" id="v-macho-cpu-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-cpu-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Cpu" title="data/mach-o.Cpu">Cpu</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-cpu-code" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L186" title="View source at line 186">Source</a></span></div>
<div class="doc-body">

Numeric CPU type code for a MachOCpu.

</div>
</article>

<article class="doc-entry" id="v-macho-dylibs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-dylibs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dylib" title="data/mach-o.Dylib">Dylib</a></code><span class="doc-sig-links"><a href="#v-macho-dylibs" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1161" title="View source at line 1161">Source</a></span></div>
<div class="doc-body">

Return all dynamic library load commands (LC_LOAD_DYLIB, LC_ID_DYLIB, weak, reexport).

</div>
</article>

<article class="doc-entry" id="v-macho-dylinker">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-dylinker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-macho-dylinker" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1230" title="View source at line 1230">Source</a></span></div>
<div class="doc-body">

Return the dynamic linker path from LC_LOAD_DYLINKER or LC_ID_DYLINKER, if present.

</div>
</article>

<article class="doc-entry" id="v-macho-dysymtab">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-dysymtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Dysymtab" title="data/mach-o.Dysymtab">Dysymtab</a></code><span class="doc-sig-links"><a href="#v-macho-dysymtab" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L532" title="View source at line 532">Source</a></span></div>
<div class="doc-body">

Parsed LC_DYSYMTAB, if present.

</div>
</article>

<article class="doc-entry" id="v-macho-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-macho-error-message" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

Render a human-readable diagnostic for a Mach-O error.

</div>
</article>

<article class="doc-entry" id="v-macho-fat-arches">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-fat-arches</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatFile" title="data/mach-o.FatFile">FatFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatArch" title="data/mach-o.FatArch">FatArch</a></code><span class="doc-sig-links"><a href="#v-macho-fat-arches" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L574" title="View source at line 574">Source</a></span></div>
<div class="doc-body">

Architecture slices contained in the fat archive.

</div>
</article>

<article class="doc-entry" id="v-macho-fat-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-fat-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatFile" title="data/mach-o.FatFile">FatFile</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-fat-magic" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L570" title="View source at line 570">Source</a></span></div>
<div class="doc-body">

Magic word of the fat archive (macho-magic-fat).

</div>
</article>

<article class="doc-entry" id="v-macho-file-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-file-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a></code><span class="doc-sig-links"><a href="#v-macho-file-type" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L257" title="View source at line 257">Source</a></span></div>
<div class="doc-body">

Mach-O file type.

</div>
</article>

<article class="doc-entry" id="v-macho-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-flags" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L269" title="View source at line 269">Source</a></span></div>
<div class="doc-body">

Header flags bitmask.

</div>
</article>

<article class="doc-entry" id="v-macho-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a></code><span class="doc-sig-links"><a href="#v-macho-header" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L512" title="View source at line 512">Source</a></span></div>
<div class="doc-body">

File header of a parsed Mach-O binary.

</div>
</article>

<article class="doc-entry" id="v-macho-imported-libraries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-imported-libraries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-macho-imported-libraries" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1175" title="View source at line 1175">Source</a></span></div>
<div class="doc-body">

Return the paths of all libraries referenced by LC_LOAD_DYLIB commands.

</div>
</article>

<article class="doc-entry" id="v-macho-imported-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-imported-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-macho-imported-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1185" title="View source at line 1185">Source</a></span></div>
<div class="doc-body">

Return the names of all undefined symbols referenced by LC_DYSYMTAB.

</div>
</article>

<article class="doc-entry" id="v-macho-is64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-is64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-macho-is64" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L245" title="View source at line 245">Source</a></span></div>
<div class="doc-body">

True for 64-bit Mach-O files, False for 32-bit.

</div>
</article>

<article class="doc-entry" id="v-macho-loads">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-loads</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-LoadCmd" title="data/mach-o.LoadCmd">LoadCmd</a></code><span class="doc-sig-links"><a href="#v-macho-loads" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L516" title="View source at line 516">Source</a></span></div>
<div class="doc-body">

All load commands in file order.

</div>
</article>

<article class="doc-entry" id="v-macho-magic">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-magic</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-magic" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L237" title="View source at line 237">Source</a></span></div>
<div class="doc-body">

Normalized magic number (macho-magic32 or macho-magic64).

</div>
</article>

<article class="doc-entry" id="v-macho-magic-fat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-magic-fat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-magic-fat" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Universal (fat) Mach-O magic number (0xcafebabe).

</div>
</article>

<article class="doc-entry" id="v-macho-magic32">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-magic32</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-magic32" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

32-bit Mach-O magic number (0xfeedface).

</div>
</article>

<article class="doc-entry" id="v-macho-magic64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-magic64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-magic64" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L94" title="View source at line 94">Source</a></span></div>
<div class="doc-body">

64-bit Mach-O magic number (0xfeedfacf).

</div>
</article>

<article class="doc-entry" id="v-macho-ncmd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-ncmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-ncmd" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L261" title="View source at line 261">Source</a></span></div>
<div class="doc-body">

Number of load commands.

</div>
</article>

<article class="doc-entry" id="v-macho-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a></code><span class="doc-sig-links"><a href="#v-macho-parse" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1061" title="View source at line 1061">Source</a></span></div>
<div class="doc-body">

Parse a single-architecture 32-bit or 64-bit Mach-O binary from raw bytes.

</div>
</article>

<article class="doc-entry" id="v-macho-parse-fat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-parse-fat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-FatFile" title="data/mach-o.FatFile">FatFile</a></code><span class="doc-sig-links"><a href="#v-macho-parse-fat" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1278" title="View source at line 1278">Source</a></span></div>
<div class="doc-body">

Parse a universal (fat) Mach-O binary from raw bytes.

</div>
</article>

<article class="doc-entry" id="v-macho-rpaths">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-rpaths</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-macho-rpaths" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1206" title="View source at line 1206">Source</a></span></div>
<div class="doc-body">

Return all runtime library search paths from LC_RPATH load commands.

</div>
</article>

<article class="doc-entry" id="v-macho-section">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-section</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a></code><span class="doc-sig-links"><a href="#v-macho-section" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1114" title="View source at line 1114">Source</a></span></div>
<div class="doc-body">

Find the first section with the given name.

</div>
</article>

<article class="doc-entry" id="v-macho-section-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-section-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-macho-section-data" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1126" title="View source at line 1126">Source</a></span></div>
<div class="doc-body">

Read the raw bytes of a Mach-O section.

</div>
</article>

<article class="doc-entry" id="v-macho-sections">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-sections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a></code><span class="doc-sig-links"><a href="#v-macho-sections" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L524" title="View source at line 524">Source</a></span></div>
<div class="doc-body">

All parsed sections across all segments in file order.

</div>
</article>

<article class="doc-entry" id="v-macho-segment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-segment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a></code><span class="doc-sig-links"><a href="#v-macho-segment" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1102" title="View source at line 1102">Source</a></span></div>
<div class="doc-body">

Find the first segment with the given name.

</div>
</article>

<article class="doc-entry" id="v-macho-segment-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-segment-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-macho-segment-data" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1135" title="View source at line 1135">Source</a></span></div>
<div class="doc-body">

Read the file-backed bytes of a Mach-O segment.

</div>
</article>

<article class="doc-entry" id="v-macho-segments">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-segments</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a></code><span class="doc-sig-links"><a href="#v-macho-segments" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L520" title="View source at line 520">Source</a></span></div>
<div class="doc-body">

All parsed segments in file order.

</div>
</article>

<article class="doc-entry" id="v-macho-subcpu">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-subcpu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Header" title="data/mach-o.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-subcpu" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L253" title="View source at line 253">Source</a></span></div>
<div class="doc-body">

Target CPU subtype.

</div>
</article>

<article class="doc-entry" id="v-macho-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a></code><span class="doc-sig-links"><a href="#v-macho-symbols" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1147" title="View source at line 1147">Source</a></span></div>
<div class="doc-body">

Return all symbols from LC_SYMTAB, or Nil when no symbol table is present.

</div>
</article>

<article class="doc-entry" id="v-macho-symtab">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-symtab</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a></code><span class="doc-sig-links"><a href="#v-macho-symtab" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L528" title="View source at line 528">Source</a></span></div>
<div class="doc-body">

Parsed LC_SYMTAB, if present.

</div>
</article>

<article class="doc-entry" id="v-macho-type-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-type-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOType" title="data/mach-o.MachOType">MachOType</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-macho-type-code" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L219" title="View source at line 219">Source</a></span></div>
<div class="doc-body">

Numeric file type code for a MachOType.

</div>
</article>

<article class="doc-entry" id="v-macho-uuid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-uuid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-File" title="data/mach-o.File">File</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-macho-uuid" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L1218" title="View source at line 1218">Source</a></span></div>
<div class="doc-body">

Return the 16-byte UUID from LC_UUID, if present.

</div>
</article>

<article class="doc-entry" id="v-msym-desc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msym-desc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-msym-desc" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L380" title="View source at line 380">Source</a></span></div>
<div class="doc-body">

Symbol description flags (n_desc).

</div>
</article>

<article class="doc-entry" id="v-msym-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msym-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-msym-name" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L368" title="View source at line 368">Source</a></span></div>
<div class="doc-body">

Symbol name from the Mach-O string table.

</div>
</article>

<article class="doc-entry" id="v-msym-sect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msym-sect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-msym-sect" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L376" title="View source at line 376">Source</a></span></div>
<div class="doc-body">

1-based section index (or 0 for NO_SECT).

</div>
</article>

<article class="doc-entry" id="v-msym-type">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msym-type</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-msym-type" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Raw n_type byte.

</div>
</article>

<article class="doc-entry" id="v-msym-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">msym-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-msym-value" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L384" title="View source at line 384">Source</a></span></div>
<div class="doc-body">

Symbol value (address or offset).

</div>
</article>

<article class="doc-entry" id="v-sec-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sec-addr" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L335" title="View source at line 335">Source</a></span></div>
<div class="doc-body">

Virtual memory address of the section.

</div>
</article>

<article class="doc-entry" id="v-sec-align">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-align</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-align" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L347" title="View source at line 347">Source</a></span></div>
<div class="doc-body">

Section alignment power of two.

</div>
</article>

<article class="doc-entry" id="v-sec-flags">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-flags</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-flags" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L359" title="View source at line 359">Source</a></span></div>
<div class="doc-body">

Section type and attribute flags.

</div>
</article>

<article class="doc-entry" id="v-sec-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-sec-name" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L327" title="View source at line 327">Source</a></span></div>
<div class="doc-body">

Section name (up to 16 bytes, NUL-trimmed).

</div>
</article>

<article class="doc-entry" id="v-sec-nreloc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-nreloc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-nreloc" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L355" title="View source at line 355">Source</a></span></div>
<div class="doc-body">

Number of relocation entries.

</div>
</article>

<article class="doc-entry" id="v-sec-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-offset" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L343" title="View source at line 343">Source</a></span></div>
<div class="doc-body">

File byte offset of the section data.

</div>
</article>

<article class="doc-entry" id="v-sec-reloff">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-reloff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-sec-reloff" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L351" title="View source at line 351">Source</a></span></div>
<div class="doc-body">

File offset of relocation entries.

</div>
</article>

<article class="doc-entry" id="v-sec-seg">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-seg</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-sec-seg" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L331" title="View source at line 331">Source</a></span></div>
<div class="doc-body">

Containing segment name.

</div>
</article>

<article class="doc-entry" id="v-sec-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sec-size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Section" title="data/mach-o.Section">Section</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-sec-size" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L339" title="View source at line 339">Source</a></span></div>
<div class="doc-body">

Section size in bytes.

</div>
</article>

<article class="doc-entry" id="v-seg-addr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-addr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-seg-addr" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L290" title="View source at line 290">Source</a></span></div>
<div class="doc-body">

Virtual memory address of the segment.

</div>
</article>

<article class="doc-entry" id="v-seg-cmd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-cmd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-seg-cmd" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

Load command type (lc-segment or lc-segment64).

</div>
</article>

<article class="doc-entry" id="v-seg-filesz">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-filesz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-seg-filesz" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L302" title="View source at line 302">Source</a></span></div>
<div class="doc-body">

File byte size of the segment data.

</div>
</article>

<article class="doc-entry" id="v-seg-flag">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-flag</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-seg-flag" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L318" title="View source at line 318">Source</a></span></div>
<div class="doc-body">

Segment flags bitmask.

</div>
</article>

<article class="doc-entry" id="v-seg-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-seg-len" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L282" title="View source at line 282">Source</a></span></div>
<div class="doc-body">

Byte length of the load command including its section headers.

</div>
</article>

<article class="doc-entry" id="v-seg-maxprot">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-maxprot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-seg-maxprot" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L306" title="View source at line 306">Source</a></span></div>
<div class="doc-body">

Maximum VM protection flags.

</div>
</article>

<article class="doc-entry" id="v-seg-memsz">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-memsz</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-seg-memsz" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L294" title="View source at line 294">Source</a></span></div>
<div class="doc-body">

Virtual memory size of the segment.

</div>
</article>

<article class="doc-entry" id="v-seg-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-seg-name" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L286" title="View source at line 286">Source</a></span></div>
<div class="doc-body">

Segment name (up to 16 bytes, NUL-trimmed).

</div>
</article>

<article class="doc-entry" id="v-seg-nsect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-nsect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-seg-nsect" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L314" title="View source at line 314">Source</a></span></div>
<div class="doc-body">

Number of sections contained in this segment.

</div>
</article>

<article class="doc-entry" id="v-seg-offset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-offset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-seg-offset" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L298" title="View source at line 298">Source</a></span></div>
<div class="doc-body">

File byte offset of the segment data.

</div>
</article>

<article class="doc-entry" id="v-seg-prot">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seg-prot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Segment" title="data/mach-o.Segment">Segment</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-seg-prot" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

Initial VM protection flags.

</div>
</article>

<article class="doc-entry" id="v-symtab-nsyms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symtab-nsyms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-symtab-nsyms" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Number of symbol table entries.

</div>
</article>

<article class="doc-entry" id="v-symtab-stroff">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symtab-stroff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-symtab-stroff" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L401" title="View source at line 401">Source</a></span></div>
<div class="doc-body">

File byte offset of the string table.

</div>
</article>

<article class="doc-entry" id="v-symtab-strsize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symtab-strsize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-symtab-strsize" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Byte length of the string table.

</div>
</article>

<article class="doc-entry" id="v-symtab-symoff">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symtab-symoff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-symtab-symoff" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L393" title="View source at line 393">Source</a></span></div>
<div class="doc-body">

File byte offset of the symbol table.

</div>
</article>

<article class="doc-entry" id="v-symtab-syms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symtab-syms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Symtab" title="data/mach-o.Symtab">Symtab</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-MachOSymbol" title="data/mach-o.MachOSymbol">MachOSymbol</a></code><span class="doc-sig-links"><a href="#v-symtab-syms" title="Permalink">#</a><a href="/packages/stdlib/data/mach-o/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

Decoded symbol entries in table order.

</div>
</article>
