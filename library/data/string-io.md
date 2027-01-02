# data/string-io

In-memory string-oriented I/O utilities with explicit state and error results.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/string-io</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/string-io/source/">View source</a><a href="/packages/search/?q=%2Bdata/string-io">Search module</a><a href="/reference-sources/data/string-io.cinch" download="string-io.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](bytes.md), [data/machine](machine.md), [data/nat](nat.md), [data/option](option.md), [data/result](result.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.StringIo: Ruby's StringIO as an in-memory byte buffer with a
read/write cursor.

Module scheme (design/base-library.md): `Data.*` is the home of a
concrete type, and this is a concrete in-memory buffer over
`Data.Bytes`; the ported Ruby item is `StringIO`, the
collections/text-utilities bullet of design/stdlib-parity-ruby.md.
The shape is exactly the byte-level one Ruby's `StringIO` has: one
buffer plus a cursor, where `write` overwrites at the cursor and
extends the buffer, `read` consumes up to n bytes and advances,
`read-line` stops after the next LF, and the buffer is observable
(`len`, `pos`, `eof`) and its position movable (`rewind`, `seek`).
The carrier split is decision D88's: `StringIo` is bytes, and
`Data.String` owns the UTF-8 interpretation.

DESIGN LAW SHAPE (the value contract, and the one deviation from
Ruby): a `StringIo` is a VALUE, not Ruby's mutable object. Every
operation returns a handle and leaves the one it was given
unchanged, so a retained handle keeps reading what it read before:
  string-io-to-bytes (string-io-from-bytes b) == b   for every Bytes
  string-io-read (string-io-write io bs) (bytes-len bs)
    == (bs, cursor just past bs)
  string-io-rewind io reads again what io read
and the cursor invariant `0 <= pos <= length` holds by construction,
which is what every guarded subtraction below relies on (`Nat`
subtraction below zero is a fault, exit 71). The buffer is never
written after it is built, so two handles that share one (from
`rewind`, `seek`, `read` or a no-op `truncate`) are
indistinguishable.
A write never mutates in place: a `Bytes` handle stays reachable
through every binding that names it (binders default to `%many`), so
an in-place write would show through a retained handle. The value
contract reallocates the grown buffer instead, which costs
O(length + written) per write; a build-once/read-many use pays it
once.

Named refusals (boundaries this module deliberately does not cross):
  the `IO` inheritance: no file descriptor, no `open`/`close`, no
    blocking read, no `StringIO.for_fd`; this is a buffer, not a
    handle to a stream;
  encoding handling: the buffer is bytes. Ruby's `StringIO` carries
    an external/internal encoding pair and transcodes as it reads
    and writes; here the bytes are opaque, and the `String`
    conversion belongs to `Data.String`;
  `each_line` with a custom separator: `string-io-read-line` splits
    on LF only (Ruby's default record separator); the separator
    argument is not here, and a caller wanting another one reads and
    scans for it;
  seeking past the end: `string-io-seek` refuses a target past the
    buffer length with `SeekOutOfRange` rather than padding (Ruby
    allows the seek and the read then returns nothing); a negative
    target cannot be written down at all, because the cursor is a
    `Nat`;
  the `?` suffix: Ruby's `eof?` predicate is `string-io-eof` here.
    An identifier's characters are letters, digits, `_` and `'` (with
    a dash gluing two words), and `?` is an operator character, so no
    name in the language carries a question mark; Data.List's `null`
    is the standing precedent for a Bool-valued name without one.

</details>

<details class="doc-synopsis" open><summary>Synopsis (14 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-StringIo">StringIo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StringIo</strong></code></li><li><a class="syn-name" href="#v-eof">eof</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-from-bytes">from-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code></li><li><a class="syn-name" href="#v-len">len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code></li><li><a class="syn-name" href="#v-pos">pos</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">pos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a>)</code></li><li><a class="syn-name" href="#v-read-line">read-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a>)</code></li><li><a class="syn-name" href="#v-rewind">rewind</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rewind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code></li><li><a class="syn-name" href="#v-seek">seek</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">seek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-Error" title="data/string-io.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code></li><li><a class="syn-name" href="#v-to-bytes">to-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-truncate">truncate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code></li><li><a class="syn-name" href="#v-write">write</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L89" title="View source at line 89">Source</a></span></div>
<div class="doc-body">

The named seek refusal: the requested target and the length it
exceeds.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SeekOutOfRange"><code><strong class="tok-constructor">SeekOutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-Error" title="data/string-io.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-StringIo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">StringIo</strong></code><span class="doc-sig-links"><a href="#t-StringIo" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

The buffer and the cursor. The representation is module-private: the
constructor is deliberately NOT the type's name (`IoBuf`, not
`StringIo`, the shape of Data.String's `StrBuf`), because a name
that is both a type and its constructor is exported as one item and
the export would hand out the representation. Every handle comes
from `string-io-new` or `string-io-from-bytes`, so the cursor
invariant (0 <= pos <= bytes-len buffer) holds by construction and
a caller cannot put the cursor outside it.

</div>
</article>

# Values

<article class="doc-entry" id="v-eof">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">eof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-eof" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

At or past the last byte: a read returns nothing and the cursor
does not move.

</div>
</article>

<article class="doc-entry" id="v-from-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code><span class="doc-sig-links"><a href="#v-from-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L135" title="View source at line 135">Source</a></span></div>
<div class="doc-body">

The conversion in copies (the wrap/copy discipline Data.String
states for its backing): the caller keeps its mutable buffer and a
later `bytes-set` on it never shows through the handle. The cursor
starts at the beginning.

</div>
</article>

<article class="doc-entry" id="v-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-len" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L151" title="View source at line 151">Source</a></span></div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L128" title="View source at line 128">Source</a></span></div>
</article>

<article class="doc-entry" id="v-pos">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">pos</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-pos" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L154" title="View source at line 154">Source</a></span></div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a>)</code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L191" title="View source at line 191">Source</a></span></div>
<div class="doc-body">

Read up to n bytes from the cursor, advancing by the number
consumed. At or past the end the result is the empty buffer and the
cursor does not move (`string-io-eof` is how a caller sees it;
Ruby's nil is not spelled here).

</div>
</article>

<article class="doc-entry" id="v-read-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a>)</code><span class="doc-sig-links"><a href="#v-read-line" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L196" title="View source at line 196">Source</a></span></div>
<div class="doc-body">

Read through the next LF (0x0A), inclusive; the last line without a
terminator yields the rest of the buffer.

</div>
</article>

<article class="doc-entry" id="v-rewind">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rewind</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code><span class="doc-sig-links"><a href="#v-rewind" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L233" title="View source at line 233">Source</a></span></div>
<div class="doc-body">

The cursor to the start: what was read is read again.

</div>
</article>

<article class="doc-entry" id="v-seek">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">seek</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-Error" title="data/string-io.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code><span class="doc-sig-links"><a href="#v-seek" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L241" title="View source at line 241">Source</a></span></div>
<div class="doc-body">

The cursor to an absolute byte offset. A target past the buffer
length is the named refusal: this module never pads, so the cursor
would leave the invariant 0 <= pos <= length that the rest of the
module relies on. A negative target cannot be written down (the
cursor is a `U64`).

</div>
</article>

<article class="doc-entry" id="v-to-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-to-bytes" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L143" title="View source at line 143">Source</a></span></div>
<div class="doc-body">

The conversion out copies too, for the same reason.

</div>
</article>

<article class="doc-entry" id="v-truncate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">truncate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code><span class="doc-sig-links"><a href="#v-truncate" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Shrink the buffer to at most n bytes (a larger n is a no-op: this
never extends, matching Ruby's `truncate`). The cursor is clamped
into the new length, which keeps 0 <= pos <= length.

</div>
</article>

<article class="doc-entry" id="v-write">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">write</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string-io/#t-StringIo" title="data/string-io.StringIo">StringIo</a></code><span class="doc-sig-links"><a href="#v-write" title="Permalink">#</a><a href="/packages/stdlib/data/string-io/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Write at the cursor: `bs` overwrites the bytes already there and
extends the buffer when it runs past the end; the bytes after the
write stay where they were (Ruby's overwrite, never an insert).
The cursor lands just past the last byte written, so a write of no
bytes leaves buffer and cursor unchanged.

</div>
</article>
