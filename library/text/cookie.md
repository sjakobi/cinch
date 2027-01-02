# text/cookie

HTTP cookies: parse Set-Cookie and Cookie header lines, serialize cookies as Set-Cookie values and validate them.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/cookie</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/cookie/source/">View source</a><a href="/packages/search/?q=%2Btext/cookie">Search module</a><a href="/reference-sources/text/cookie.cinch" download="cookie.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/list](../data/list.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

HTTP cookies (RFC 6265): parsing Set-Cookie and Cookie header lines, serializing a cookie as a
Set-Cookie value, and validating cookies.

A cookie's name must be an HTTP token. Its value may be double-quoted (the quotes are remembered and
restored) and may hold any printable ASCII except double quote, semicolon and backslash. Set-Cookie
attributes are matched case-insensitively; values that are not valid cookie values, unknown attributes
and unreadable Max-Age or Expires values are kept as unparsed text. Max-Age zero or negative means delete
now (recorded as -1). Expires accepts "Mon, 02 Jan 2006 15:04:05 GMT" and the hyphenated
"Mon, 02-Jan-2006 15:04:05 GMT" forms; the zone must be well formed but the clock reading counts as UTC.
Times are Unix seconds. Serialization drops bytes that cannot appear in a value or path, drops an invalid
Domain, and writes Expires only for years from 1601.

</details>

<details class="doc-synopsis"><summary>Synopsis (29 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Cookie">Cookie</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cookie</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-SameSite">SameSite</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SameSite</strong></code></li><li><a class="syn-name" href="#v-ascii-lower">ascii-lower</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ascii-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-cookie-unparsed">cookie-unparsed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cookie-unparsed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-domain">domain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">domain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-domain-valid">domain-valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">domain-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-expires">expires</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">expires</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-http-only">http-only</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">http-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-is-ipv4">is-ipv4</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-ipv4</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-max-age">max-age</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-age</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-name">name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-new">new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a>)</code></li><li><a class="syn-name" href="#v-parse-set">parse-set</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a></code></li><li><a class="syn-name" href="#v-partitioned">partitioned</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">partitioned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-path">path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-quoted">quoted</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">quoted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-raw">raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-raw-expires">raw-expires</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">raw-expires</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-read">read</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a></code></li><li><a class="syn-name" href="#v-same-site">same-site</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">same-site</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a></code></li><li><a class="syn-name" href="#v-secure">secure</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">secure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-string">string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-time-format">time-format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">time-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-time-parse">time-parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">time-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-valid">valid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-value">value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Cookie">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Cookie</strong></code><span class="doc-sig-links"><a href="#t-Cookie" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L54" title="View source at line 54">Source</a></span></div>
<div class="doc-body">

A cookie: name, value, whether the value was quoted, path, domain, expiry (Unix seconds), the raw Expires
text, Max-Age (0 for none, -1 for delete), Secure, HttpOnly, SameSite, Partitioned, the raw Set-Cookie line
and the attributes that were not understood.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Cookie"><code><strong class="tok-constructor">Cookie</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a></code><div class="doc-child-prose">Fields in the order listed above.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L119" title="View source at line 119">Source</a></span></div>
<div class="doc-body">

Why a cookie line or cookie was refused.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Blank"><code><strong class="tok-constructor">Blank</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a></code><div class="doc-child-prose">The line is blank.</div></li><li id="k-NoEquals"><code><strong class="tok-constructor">NoEquals</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a></code><div class="doc-child-prose">A name-value pair has no &quot;=&quot;.</div></li><li id="k-BadName"><code><strong class="tok-constructor">BadName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a></code><div class="doc-child-prose">The name is not an HTTP token.</div></li><li id="k-BadValue"><code><strong class="tok-constructor">BadValue</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a></code><div class="doc-child-prose">The value holds a byte a cookie value cannot.</div></li><li id="k-Invalid"><code><strong class="tok-constructor">Invalid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a></code><div class="doc-child-prose">A cookie failed validation; the text says why.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SameSite">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SameSite</strong></code><span class="doc-sig-links"><a href="#t-SameSite" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L39" title="View source at line 39">Source</a></span></div>
<div class="doc-body">

The SameSite attribute.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SameSiteUnset"><code><strong class="tok-constructor">SameSiteUnset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a></code><div class="doc-child-prose">Not given.</div></li><li id="k-SameSiteDefault"><code><strong class="tok-constructor">SameSiteDefault</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a></code><div class="doc-child-prose">Given without a recognized value.</div></li><li id="k-SameSiteLax"><code><strong class="tok-constructor">SameSiteLax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a></code><div class="doc-child-prose">Lax.</div></li><li id="k-SameSiteStrict"><code><strong class="tok-constructor">SameSiteStrict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a></code><div class="doc-child-prose">Strict.</div></li><li id="k-SameSiteNone"><code><strong class="tok-constructor">SameSiteNone</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a></code><div class="doc-child-prose">None.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-ascii-lower">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ascii-lower</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ascii-lower" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

ASCII lower case, or None when the text has a non-ASCII byte.

</div>
</article>

<article class="doc-entry" id="v-cookie-unparsed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cookie-unparsed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-cookie-unparsed" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

The attributes that were not understood, in order.

</div>
</article>

<article class="doc-entry" id="v-domain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">domain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-domain" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L79" title="View source at line 79">Source</a></span></div>
<div class="doc-body">

The Domain attribute.

</div>
</article>

<article class="doc-entry" id="v-domain-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">domain-valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-domain-valid" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L570" title="View source at line 570">Source</a></span></div>
<div class="doc-body">

Whether a domain is a valid cookie domain: a host name (letters, digits, hyphens, labels of 1 to 63 bytes,
at least one letter, at most 255 bytes, an optional leading dot) or an IPv4 address.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

A readable description of an error.

</div>
</article>

<article class="doc-entry" id="v-expires">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">expires</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-expires" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L83" title="View source at line 83">Source</a></span></div>
<div class="doc-body">

The expiry in Unix seconds.

</div>
</article>

<article class="doc-entry" id="v-http-only">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">http-only</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-http-only" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

The HttpOnly attribute.

</div>
</article>

<article class="doc-entry" id="v-is-ipv4">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-ipv4</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-ipv4" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L594" title="View source at line 594">Source</a></span></div>
<div class="doc-body">

Whether text is a dotted-decimal IPv4 address (four fields of 0 to 255 without leading zeros).

</div>
</article>

<article class="doc-entry" id="v-max-age">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-age</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-max-age" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">

Max-Age: positive seconds, 0 for none, -1 for delete now.

</div>
</article>

<article class="doc-entry" id="v-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L63" title="View source at line 63">Source</a></span></div>
<div class="doc-body">

The name.

</div>
</article>

<article class="doc-entry" id="v-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a></code><span class="doc-sig-links"><a href="#v-new" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L59" title="View source at line 59">Source</a></span></div>
<div class="doc-body">

A cookie with only a name and value.

</div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a>)</code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Parse a Cookie header line into its name-value pairs; any malformed pair refuses the line.

</div>
</article>

<article class="doc-entry" id="v-parse-set">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-set</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a></code><span class="doc-sig-links"><a href="#v-parse-set" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L309" title="View source at line 309">Source</a></span></div>
<div class="doc-body">

Parse a Set-Cookie header line.

</div>
</article>

<article class="doc-entry" id="v-partitioned">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">partitioned</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-partitioned" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

The Partitioned attribute.

</div>
</article>

<article class="doc-entry" id="v-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-path" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L75" title="View source at line 75">Source</a></span></div>
<div class="doc-body">

The Path attribute.

</div>
</article>

<article class="doc-entry" id="v-quoted">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">quoted</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-quoted" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L71" title="View source at line 71">Source</a></span></div>
<div class="doc-body">

Whether the value was quoted.

</div>
</article>

<article class="doc-entry" id="v-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-raw" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

The raw Set-Cookie line.

</div>
</article>

<article class="doc-entry" id="v-raw-expires">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">raw-expires</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-raw-expires" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

The raw Expires text.

</div>
</article>

<article class="doc-entry" id="v-read">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a></code><span class="doc-sig-links"><a href="#v-read" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L291" title="View source at line 291">Source</a></span></div>
<div class="doc-body">

Read a Cookie header line leniently: malformed pairs are skipped; a non-empty filter keeps only that name.

</div>
</article>

<article class="doc-entry" id="v-same-site">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">same-site</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-SameSite" title="text/cookie.SameSite">SameSite</a></code><span class="doc-sig-links"><a href="#v-same-site" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

The SameSite attribute.

</div>
</article>

<article class="doc-entry" id="v-secure">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">secure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-secure" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

The Secure attribute.

</div>
</article>

<article class="doc-entry" id="v-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-string" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L627" title="View source at line 627">Source</a></span></div>
<div class="doc-body">

The cookie as a Set-Cookie value (empty when the name is invalid).

</div>
</article>

<article class="doc-entry" id="v-time-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">time-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-time-format" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L464" title="View source at line 464">Source</a></span></div>
<div class="doc-body">

Unix seconds as "Mon, 02 Jan 2006 15:04:05 GMT".

</div>
</article>

<article class="doc-entry" id="v-time-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">time-parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-time-parse" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L490" title="View source at line 490">Source</a></span></div>
<div class="doc-body">

Parse "Mon, 02 Jan 2006 15:04:05 MST" or "Mon, 02-Jan-2006 15:04:05 MST" to Unix seconds.

</div>
</article>

<article class="doc-entry" id="v-valid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">valid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Error" title="text/cookie.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-valid" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L669" title="View source at line 669">Source</a></span></div>
<div class="doc-body">

Check a cookie: a token name, an expiry from 1601 when set, value and path bytes, a valid domain, and Secure
when Partitioned.

</div>
</article>

<article class="doc-entry" id="v-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/cookie/#t-Cookie" title="text/cookie.Cookie">Cookie</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-value" title="Permalink">#</a><a href="/packages/stdlib/text/cookie/source/#L67" title="View source at line 67">Source</a></span></div>
<div class="doc-body">

The value.

</div>
</article>
