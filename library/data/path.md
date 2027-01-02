# data/path

Platform path values and composition/conversion operations used by filesystem and process APIs.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/path</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/path/source/">View source</a><a href="/packages/search/?q=%2Bdata/path">Search module</a><a href="/reference-sources/data/path.cinch" download="path.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../algebra/semigroup.md), [data/char](char.md), [data/list](list.md), [data/nat](nat.md), [data/option](option.md), [data/string](string.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Path: filesystem paths (P34, the platform layer).

A `Path` names filesystem bytes: the text of a POSIX path, carried
whole (no canonicalization, no separator rewriting). This replaces
the placeholder `Path :: Nat -> Path` that Effect.Io carried (an
index into the runtime's input source): a real path names BYTES ON
DISK, and the platform homes (Effect.Fs, Effect.Process) hand its
text to the OS as UTF-8 bytes across the foreign boundary.

Named refusals (boundaries this module deliberately does not
cross):
  path canonicalization: `path-join` concatenates with one `/` and
    never resolves `.`/`..`; `path-normalize` resolves `.`/`..`
    LEXICALLY (text in, text out, never a disk call and never a
    symlink resolution, which is the OS's job at the call: the
    error vocabulary reports what it found);
  Windows separators: the bootstrap's platform layer is POSIX (`/`
    is the only separator, and `\` is an ordinary character);
  non-UTF-8 path text: the carrier is `String` (UTF-8), so the
    platform layer's byte crossing is UTF-8 bytes;
  separator collapsing outside `path-normalize`: `path-join` puts
    exactly one `/` between two texts and the component readers
    (`path-basename`/`path-dirname`) drop trailing separators, but
    only `path-normalize` drops EMPTY components, so `a//b` stays
    `a//b` until it is normalized.

Module scheme (design/base-library.md): `Data.*` is data types; the
path's home carries its conversions, its join, and the pure
Pathname operations (the I/O half is `Effect.FileUtils`). The
Pathname parity target is `design/stdlib-parity-ruby.md`'s P40 OS
sweep; these are the operations that cost no I/O.

</details>

<details class="doc-synopsis" open><summary>Synopsis (11 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Path">Path</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Path</strong></code></li><li><a class="syn-name" href="#v-basename">basename</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">basename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-dirname">dirname</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dirname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-extname">extname</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">extname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-from-string">from-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li><li><a class="syn-name" href="#v-is-absolute">is-absolute</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-join">join</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li><li><a class="syn-name" href="#v-normalize">normalize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">normalize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li><li><a class="syn-name" href="#v-relative-to">relative-to</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">relative-to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li><li><a class="syn-name" href="#v-stem">stem</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">stem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-to-string">to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Path">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Path</strong></code><span class="doc-sig-links"><a href="#t-Path" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

The path text (POSIX; UTF-8 at the boundary).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Path"><code><strong class="tok-constructor">Path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-basename">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">basename</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-basename" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L159" title="View source at line 159">Source</a></span></div>
</article>

<article class="doc-entry" id="v-dirname">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dirname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-dirname" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L162" title="View source at line 162">Source</a></span></div>
</article>

<article class="doc-entry" id="v-extname">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">extname</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-extname" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L183" title="View source at line 183">Source</a></span></div>
</article>

<article class="doc-entry" id="v-from-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code><span class="doc-sig-links"><a href="#v-from-string" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L50" title="View source at line 50">Source</a></span></div>
<div class="doc-body">

A path from its text.

</div>
</article>

<article class="doc-entry" id="v-is-absolute">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-absolute</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-absolute" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

`path-is-absolute`: the path begins with `/` (the empty path is
not absolute).

</div>
</article>

<article class="doc-entry" id="v-join">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">join</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code><span class="doc-sig-links"><a href="#v-join" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

The path `a/b`: exactly one `/` between the two texts (no
separator collapsing; see the refusals above).

</div>
</article>

<article class="doc-entry" id="v-normalize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">normalize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code><span class="doc-sig-links"><a href="#v-normalize" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L275" title="View source at line 275">Source</a></span></div>
<div class="doc-body">

`path-normalize`: LEXICAL cleanup (text in, text out; no disk call
and no symlink resolution). Split on `/`, drop empty and `.`
segments, resolve each `..` as above; join with `/` and prefix
`/` when the input began with `/`.

</div>
</article>

<article class="doc-entry" id="v-relative-to">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">relative-to</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a></code><span class="doc-sig-links"><a href="#v-relative-to" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L307" title="View source at line 307">Source</a></span></div>
<div class="doc-body">

`path-relative-to target base`: the relative path from `base` to
`target` under the same lexical form. Both are normalized first.
When their absoluteness differs no common prefix exists and the
normalized target is returned; otherwise the shared leading
components are dropped, one `..` is emitted per remaining base
component, and the remaining target components follow (nothing
remaining is `.`).

</div>
</article>

<article class="doc-entry" id="v-stem">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">stem</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-stem" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L196" title="View source at line 196">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-to-string" title="Permalink">#</a><a href="/packages/stdlib/data/path/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

The path's text.

</div>
</article>
