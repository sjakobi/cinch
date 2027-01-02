# text/url/userinfo

Immutable copied URL user information with explicit password presence and checked percent encoding.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/url/userinfo</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/url/userinfo/source/">View source</a><a href="/packages/search/?q=%2Btext/url/userinfo">Search module</a><a href="/reference-sources/text/url/userinfo.cinch" download="userinfo.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bytes](../../data/bytes.md), [data/list](../../data/list.md), [data/option](../../data/option.md), [data/string](../../data/string.md), [text/url/codec](codec.md), [text/url/scan](scan.md).

<details class="doc-synopsis" open><summary>Synopsis (6 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Userinfo">Userinfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Userinfo</strong></code></li><li><a class="syn-name" href="#v-bytes">bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-password">password</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-user">user</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">user</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code></li><li><a class="syn-name" href="#v-user-password">user-password</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">user-password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code></li><li><a class="syn-name" href="#v-username">username</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">username</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Userinfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Userinfo</strong></code><span class="doc-sig-links"><a href="#t-Userinfo" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L16" title="View source at line 16">Source</a></span></div>
<div class="doc-body">

Private copied username and optional copied password; an empty password remains present.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Userinfo"><code><strong class="tok-constructor">Userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><div class="doc-child-prose">Immutable owned user-information payload.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L37" title="View source at line 37">Source</a></span></div>
<div class="doc-body">

Escape the username and optional colon-separated password to fresh ASCII bytes.

</div>
</article>

<article class="doc-entry" id="v-password">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-password" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L33" title="View source at line 33">Source</a></span></div>
<div class="doc-body">

Return a copied optional password, distinguishing absence from an empty password.

</div>
</article>

<article class="doc-entry" id="v-user">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">user</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><span class="doc-sig-links"><a href="#v-user" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L21" title="View source at line 21">Source</a></span></div>
<div class="doc-body">

Construct user information without a password, copying arbitrary username bytes.

</div>
</article>

<article class="doc-entry" id="v-user-password">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">user-password</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a></code><span class="doc-sig-links"><a href="#v-user-password" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L25" title="View source at line 25">Source</a></span></div>
<div class="doc-body">

Construct user information with a present password, copying both byte buffers.

</div>
</article>

<article class="doc-entry" id="v-username">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">username</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/userinfo/#t-Userinfo" title="text/url/userinfo.Userinfo">Userinfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-username" title="Permalink">#</a><a href="/packages/stdlib/text/url/userinfo/source/#L29" title="View source at line 29">Source</a></span></div>
<div class="doc-body">

Return fresh username bytes without decoding them as text.

</div>
</article>
