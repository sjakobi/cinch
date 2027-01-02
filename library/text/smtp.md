# text/smtp

SMTP without a connection: reply state machine, command validation, extensions, dot-stuffing and PLAIN/CRAM-MD5 exchanges.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/smtp</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/smtp/source/">View source</a><a href="/packages/search/?q=%2Btext/smtp">Search module</a><a href="/reference-sources/text/smtp.cinch" download="smtp.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/base64](base64.md), [text/hex](hex.md), [text/md5](md5.md), [text/show](show.md).

<details class="doc-notes"><summary>Module notes</summary>

The SMTP protocol without a connection (RFC 5321, with the AUTH extension's PLAIN and CRAM-MD5
mechanisms): reply reading, command lines, extension lists, the message body's transparency
encoding and authentication exchanges. Effect.Smtp runs these over a socket.

A reply is read one line at a time through an explicit state machine: a three-digit code followed by a
space ends a reply and a hyphen continues it; continuation lines join the message with newlines, a line
with another code (or none) joins it whole, and a reply whose first code is not the expected one becomes
an error carrying the complete message. The body encoding is a four-state machine: line ends become CR LF,
a dot that starts a line is doubled, and the body is closed with CR LF "." CR LF. Commands refuse
arguments that contain CR or LF, so no argument can inject a second command.

</details>

<details class="doc-synopsis"><summary>Synopsis (19 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Auth">Auth</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Auth</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Reply">Reply</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reply</strong></code></li><li><a class="syn-name" href="#t-ReplyReader">ReplyReader</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReplyReader</strong></code></li><li><a class="syn-name" href="#t-ReplyStep">ReplyStep</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReplyStep</strong></code></li><li><a class="syn-name" href="#v-auth-mechanisms">auth-mechanisms</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">auth-mechanisms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-auth-next">auth-next</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">auth-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Auth" title="text/smtp.Auth">Auth</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-auth-start">auth-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">auth-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Auth" title="text/smtp.Auth">Auth</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-dot-encode">dot-encode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">dot-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-extension-lookup">extension-lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">extension-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-extensions">extensions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-is-localhost">is-localhost</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-localhost</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-reply-code">reply-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reply-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Reply" title="text/smtp.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-reply-line">reply-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reply-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyReader" title="text/smtp.ReplyReader">ReplyReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyStep" title="text/smtp.ReplyStep">ReplyStep</a></code></li><li><a class="syn-name" href="#v-reply-message">reply-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reply-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Reply" title="text/smtp.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-reply-reader">reply-reader</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">reply-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyReader" title="text/smtp.ReplyReader">ReplyReader</a></code></li><li><a class="syn-name" href="#v-strip-line">strip-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">strip-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-validate-line">validate-line</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">validate-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Auth">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Auth</strong></code><span class="doc-sig-links"><a href="#t-Auth" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L349" title="View source at line 349">Source</a></span></div>
<div class="doc-body">

A way to authenticate.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PlainAuth"><code><strong class="tok-constructor">PlainAuth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Auth" title="text/smtp.Auth">Auth</a></code><div class="doc-child-prose">PLAIN (RFC 4616): authorization identity, user, password, and the host the client must be connected to.</div></li><li id="k-CramMd5Auth"><code><strong class="tok-constructor">CramMd5Auth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Auth" title="text/smtp.Auth">Auth</a></code><div class="doc-child-prose">CRAM-MD5 (RFC 2195): user and shared secret.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Why an SMTP exchange failed.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SmtpReplyError"><code><strong class="tok-constructor">SmtpReplyError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">The server replied with an unexpected code; the message has every line of the reply.</div></li><li id="k-SmtpProtocolError"><code><strong class="tok-constructor">SmtpProtocolError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">The server sent a line that is not a reply (&quot;short response: ...&quot; or &quot;invalid response code: ...&quot;).</div></li><li id="k-SmtpEof"><code><strong class="tok-constructor">SmtpEof</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">The connection ended before a complete reply.</div></li><li id="k-SmtpNetError"><code><strong class="tok-constructor">SmtpNetError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">The socket failed; the text describes how.</div></li><li id="k-SmtpBadLine"><code><strong class="tok-constructor">SmtpBadLine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">An argument contains CR or LF.</div></li><li id="k-SmtpAuthRefused"><code><strong class="tok-constructor">SmtpAuthRefused</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">The client refused to authenticate (an unencrypted remote server, the wrong host, or a challenge the mechanism cannot answer); the text says which.</div></li><li id="k-SmtpHelloTooLate"><code><strong class="tok-constructor">SmtpHelloTooLate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">Hello was asked for after other commands had already greeted the server.</div></li><li id="k-SmtpNoAuth"><code><strong class="tok-constructor">SmtpNoAuth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">The server does not offer authentication.</div></li><li id="k-SmtpBadChallenge"><code><strong class="tok-constructor">SmtpBadChallenge</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">A server challenge is not valid base64.</div></li><li id="k-SmtpClosed"><code><strong class="tok-constructor">SmtpClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a></code><div class="doc-child-prose">The client has already quit or closed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Reply">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Reply</strong></code><span class="doc-sig-links"><a href="#t-Reply" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

A complete reply: its code and its message lines joined by newlines.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Reply"><code><strong class="tok-constructor">Reply</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Reply" title="text/smtp.Reply">Reply</a></code><div class="doc-child-prose">Code and message.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-ReplyReader">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReplyReader</strong></code><span class="doc-sig-links"><a href="#t-ReplyReader" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L109" title="View source at line 109">Source</a></span></div>
<div class="doc-body">

Reading a reply: before its first line (with the expected code: 0 accepts any, one or two digits match a
prefix), or within a multi-line reply (code, message so far, and whether the first code was unexpected).

</div>
</article>

<article class="doc-entry" id="t-ReplyStep">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ReplyStep</strong></code><span class="doc-sig-links"><a href="#t-ReplyStep" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L116" title="View source at line 116">Source</a></span></div>
<div class="doc-body">

What one line does to a reply in progress.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-NeedLine"><code><strong class="tok-constructor">NeedLine</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyReader" title="text/smtp.ReplyReader">ReplyReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyStep" title="text/smtp.ReplyStep">ReplyStep</a></code><div class="doc-child-prose">The reply continues; feed the next line.</div></li><li id="k-Done"><code><strong class="tok-constructor">Done</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Reply" title="text/smtp.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyStep" title="text/smtp.ReplyStep">ReplyStep</a></code><div class="doc-child-prose">The reply is complete, or failed.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-auth-mechanisms">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">auth-mechanisms</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-auth-mechanisms" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L265" title="View source at line 265">Source</a></span></div>
<div class="doc-body">

The authentication mechanisms an extension list offers (the AUTH keyword's space-separated parameters).

</div>
</article>

<article class="doc-entry" id="v-auth-next">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">auth-next</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Auth" title="text/smtp.Auth">Auth</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-auth-next" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L372" title="View source at line 372">Source</a></span></div>
<div class="doc-body">

Answer a server message (decoded) that is a challenge when more is set: the next response, or None when the
exchange is complete on this side.

</div>
</article>

<article class="doc-entry" id="v-auth-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">auth-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Auth" title="text/smtp.Auth">Auth</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-auth-start" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

Start an exchange with a server (its name and whether the connection is encrypted): the mechanism and the
initial response (empty when the mechanism sends none).

</div>
</article>

<article class="doc-entry" id="v-dot-encode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">dot-encode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-dot-encode" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L290" title="View source at line 290">Source</a></span></div>
<div class="doc-body">

The transparency encoding of a message body: a lone LF becomes CR LF, a dot that starts a line is doubled,
and the end-of-data line follows (after a CR LF unless the body already ends with one).

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

The error's text: replies as "%03d message", the rest as the protocol's standard wording.

</div>
</article>

<article class="doc-entry" id="v-extension-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">extension-lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-extension-lookup" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

The parameters of an extension keyword (compared after upper-casing the query).

</div>
</article>

<article class="doc-entry" id="v-extensions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-extensions" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L204" title="View source at line 204">Source</a></span></div>
<div class="doc-body">

The extensions of an EHLO reply: each line after the first as (keyword, parameters), latest first so a
repeated keyword's last parameters win.

</div>
</article>

<article class="doc-entry" id="v-is-localhost">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-localhost</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-localhost" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L357" title="View source at line 357">Source</a></span></div>
<div class="doc-body">

Whether a server name is the local machine.

</div>
</article>

<article class="doc-entry" id="v-reply-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reply-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Reply" title="text/smtp.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-reply-code" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

The reply code.

</div>
</article>

<article class="doc-entry" id="v-reply-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reply-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyReader" title="text/smtp.ReplyReader">ReplyReader</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyStep" title="text/smtp.ReplyStep">ReplyStep</a></code><span class="doc-sig-links"><a href="#v-reply-line" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L134" title="View source at line 134">Source</a></span></div>
<div class="doc-body">

Feed one line (without its line end) to a reply in progress.

</div>
</article>

<article class="doc-entry" id="v-reply-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reply-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Reply" title="text/smtp.Reply">Reply</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-reply-message" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L104" title="View source at line 104">Source</a></span></div>
<div class="doc-body">

The reply message.

</div>
</article>

<article class="doc-entry" id="v-reply-reader">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">reply-reader</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-ReplyReader" title="text/smtp.ReplyReader">ReplyReader</a></code><span class="doc-sig-links"><a href="#v-reply-reader" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L123" title="View source at line 123">Source</a></span></div>
<div class="doc-body">

A reader for a reply with an expected code.

</div>
</article>

<article class="doc-entry" id="v-strip-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">strip-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-strip-line" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L184" title="View source at line 184">Source</a></span></div>
<div class="doc-body">

A received line without its LF and a CR before it.

</div>
</article>

<article class="doc-entry" id="v-validate-line">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">validate-line</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/smtp/#t-Error" title="text/smtp.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-validate-line" title="Permalink">#</a><a href="/packages/stdlib/text/smtp/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Refuse a command argument that contains CR or LF.

</div>
</article>
