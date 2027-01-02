# text/tar

Read V7, USTAR, PAX and GNU tape archives and write USTAR or PAX archives, with SIMD header checksums.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/tar</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/tar/source/">View source</a><a href="/packages/search/?q=%2Btext/tar">Search module</a><a href="/reference-sources/text/tar.cinch" download="tar.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/bytes/word](../data/bytes/word.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Tape archives: read V7, USTAR, PAX and GNU tar streams and write USTAR or PAX archives.
An archive is a sequence of 512-byte header blocks, each followed by its
file data padded to a whole block, and ends with two zero blocks. Reading
verifies every header checksum (summed sixteen bytes at a time in parallel lanes,
accepting both the unsigned and the historical signed sum), applies PAX
extended records and GNU long names and links to the entry they precede,
returns PAX global headers as entries of their own, and decodes octal and
base-256 numeric fields. Writing chooses USTAR when every field fits
(splitting long names into prefix and name) and otherwise precedes the entry
with a PAX extended header holding the fields that do not fit; modification
times are whole seconds. Names, links and owner names are raw bytes.

</details>

<details class="doc-synopsis"><summary>Synopsis (50 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Entry">Entry</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Entry</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Header">Header</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code></li><li><a class="syn-name" href="#v-char">char</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-contiguous">contiguous</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">contiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-devmajor">devmajor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">devmajor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-devminor">devminor</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">devminor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-directory">directory</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-encode-header-blocks">encode-header-blocks</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-header-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-entry">entry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a></code></li><li><a class="syn-name" href="#v-entry-has-data">entry-has-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-has-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-entry-header">entry-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">entry-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-fifo">fifo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fifo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-format">format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-format-gnu">format-gnu</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-gnu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-format-pax">format-pax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-format-ustar">format-ustar</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-ustar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-format-v7">format-v7</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">format-v7</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-gid">gid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-gname">gname</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hardlink">hardlink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hardlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-header">header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-is-zero-block">is-zero-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-zero-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-kind">kind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-link">link</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mode">mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-mtime">mtime</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mtime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-name">name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-parse-header-block">parse-header-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-header-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-parse-pax-records">parse-pax-records</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-pax-records</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>))</code></li><li><a class="syn-name" href="#v-pax">pax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-pax-global">pax-global</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pax-global</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a>)</code></li><li><a class="syn-name" href="#v-regular">regular</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">regular</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-symlink">symlink</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">symlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tar-apply-long">tar-apply-long</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tar-apply-long</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-tar-apply-pax">tar-apply-pax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tar-apply-pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-tar-block">tar-block</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tar-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tar-entry-data">tar-entry-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tar-entry-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tar-with-pax">tar-with-pax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tar-with-pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-uid">uid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-uname">uname</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-with-device">with-device</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-device</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-with-link">with-link</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-with-mode">with-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-with-mtime">with-mtime</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-mtime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-with-owner">with-owner</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-owner</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Entry">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Entry</strong></code><span class="doc-sig-links"><a href="#t-Entry" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

One archive member: its header and its data (empty for links, directories and devices).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Entry"><code><strong class="tok-constructor">Entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a></code><div class="doc-child-prose">Private fields: header and data.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

A malformed archive or an entry that cannot be written.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BadHeader"><code><strong class="tok-constructor">BadHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a></code><div class="doc-child-prose">The header block at this offset is not a recognizable header.</div></li><li id="k-BadChecksum"><code><strong class="tok-constructor">BadChecksum</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a></code><div class="doc-child-prose">The header block at this offset has a checksum that matches neither summing convention.</div></li><li id="k-Truncated"><code><strong class="tok-constructor">Truncated</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a></code><div class="doc-child-prose">The archive ends inside the header or data that begins at this offset.</div></li><li id="k-FieldTooLong"><code><strong class="tok-constructor">FieldTooLong</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a></code><div class="doc-child-prose">A field of this entry (by name) cannot be represented: a device number, mode or an over-long PAX header.</div></li><li id="k-BadPax"><code><strong class="tok-constructor">BadPax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a></code><div class="doc-child-prose">A PAX extended header at this offset is malformed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Header">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Header</strong></code><span class="doc-sig-links"><a href="#t-Header" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L98" title="View source at line 98">Source</a></span></div>
<div class="doc-body">

Entry metadata: type byte, name, link target, mode, user and group ids, data size, modification
time in seconds since 1970, user and group names, device numbers, PAX records and the format read.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Header"><code><strong class="tok-constructor">Header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><div class="doc-child-prose">Private fields in the order listed above.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-char">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">char</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-char" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L57" title="View source at line 57">Source</a></span></div>
<div class="doc-body">

Character device, type byte '3'.

</div>
</article>

<article class="doc-entry" id="v-contiguous">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">contiguous</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-contiguous" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

Contiguous file, type byte '7', read as a regular file.

</div>
</article>

<article class="doc-entry" id="v-devmajor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">devmajor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-devmajor" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Device major number.

</div>
</article>

<article class="doc-entry" id="v-devminor">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">devminor</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-devminor" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

Device minor number.

</div>
</article>

<article class="doc-entry" id="v-directory">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">directory</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-directory" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

Directory, type byte '5'.

</div>
</article>

<article class="doc-entry" id="v-encode-header-blocks">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-header-blocks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-encode-header-blocks" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L687" title="View source at line 687">Source</a></span></div>
<div class="doc-body">

Encode only the header blocks (optional PAX extended header plus 512-byte USTAR block) for a streaming entry of `explicit-size` bytes.

</div>
</article>

<article class="doc-entry" id="v-entry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a></code><span class="doc-sig-links"><a href="#v-entry" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L112" title="View source at line 112">Source</a></span></div>
<div class="doc-body">

Pair a header with data; the written size is always the data length.

</div>
</article>

<article class="doc-entry" id="v-entry-has-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-has-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-entry-has-data" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L683" title="View source at line 683">Source</a></span></div>
<div class="doc-body">

Whether entries of the given tar type byte carry body data.

</div>
</article>

<article class="doc-entry" id="v-entry-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">entry-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-entry-header" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

An entry's header.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L217" title="View source at line 217">Source</a></span></div>
<div class="doc-body">

Render a tar error.

</div>
</article>

<article class="doc-entry" id="v-fifo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fifo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-fifo" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L69" title="View source at line 69">Source</a></span></div>
<div class="doc-body">

Named pipe, type byte '6'.

</div>
</article>

<article class="doc-entry" id="v-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-format" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

Format bits observed when reading; zero for headers built in memory.

</div>
</article>

<article class="doc-entry" id="v-format-gnu">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-gnu</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-format-gnu" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L93" title="View source at line 93">Source</a></span></div>
<div class="doc-body">

Format bit: GNU extensions.

</div>
</article>

<article class="doc-entry" id="v-format-pax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-format-pax" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

Format bit: POSIX PAX extended headers.

</div>
</article>

<article class="doc-entry" id="v-format-ustar">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-ustar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-format-ustar" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L85" title="View source at line 85">Source</a></span></div>
<div class="doc-body">

Format bit: POSIX USTAR.

</div>
</article>

<article class="doc-entry" id="v-format-v7">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">format-v7</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-format-v7" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L81" title="View source at line 81">Source</a></span></div>
<div class="doc-body">

Format bit: original Unix V7 headers.

</div>
</article>

<article class="doc-entry" id="v-gid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-gid" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Owner group id.

</div>
</article>

<article class="doc-entry" id="v-gname">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-gname" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

Owner group name.

</div>
</article>

<article class="doc-entry" id="v-hardlink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hardlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-hardlink" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

Hard link to an earlier entry, type byte '1'.

</div>
</article>

<article class="doc-entry" id="v-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-header" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L108" title="View source at line 108">Source</a></span></div>
<div class="doc-body">

A header of the given type and name with mode 0644 (0755 for directories) and every other field zero or empty.

</div>
</article>

<article class="doc-entry" id="v-is-zero-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-zero-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-zero-block" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L657" title="View source at line 657">Source</a></span></div>
<div class="doc-body">

Whether a 512-byte block consists entirely of zero bytes.

</div>
</article>

<article class="doc-entry" id="v-kind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-kind" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Type byte.

</div>
</article>

<article class="doc-entry" id="v-link">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-link" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Link target for hard and symbolic links.

</div>
</article>

<article class="doc-entry" id="v-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-mode" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Permission and mode bits.

</div>
</article>

<article class="doc-entry" id="v-mtime">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mtime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-mtime" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Modification time in whole seconds since 1970-01-01 UTC.

</div>
</article>

<article class="doc-entry" id="v-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-name" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

Entry name, after any USTAR prefix, GNU long name or PAX path.

</div>
</article>

<article class="doc-entry" id="v-parse-header-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-header-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-parse-header-block" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L661" title="View source at line 661">Source</a></span></div>
<div class="doc-body">

Parse and verify one 512-byte tar header block (reporting errors at `report-offset`).

</div>
</article>

<article class="doc-entry" id="v-parse-pax-records">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-pax-records</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>))</code><span class="doc-sig-links"><a href="#v-parse-pax-records" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L671" title="View source at line 671">Source</a></span></div>
<div class="doc-body">

Parse a PAX extended header payload into `(key, value)` pairs.

</div>
</article>

<article class="doc-entry" id="v-pax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-pax" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

PAX records that apply to this entry and are not represented by another field, in archive order.

</div>
</article>

<article class="doc-entry" id="v-pax-global">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pax-global</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-pax-global" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L77" title="View source at line 77">Source</a></span></div>
<div class="doc-body">

PAX global header, type byte 'g'. Read as an entry holding only its name and records, with no data.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a>)</code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L359" title="View source at line 359">Source</a></span></div>
<div class="doc-body">

Read every entry of a complete archive, stopping at the first zero block (normally one of two).

</div>
</article>

<article class="doc-entry" id="v-regular">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">regular</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-regular" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L45" title="View source at line 45">Source</a></span></div>
<div class="doc-body">

Regular file, type byte '0'.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

Data size in bytes as recorded in the archive.

</div>
</article>

<article class="doc-entry" id="v-symlink">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">symlink</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-symlink" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

Symbolic link, type byte '2'.

</div>
</article>

<article class="doc-entry" id="v-tar-apply-long">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tar-apply-long</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-tar-apply-long" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L679" title="View source at line 679">Source</a></span></div>
<div class="doc-body">

Apply GNU long-name / long-link overrides to a parsed `TarHeader`.

</div>
</article>

<article class="doc-entry" id="v-tar-apply-pax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tar-apply-pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-tar-apply-pax" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L675" title="View source at line 675">Source</a></span></div>
<div class="doc-body">

Apply PAX records to a parsed `TarHeader`.

</div>
</article>

<article class="doc-entry" id="v-tar-block">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tar-block</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tar-block" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

Block device, type byte '4'.

</div>
</article>

<article class="doc-entry" id="v-tar-entry-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tar-entry-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tar-entry-data" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

An entry's data.

</div>
</article>

<article class="doc-entry" id="v-tar-with-pax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tar-with-pax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-tar-with-pax" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L200" title="View source at line 200">Source</a></span></div>
<div class="doc-body">

Set extra PAX records written with the entry (forcing a PAX header) and reported when read back.

</div>
</article>

<article class="doc-entry" id="v-uid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-uid" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

Owner user id.

</div>
</article>

<article class="doc-entry" id="v-uname">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-uname" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

Owner user name.

</div>
</article>

<article class="doc-entry" id="v-with-device">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-device</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-with-device" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Set device major and minor numbers.

</div>
</article>

<article class="doc-entry" id="v-with-link">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-link</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-with-link" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Set the link target.

</div>
</article>

<article class="doc-entry" id="v-with-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-with-mode" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

Set the mode bits.

</div>
</article>

<article class="doc-entry" id="v-with-mtime">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-mtime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-with-mtime" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L192" title="View source at line 192">Source</a></span></div>
<div class="doc-body">

Set the modification time in seconds since 1970.

</div>
</article>

<article class="doc-entry" id="v-with-owner">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-owner</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Header" title="text/tar.Header">Header</a></code><span class="doc-sig-links"><a href="#v-with-owner" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L188" title="View source at line 188">Source</a></span></div>
<div class="doc-body">

Set user and group ids and names.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Entry" title="text/tar.Entry">Entry</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/tar/#t-Error" title="text/tar.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/text/tar/source/#L585" title="View source at line 585">Source</a></span></div>
<div class="doc-body">

Write entries as a complete archive ending in two zero blocks. Each entry is written as USTAR
when every field fits and otherwise with a preceding PAX extended header.

</div>
</article>
