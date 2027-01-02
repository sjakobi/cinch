# data/cookie-jar

An RFC 6265 cookie jar as an immutable value: store the cookies responses set and choose the cookies a request sends.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/cookie-jar</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/cookie-jar/source/">View source</a><a href="/packages/search/?q=%2Bdata/cookie-jar">Search module</a><a href="/reference-sources/data/cookie-jar.cinch" download="cookie-jar.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/bytes](bytes.md), [data/list](list.md), [data/nat](nat.md), [data/result](result.md), [data/string](string.md), [text/cookie](../text/cookie.md), [text/punycode](../text/punycode.md), [text/url](../text/url.md).

<details class="doc-notes"><summary>Module notes</summary>

A cookie jar (RFC 6265 storage model): it stores the cookies servers set and answers which to send with
a request.

Cookies are grouped by the request host's registrable domain: one label more than the public suffix when
a public suffix function is given, otherwise the last two labels (IP addresses group by themselves). A
Domain attribute must cover the request host and, with a public suffix function, must not be a public
suffix itself (unless it equals the host, which makes the cookie host-only). A cookie without a Domain is
host-only. Paths default to the request path's directory; Max-Age wins over Expires; a cookie whose
Max-Age is negative or whose Expires has passed deletes the stored cookie with the same domain, path and
name. Session cookies never expire. Hosts are lower-cased, lose a trailing dot and any port, and have
non-ASCII labels Punycode-encoded.

A jar is an immutable value: setting cookies returns the next jar, and reading cookies returns them (longest
path first by text order, then oldest, then first set) with the jar that has dropped expired cookies and
recorded the access. Times are Unix seconds and are passed in, so the jar is deterministic.

</details>

<details class="doc-synopsis" open><summary>Synopsis (7 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-CookieJar">CookieJar</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CookieJar</strong></code></li><li><a class="syn-name" href="#v-cookies">cookies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cookies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a>)</code></li><li><a class="syn-name" href="#v-cookies-url">cookies-url</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cookies-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a>)</code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a></code></li><li><a class="syn-name" href="#v-set-cookies">set-cookies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set-cookies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a></code></li><li><a class="syn-name" href="#v-set-cookies-url">set-cookies-url</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">set-cookies-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a></code></li><li><a class="syn-name" href="#v-size">size</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-CookieJar">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CookieJar</strong></code><span class="doc-sig-links"><a href="#t-CookieJar" title="Permalink">#</a><a href="/packages/stdlib/data/cookie-jar/source/#L44" title="View source at line 44">Source</a></span></div>
<div class="doc-body">

A jar: the public suffix function, entries grouped by registrable domain, and the next sequence number.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CookieJar"><code><strong class="tok-constructor">CookieJar</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <span class="tok-constructor">Entry</span>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-cookies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cookies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a>)</code><span class="doc-sig-links"><a href="#v-cookies" title="Permalink">#</a><a href="/packages/stdlib/data/cookie-jar/source/#L347" title="View source at line 347">Source</a></span></div>
<div class="doc-body">

The cookies to send with a request to scheme://host/path at a time, and the jar after dropping expired
cookies and recording the access.

</div>
</article>

<article class="doc-entry" id="v-cookies-url">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cookies-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a>)</code><span class="doc-sig-links"><a href="#v-cookies-url" title="Permalink">#</a><a href="/packages/stdlib/data/cookie-jar/source/#L423" title="View source at line 423">Source</a></span></div>
<div class="doc-body">

The cookies to send with a request to a URL at a time, and the next jar.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/data/cookie-jar/source/#L49" title="View source at line 49">Source</a></span></div>
<div class="doc-body">

An empty jar, optionally with a public suffix function (domain to its public suffix).

</div>
</article>

<article class="doc-entry" id="v-set-cookies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set-cookies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a></code><span class="doc-sig-links"><a href="#v-set-cookies" title="Permalink">#</a><a href="/packages/stdlib/data/cookie-jar/source/#L274" title="View source at line 274">Source</a></span></div>
<div class="doc-body">

Store the cookies a response to scheme://host/path set at a time.

</div>
</article>

<article class="doc-entry" id="v-set-cookies-url">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">set-cookies-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/url/model/#t-Url" title="text/url/model.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a></code><span class="doc-sig-links"><a href="#v-set-cookies-url" title="Permalink">#</a><a href="/packages/stdlib/data/cookie-jar/source/#L419" title="View source at line 419">Source</a></span></div>
<div class="doc-body">

Store the cookies a response from a URL set at a time.

</div>
</article>

<article class="doc-entry" id="v-size">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">size</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/cookie-jar/#t-CookieJar" title="data/cookie-jar.CookieJar">CookieJar</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-size" title="Permalink">#</a><a href="/packages/stdlib/data/cookie-jar/source/#L53" title="View source at line 53">Source</a></span></div>
<div class="doc-body">

How many cookies the jar holds.

</div>
</article>
