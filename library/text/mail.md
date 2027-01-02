# text/mail

Parse and format RFC 5322 mail addresses, read message header blocks and parse header dates, with SIMD atom scanning.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/mail</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/mail/source/">View source</a><a href="/packages/search/?q=%2Btext/mail">Search module</a><a href="/reference-sources/text/mail.cinch" download="mail.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/ip-addr](../data/ip-addr.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [data/time/offset](../data/time/offset.md), [data/time/timestamp](../data/time/timestamp.md), [data/wide](../data/wide.md), [text/mime](mime.md), [text/show](show.md), [text/text-proto](text-proto.md), [text/time/rfc2822](time/rfc2822.md).

<details class="doc-notes"><summary>Module notes</summary>

Internet mail messages (RFC 5322): header blocks, mailbox addresses and dates.
Addresses parse as RFC 5322 address lists, including groups, comments,
quoted strings, domain literals holding IP addresses, UTF-8 text (RFC 6532)
and RFC 2047 encoded words in display names (UTF-8, ISO-8859-1 and US-ASCII
charsets). An address is tried first as a bare addr-spec, optionally followed
by a comment that becomes its display name, then as a phrase and an angle
address. Empty list entries are skipped, as the obsolete syntax permits.
Formatting quotes local parts and display names only where needed and encodes
non-ASCII names as encoded words. Runs of atom and quoted-string text are
scanned sixteen bytes at a time; non-ASCII bytes fall to a scalar path that
validates UTF-8. Header blocks are read without the stricter field-name rules
of HTTP, and dates accept the obsolete forms of RFC 5322.

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Address">Address</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Address</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Message">Message</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Message</strong></code></li><li><a class="syn-name" href="#v-address-name">address-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">address-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-address-to-string">address-to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">address-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-header-address-list">header-address-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-address-list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a>)</code></li><li><a class="syn-name" href="#v-header-date">header-date</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code></li><li><a class="syn-name" href="#v-header-get">header-get</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">header-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-mail-address">mail-address</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mail-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a></code></li><li><a class="syn-name" href="#v-mail-address-spec">mail-address-spec</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mail-address-spec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-message-body">message-body</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">message-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-message-header">message-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">message-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code></li><li><a class="syn-name" href="#v-parse-address">parse-address</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a></code></li><li><a class="syn-name" href="#v-parse-address-bytes">parse-address-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-address-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a></code></li><li><a class="syn-name" href="#v-parse-address-list">parse-address-list</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-address-list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a>)</code></li><li><a class="syn-name" href="#v-parse-address-list-bytes">parse-address-list-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-address-list-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a>)</code></li><li><a class="syn-name" href="#v-parse-date">parse-date</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code></li><li><a class="syn-name" href="#v-read-message">read-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">read-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Address">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Address</strong></code><span class="doc-sig-links"><a href="#t-Address" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

A mailbox: a display name (possibly empty) and an addr-spec "local@domain".

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Address"><code><strong class="tok-constructor">Address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a></code><div class="doc-child-prose">The display name, then the addr-spec.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L60" title="View source at line 60">Source</a></span></div>
<div class="doc-body">

Why an address, header block or date was rejected.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NoAddress"><code><strong class="tok-constructor">NoAddress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">Nothing but white space where an address was expected.</div></li><li id="k-ExpectedComma"><code><strong class="tok-constructor">ExpectedComma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">An address is followed by something other than a comma.</div></li><li id="k-ExpectedSingleAddress"><code><strong class="tok-constructor">ExpectedSingleAddress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A single address was expected but more input follows it.</div></li><li id="k-EmptyGroup"><code><strong class="tok-constructor">EmptyGroup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A single address was expected but the input is an empty group.</div></li><li id="k-GroupWithMultipleAddresses"><code><strong class="tok-constructor">GroupWithMultipleAddresses</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A single address was expected but the input is a group of several.</div></li><li id="k-MissingAtOrAngleAddress"><code><strong class="tok-constructor">MissingAtOrAngleAddress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A dot-atom with neither an @ nor an angle address (perhaps a missing domain).</div></li><li id="k-NoAngleAddress"><code><strong class="tok-constructor">NoAngleAddress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A display name not followed by an angle address.</div></li><li id="k-UnclosedAngleAddress"><code><strong class="tok-constructor">UnclosedAngleAddress</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">An angle address without its closing &quot;&gt;&quot;.</div></li><li id="k-BadComment"><code><strong class="tok-constructor">BadComment</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A parenthesized comment is not closed.</div></li><li id="k-NoAddrSpec"><code><strong class="tok-constructor">NoAddrSpec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">An addr-spec was expected but the input ended.</div></li><li id="k-EmptyQuotedLocalPart"><code><strong class="tok-constructor">EmptyQuotedLocalPart</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">The quoted local part is empty or malformed.</div></li><li id="k-MissingAtInAddrSpec"><code><strong class="tok-constructor">MissingAtInAddrSpec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">The local part is not followed by an @.</div></li><li id="k-NoDomain"><code><strong class="tok-constructor">NoDomain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">The @ is not followed by a domain.</div></li><li id="k-InvalidAtom"><code><strong class="tok-constructor">InvalidAtom</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">An atom was expected but none of its characters are present.</div></li><li id="k-LeadingDot"><code><strong class="tok-constructor">LeadingDot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A dot-atom begins with a dot.</div></li><li id="k-DoubleDot"><code><strong class="tok-constructor">DoubleDot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A dot-atom holds two dots in a row.</div></li><li id="k-TrailingDot"><code><strong class="tok-constructor">TrailingDot</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A dot-atom ends with a dot.</div></li><li id="k-InvalidUtf8"><code><strong class="tok-constructor">InvalidUtf8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">The text is not valid UTF-8 at this byte offset.</div></li><li id="k-UnclosedQuotedString"><code><strong class="tok-constructor">UnclosedQuotedString</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A quoted string is not closed.</div></li><li id="k-BadQuotedCharacter"><code><strong class="tok-constructor">BadQuotedCharacter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A quoted string holds a character it may not, at this byte offset.</div></li><li id="k-UnclosedDomainLiteral"><code><strong class="tok-constructor">UnclosedDomainLiteral</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A domain literal is not closed.</div></li><li id="k-BadDomainLiteralCharacter"><code><strong class="tok-constructor">BadDomainLiteralCharacter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A domain literal holds a character it may not, at this byte offset.</div></li><li id="k-InvalidDomainLiteral"><code><strong class="tok-constructor">InvalidDomainLiteral</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A domain literal does not hold an IPv4 or IPv6 address.</div></li><li id="k-MissingWordInPhrase"><code><strong class="tok-constructor">MissingWordInPhrase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A display name was expected; the error that stopped its first word.</div></li><li id="k-UnknownCharset"><code><strong class="tok-constructor">UnknownCharset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">An encoded word names a charset this module does not convert.</div></li><li id="k-HeaderNotPresent"><code><strong class="tok-constructor">HeaderNotPresent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">The requested header field is absent or empty.</div></li><li id="k-MalformedInitialLine"><code><strong class="tok-constructor">MalformedInitialLine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">The header block begins with a continuation line.</div></li><li id="k-MalformedHeaderLine"><code><strong class="tok-constructor">MalformedHeaderLine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A header line has no colon; its byte offset.</div></li><li id="k-EmptyMessage"><code><strong class="tok-constructor">EmptyMessage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">The input ends before a header field or the blank line that ends the header block.</div></li><li id="k-BareCarriageReturn"><code><strong class="tok-constructor">BareCarriageReturn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A date holds a carriage return not followed by a line feed.</div></li><li id="k-DateSyntax"><code><strong class="tok-constructor">DateSyntax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/time/rfc2822/#t-Error" title="text/time/rfc2822.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a></code><div class="doc-child-prose">A date does not parse.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Message">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Message</strong></code><span class="doc-sig-links"><a href="#t-Message" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L619" title="View source at line 619">Source</a></span></div>
<div class="doc-body">

A message: its header fields and the body bytes after the blank line.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Message"><code><strong class="tok-constructor">Message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a></code><div class="doc-child-prose">The header, then the body.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-address-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">address-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-address-name" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

The display name, empty when there is none.

</div>
</article>

<article class="doc-entry" id="v-address-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">address-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-address-to-string" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L528" title="View source at line 528">Source</a></span></div>
<div class="doc-body">

Format an address as "&lt;local@domain>" or "name &lt;local@domain>". The local part is quoted unless it is
a valid dot-atom; a printable ASCII name is quoted, and any other name becomes UTF-8 encoded words
(Base64 when the name holds characters an encoded word in a phrase may not, Q encoding otherwise).

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L125" title="View source at line 125">Source</a></span></div>
<div class="doc-body">

Render an error.

</div>
</article>

<article class="doc-entry" id="v-header-address-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-address-list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a>)</code><span class="doc-sig-links"><a href="#v-header-address-list" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L711" title="View source at line 711">Source</a></span></div>
<div class="doc-body">

A field's value parsed as an address list.

</div>
</article>

<article class="doc-entry" id="v-header-date">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code><span class="doc-sig-links"><a href="#v-header-date" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L705" title="View source at line 705">Source</a></span></div>
<div class="doc-body">

The message's Date field, parsed.

</div>
</article>

<article class="doc-entry" id="v-header-get">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">header-get</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-header-get" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L699" title="View source at line 699">Source</a></span></div>
<div class="doc-body">

The first value of a header field, empty when absent.

</div>
</article>

<article class="doc-entry" id="v-mail-address">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mail-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a></code><span class="doc-sig-links"><a href="#v-mail-address" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Make an address from a display name and an addr-spec.

</div>
</article>

<article class="doc-entry" id="v-mail-address-spec">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mail-address-spec</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-mail-address-spec" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

The addr-spec.

</div>
</article>

<article class="doc-entry" id="v-message-body">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">message-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-message-body" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L628" title="View source at line 628">Source</a></span></div>
<div class="doc-body">

The body bytes.

</div>
</article>

<article class="doc-entry" id="v-message-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">message-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/text-proto/#t-MimeHeader" title="text/text-proto.MimeHeader">MimeHeader</a></code><span class="doc-sig-links"><a href="#v-message-header" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L624" title="View source at line 624">Source</a></span></div>
<div class="doc-body">

The header fields.

</div>
</article>

<article class="doc-entry" id="v-parse-address">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a></code><span class="doc-sig-links"><a href="#v-parse-address" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Parse exactly one address (a group is accepted when it holds exactly one).

</div>
</article>

<article class="doc-entry" id="v-parse-address-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-address-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a></code><span class="doc-sig-links"><a href="#v-parse-address-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Parse exactly one address from raw header bytes, which need not be valid UTF-8 (invalid sequences are errors).

</div>
</article>

<article class="doc-entry" id="v-parse-address-list">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-address-list</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a>)</code><span class="doc-sig-links"><a href="#v-parse-address-list" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Parse a comma-separated address list; groups contribute their members.

</div>
</article>

<article class="doc-entry" id="v-parse-address-list-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-address-list-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Address" title="text/mail.Address">Address</a>)</code><span class="doc-sig-links"><a href="#v-parse-address-list-bytes" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L201" title="View source at line 201">Source</a></span></div>
<div class="doc-body">

Parse an address list from raw header bytes, which need not be valid UTF-8 (invalid sequences are errors).

</div>
</article>

<article class="doc-entry" id="v-parse-date">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-date</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/timestamp/#t-Timestamp" title="data/time/timestamp.Timestamp">Timestamp</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/time/offset/#t-Offset" title="data/time/offset.Offset">Offset</a>)</code><span class="doc-sig-links"><a href="#v-parse-date" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L598" title="View source at line 598">Source</a></span></div>
<div class="doc-body">

Parse a header date: line breaks (CR LF) are removed first, a lone CR is rejected, and the date may use
the obsolete forms (comments, two- and three-digit years, North American zone names).

</div>
</article>

<article class="doc-entry" id="v-read-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">read-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Error" title="text/mail.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/mail/#t-Message" title="text/mail.Message">Message</a></code><span class="doc-sig-links"><a href="#v-read-message" title="Permalink">#</a><a href="/packages/stdlib/text/mail/source/#L634" title="View source at line 634">Source</a></span></div>
<div class="doc-body">

Read a message: header lines (folded continuation lines joined by one space) up to a blank line or the
end of the input, then the body. Input that ends before any field or blank line is an empty message. Field names are canonicalized but not otherwise restricted; a field with
an empty name is skipped, and leading blanks are removed from values.

</div>
</article>
