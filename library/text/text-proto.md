# text/text-proto

Text-protocol framing: lines, canonical MIME headers, status responses and dot encoding for HTTP, SMTP and mail.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/text-proto</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/text-proto/source/">View source</a><a href="/packages/search/?q=%2Btext/text-proto">Search module</a><a href="/reference-sources/text/text-proto.cinch" download="text-proto.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/wide](../data/wide.md).

<details class="doc-notes"><summary>Module notes</summary>

Text protocol framing shared by HTTP, SMTP, NNTP and mail: lines, MIME headers, status responses and dot encoding.
Readers take a buffer and an offset and return the value and the offset
after it, so a caller can resume where a reader stopped. Lines end at LF
with an optional preceding CR. MIME headers are an ordered multimap keyed
by canonical header names: canonicalization lowercases eight bytes at a
time with SWAR, validates them as header-name bytes, and then uppercases the
first letter of every hyphen-separated word; keys with invalid bytes are
kept as given. Dot encoding stuffs leading dots and normalizes line endings
to CRLF, and dot decoding reverses it up to the terminating dot line.

</details>

<details class="doc-synopsis"><summary>Synopsis (33 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-MimeHeader">MimeHeader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MimeHeader</strong></code></li><li><a class="syn-name" href="#v-blank-u8">blank-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">blank-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-canonical-header-key">canonical-header-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">canonical-header-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-dot-encode">dot-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dot-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-header-add">header-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code></li><li><a class="syn-name" href="#v-header-delete">header-delete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code></li><li><a class="syn-name" href="#v-header-entries">header-entries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-header-get">header-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-keys">header-keys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-header-set">header-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code></li><li><a class="syn-name" href="#v-header-values">header-values</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-mime-act-begin">mime-act-begin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-act-begin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-act-continue">mime-act-continue</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-act-continue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-act-done">mime-act-done</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-act-done</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-act-error">mime-act-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-act-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-header">mime-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code></li><li><a class="syn-name" href="#v-mime-next-phase">mime-next-phase</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-next-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-phase-done">mime-phase-done</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-phase-done</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-phase-error">mime-phase-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-phase-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-phase-field">mime-phase-field</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-phase-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-mime-phase-start">mime-phase-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mime-phase-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-read-code-line">read-code-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-code-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-read-continued-line">read-continued-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-continued-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-read-dot-bytes">read-dot-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-dot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-read-line">read-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-read-mime-header">read-mime-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-mime-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-read-response">read-response</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-render-header">render-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-should-continue-line">should-continue-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">should-continue-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-mime-line">step-mime-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-mime-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-trim-bytes">trim-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">trim-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

A malformed or truncated protocol element; offsets locate the offending line.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-UnexpectedEnd"><code><strong class="tok-constructor">UnexpectedEnd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a></code><div class="doc-child-prose">The input ended before a complete element at this offset.</div></li><li id="k-MalformedHeader"><code><strong class="tok-constructor">MalformedHeader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a></code><div class="doc-child-prose">A header line at this offset is not a valid &quot;Key: value&quot; line or begins with whitespace.</div></li><li id="k-MalformedCode"><code><strong class="tok-constructor">MalformedCode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a></code><div class="doc-child-prose">A status line at this offset does not begin with a three-digit code.</div></li><li id="k-UnexpectedCode"><code><strong class="tok-constructor">UnexpectedCode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a></code><div class="doc-child-prose">The status code (second) does not have the expected leading digits (first).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-MimeHeader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">MimeHeader</strong></code><span class="doc-sig-links"><a href="#t-MimeHeader" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L55" title="View source at line 55">Source</a></span></div>
<div class="doc-body">

Header fields in first-insertion order of their canonical keys, each with its values in order.

</div>
</article>

# Values

<article class="doc-entry" id="v-blank-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">blank-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-blank-u8" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

Whether a machine byte is horizontal blank whitespace (SP 0x20 or HTAB 0x09).

</div>
</article>

<article class="doc-entry" id="v-canonical-header-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">canonical-header-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-canonical-header-key" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L182" title="View source at line 182">Source</a></span></div>
<div class="doc-body">

Canonical form of a header name: "content-TYPE" becomes "Content-Type". A name containing a byte
that is not a header token, or a space, is returned unchanged.

</div>
</article>

<article class="doc-entry" id="v-dot-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dot-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-dot-encode" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L909" title="View source at line 909">Source</a></span></div>
<div class="doc-body">

Dot-encode a body: a dot doubled at the start of each line, a lone LF expanded to CRLF, existing
CRLF kept, and the body closed with CRLF (unless it already ended a line) and ".\r\n".

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Render a text protocol error.

</div>
</article>

<article class="doc-entry" id="v-header-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code><span class="doc-sig-links"><a href="#v-header-add" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L64" title="View source at line 64">Source</a></span></div>
<div class="doc-body">

Append a value to a key's values; the key is canonicalized.

</div>
</article>

<article class="doc-entry" id="v-header-delete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-delete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code><span class="doc-sig-links"><a href="#v-header-delete" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Remove a key and all its values.

</div>
</article>

<article class="doc-entry" id="v-header-entries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-entries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-header-entries" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Every field with its values.

</div>
</article>

<article class="doc-entry" id="v-header-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-get" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

The first value for a key, if any.

</div>
</article>

<article class="doc-entry" id="v-header-keys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-keys" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

Canonical keys in order.

</div>
</article>

<article class="doc-entry" id="v-header-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code><span class="doc-sig-links"><a href="#v-header-set" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

Replace a key's values with a single value.

</div>
</article>

<article class="doc-entry" id="v-header-values">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-values</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-header-values" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Every value for a key, in order.

</div>
</article>

<article class="doc-entry" id="v-mime-act-begin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-act-begin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-act-begin" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L297" title="View source at line 297">Source</a></span></div>
<div class="doc-body">

MIME line action: start a new header field on a colon-bearing non-continuation line.

</div>
</article>

<article class="doc-entry" id="v-mime-act-continue">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-act-continue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-act-continue" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L301" title="View source at line 301">Source</a></span></div>
<div class="doc-body">

MIME line action: fold an indented continuation line onto the active header field.

</div>
</article>

<article class="doc-entry" id="v-mime-act-done">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-act-done</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-act-done" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L293" title="View source at line 293">Source</a></span></div>
<div class="doc-body">

MIME line action: finish header block at the blank line without reading body bytes.

</div>
</article>

<article class="doc-entry" id="v-mime-act-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-act-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-act-error" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L305" title="View source at line 305">Source</a></span></div>
<div class="doc-body">

MIME line action: reject the header block as malformed.

</div>
</article>

<article class="doc-entry" id="v-mime-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code><span class="doc-sig-links"><a href="#v-mime-header" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

An empty header.

</div>
</article>

<article class="doc-entry" id="v-mime-next-phase">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-next-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-next-phase" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L322" title="View source at line 322">Source</a></span></div>
<div class="doc-body">

Next parser phase corresponding to a `step-mime-line` action code.

</div>
</article>

<article class="doc-entry" id="v-mime-phase-done">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-phase-done</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-phase-done" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L285" title="View source at line 285">Source</a></span></div>
<div class="doc-body">

Absorbing terminal MIME header reader phase after the blank terminator line.

</div>
</article>

<article class="doc-entry" id="v-mime-phase-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-phase-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-phase-error" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Absorbing error MIME header reader phase after a malformed header line.

</div>
</article>

<article class="doc-entry" id="v-mime-phase-field">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-phase-field</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-phase-field" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L281" title="View source at line 281">Source</a></span></div>
<div class="doc-body">

MIME header reader phase while an open field may absorb continuation lines.

</div>
</article>

<article class="doc-entry" id="v-mime-phase-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mime-phase-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-mime-phase-start" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L277" title="View source at line 277">Source</a></span></div>
<div class="doc-body">

MIME header reader phase before any field line in the block.

</div>
</article>

<article class="doc-entry" id="v-read-code-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-code-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-read-code-line" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L749" title="View source at line 749">Source</a></span></div>
<div class="doc-body">

Read a single status line "ddd message" and check its code against an expected prefix (0 accepts any);
a continuation line "ddd-message" is malformed here. Returns the code, message and next offset.

</div>
</article>

<article class="doc-entry" id="v-read-continued-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-continued-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-read-continued-line" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L511" title="View source at line 511">Source</a></span></div>
<div class="doc-body">

Read a line and any continuation lines (beginning with space or tab), joined by single spaces,
with surrounding whitespace removed. An empty line returns immediately without inspecting following bytes.

</div>
</article>

<article class="doc-entry" id="v-read-dot-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-dot-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-read-dot-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L837" title="View source at line 837">Source</a></span></div>
<div class="doc-body">

Decode a dot-encoded body up to the terminating ".\r\n" or ".\n": a leading dot is removed from each
line, CRLF becomes LF, and a CR not followed by LF is kept. Returns the body and the offset after the terminator.

</div>
</article>

<article class="doc-entry" id="v-read-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-read-line" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L504" title="View source at line 504">Source</a></span></div>
<div class="doc-body">

Read one line without its line ending (LF or CRLF); returns the line and the offset after the LF.

</div>
</article>

<article class="doc-entry" id="v-read-mime-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-mime-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-read-mime-header" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L593" title="View source at line 593">Source</a></span></div>
<div class="doc-body">

Read header lines up to and including the blank line that ends them.

</div>
</article>

<article class="doc-entry" id="v-read-response">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-response</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-Error" title="text/text-proto.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-read-response" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L761" title="View source at line 761">Source</a></span></div>
<div class="doc-body">

Read a possibly multi-line response: lines "ddd-text" continue it, and a line "ddd text" with the same
code ends it; other lines inside are kept verbatim. Message lines are joined with LF in one exact allocation.

</div>
</article>

<article class="doc-entry" id="v-render-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-render-header" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L977" title="View source at line 977">Source</a></span></div>
<div class="doc-body">

Render header fields as "Key: value\r\n" lines in order, followed by the blank line, in one exact allocation.

</div>
</article>

<article class="doc-entry" id="v-should-continue-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">should-continue-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-should-continue-line" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L272" title="View source at line 272">Source</a></span></div>
<div class="doc-body">

Decide whether a physical line of byte length `first-len` may absorb a following continuation line
when `has-next` indicates unread input remains and `next-byte` is the next unread byte.
Empty lines (`first-len <= 0`, such as the blank line ending headers) never continue.

</div>
</article>

<article class="doc-entry" id="v-step-mime-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-mime-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-step-mime-line" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L310" title="View source at line 310">Source</a></span></div>
<div class="doc-body">

Classify one physical line of a MIME header block from the current parser `phase`,
the physical line's byte length `line-len`, its leading byte `lead` (0 when empty), and `has-colon`.

</div>
</article>

<article class="doc-entry" id="v-trim-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">trim-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-trim-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/text-proto/source/#L472" title="View source at line 472">Source</a></span></div>
<div class="doc-body">

Remove leading and trailing ASCII whitespace (space, tab, CR, LF).

</div>
</article>
