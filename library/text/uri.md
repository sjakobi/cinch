# text/uri

URI parsing, rendering, components, and validation/error vocabulary.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/uri</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/uri/source/">View source</a><a href="/packages/search/?q=%2Btext/uri">Search module</a><a href="/reference-sources/text/uri.cinch" download="uri.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/semigroup](../algebra/semigroup.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/char](../data/char.md), [data/ip-addr](../data/ip-addr.md), [data/list](../data/list.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [relation/eq](../relation/eq.md), [relation/ord](../relation/ord.md).

<details class="doc-notes"><summary>Module notes</summary>

Text.Uri: URI references (RFC 3986) as components, parsed, printed,
normalized and resolved.

A port of Ruby's `URI` (design/stdlib-parity-ruby.md, the networking
family: "`Net::HTTP`, `Socket`, `URI`, `IPAddr`, `Resolv`/DNS").
Ruby's `URI` is a class hierarchy with per-scheme subclasses and a
`parse` that can raise; here one record-free data type carries every
reference and the parse returns a named error.

Module scheme (design/base-library.md): `Text.*` is conversion to and
from String/Bytes, and a URI's whole job is the text form, so its home
is `Text.Uri`. Host classification is what pulls in `Data.IpAddr`:
a bracketed host is checked as an IPv6 literal at parse time
(`ipv6-parse`), and `uri-host-ip` reports the address a host names
when it names one. Identifiers are kebab-case per D106; the component
accessors keep the surface readable and the constructor is exported so
a caller can build a reference it did not parse (D143's surface rule
leaves a constructor out only when it carries an invariant, and a URI
reference has none beyond the percent rule, which `uri-to-string`
does not depend on).

The law shape (exercised in seed/tests/lib_uri_ipaddr.rs):
  parse/print round trip: `uri-to-string (uri-parse s)` is `s` for
    every reference `uri-parse` accepts, so printing never invents or
    drops structure;
  percent round trip: `uri-decode (uri-encode s)` is `Ok s` for every
    `String s`, non-ASCII included, over the documented unreserved
    set below;
  resolution: `uri-resolve` implements RFC 3986 section 5.2 with the
    dot-segment removal of section 5.2.4, so the section 5.4 normal
    and abnormal examples reproduce exactly. Where the RFC offers a
    choice, this is the strict-parser reading: `http:g` against the
    base resolves to `http:g`, never the non-strict `http://a/b/c/g`.

Named refusals (unproductions this module deliberately does not
implement; each is a named boundary, never a silent gap):
  `%`-encoding of the unreserved set only, and upper-case hex on
    output: `uri-encode` is not a general "escape everything" (see
    `unreserved` for the exact set);
  scheme-specific normalization beyond section 6.2.2 (no path case
    folding, no default-filename handling, no `http://x` -> `http://x/`):
    that is the scheme registry's business, not this module's;
  IRI support (RFC 3987): no conversion between an IRI and its URI
    form lives here. Non-ASCII text in the host or path is kept as
    written, the scheme is ASCII-only by `valid-scheme`, and
    `uri-decode` validates its result as UTF-8;
  `mailto:`-style opaque bodies and scheme-specific query grammars:
    the generic syntax keeps them as path and query text, never
    interpreted;
  HTML/XML entity escaping and other serializations: printing is the
    RFC 3986 text form, nothing else.

</details>

<details class="doc-synopsis" open><summary>Synopsis (17 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Uri">Uri</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Uri</strong></code></li><li><a class="syn-name" href="#v-decode">decode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-encode">encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-fragment">fragment</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-host">host</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-host-ip">host-ip</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">host-ip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ip-addr/#t-IpAddr" title="data/ip-addr.IpAddr">IpAddr</a></code></li><li><a class="syn-name" href="#v-normalize">normalize</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">normalize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a></code></li><li><a class="syn-name" href="#v-parse">parse</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a></code></li><li><a class="syn-name" href="#v-path">path</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-port">port</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-query">query</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-render-error">render-error</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-scheme">scheme</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-to-string">to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-uri-resolve">uri-resolve</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uri-resolve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a></code></li><li><a class="syn-name" href="#v-userinfo">userinfo</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L127" title="View source at line 127">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BadPercentEscape"><code><strong class="tok-constructor">BadPercentEscape</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a></code></li><li id="k-BadScheme"><code><strong class="tok-constructor">BadScheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a></code></li><li id="k-BadPort"><code><strong class="tok-constructor">BadPort</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a></code></li><li id="k-BadIpv6Host"><code><strong class="tok-constructor">BadIpv6Host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a></code></li><li id="k-BadUtf8"><code><strong class="tok-constructor">BadUtf8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Uri">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Uri</strong></code><span class="doc-sig-links"><a href="#t-Uri" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L91" title="View source at line 91">Source</a></span></div>
<div class="doc-body">
<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MkUri"><code><strong class="tok-constructor">MkUri</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-decode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-decode" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L259" title="View source at line 259">Source</a></span></div>
</article>

<article class="doc-entry" id="v-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-encode" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L243" title="View source at line 243">Source</a></span></div>
</article>

<article class="doc-entry" id="v-fragment">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">fragment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-fragment" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L118" title="View source at line 118">Source</a></span></div>
</article>

<article class="doc-entry" id="v-host">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">host</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-host" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L102" title="View source at line 102">Source</a></span></div>
</article>

<article class="doc-entry" id="v-host-ip">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">host-ip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/ip-addr/#t-IpAddr" title="data/ip-addr.IpAddr">IpAddr</a></code><span class="doc-sig-links"><a href="#v-host-ip" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L585" title="View source at line 585">Source</a></span></div>
<div class="doc-body">

The address a host names, when it names one: a bracketed literal is
an IPv6 address, a bare host that parses as IPv4 is one, and any
other host (a registered name, or an unbracketed IPv6) is `None`.

</div>
</article>

<article class="doc-entry" id="v-normalize">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">normalize</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a></code><span class="doc-sig-links"><a href="#v-normalize" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L546" title="View source at line 546">Source</a></span></div>
</article>

<article class="doc-entry" id="v-parse">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a></code><span class="doc-sig-links"><a href="#v-parse" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L298" title="View source at line 298">Source</a></span></div>
</article>

<article class="doc-entry" id="v-path">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">path</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-path" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L110" title="View source at line 110">Source</a></span></div>
</article>

<article class="doc-entry" id="v-port">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-port" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L106" title="View source at line 106">Source</a></span></div>
</article>

<article class="doc-entry" id="v-query">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">query</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-query" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L114" title="View source at line 114">Source</a></span></div>
</article>

<article class="doc-entry" id="v-render-error">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Error" title="text/uri.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-error" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L134" title="View source at line 134">Source</a></span></div>
</article>

<article class="doc-entry" id="v-scheme">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-scheme" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L94" title="View source at line 94">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-to-string" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L455" title="View source at line 455">Source</a></span></div>
</article>

<article class="doc-entry" id="v-uri-resolve">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uri-resolve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a></code><span class="doc-sig-links"><a href="#v-uri-resolve" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L656" title="View source at line 656">Source</a></span></div>
</article>

<article class="doc-entry" id="v-userinfo">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">userinfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/uri/#t-Uri" title="text/uri.Uri">Uri</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-userinfo" title="Permalink">#</a><a href="/packages/stdlib/text/uri/source/#L98" title="View source at line 98">Source</a></span></div>
</article>
