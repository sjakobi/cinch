# text/user

Pure Unix /etc/passwd and /etc/group parsers, user/group lookup tables, and supplementary group resolution.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import text/user</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/text/user/source/">View source</a><a href="/packages/search/?q=%2Btext/user">Search module</a><a href="/reference-sources/text/user.cinch" download="user.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure parsers and lookup functions for Unix user and group account databases.
Supports colon-delimited passwd and group files as well as Linux process status
identity records (`/proc/self/status`). All parsers are total, skip blank lines
and comments, tolerate CRLF line endings, and return structured values or named
`UserError` diagnostics without performing I/O.

</details>

<details class="doc-synopsis"><summary>Synopsis (27 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-GroupInfo">GroupInfo</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GroupInfo</strong></code></li><li><a class="syn-name" href="#t-Info">Info</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Info</strong></code></li><li><a class="syn-name" href="#t-ProcIdentity">ProcIdentity</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProcIdentity</strong></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-gid">gid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-group-gid">group-gid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-group-ids-in">group-ids-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-ids-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-group-members">group-members</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-group-name">group-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-home-dir">home-dir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">home-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-lookup-group-id-in">lookup-group-id-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-group-id-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code></li><li><a class="syn-name" href="#v-lookup-group-in">lookup-group-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-group-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code></li><li><a class="syn-name" href="#v-lookup-id-in">lookup-id-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-id-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li><li><a class="syn-name" href="#v-lookup-in">lookup-in</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li><li><a class="syn-name" href="#v-name">name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-parse-group">parse-group</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code></li><li><a class="syn-name" href="#v-parse-passwd">parse-passwd</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-passwd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li><li><a class="syn-name" href="#v-parse-proc-status">parse-proc-status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-proc-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a></code></li><li><a class="syn-name" href="#v-proc-effective-gid">proc-effective-gid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proc-effective-gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-proc-effective-uid">proc-effective-uid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proc-effective-uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-proc-real-gid">proc-real-gid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proc-real-gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-proc-real-uid">proc-real-uid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proc-real-uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-proc-supplementary-gids">proc-supplementary-gids</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">proc-supplementary-gids</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-shell">shell</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">shell</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-uid">uid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-username">username</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">username</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

Structured errors returned by user and group lookup operations.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-UnknownUserError"><code><strong class="tok-constructor">UnknownUserError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a></code><div class="doc-child-prose">No user account exists with the requested username.</div></li><li id="k-UnknownUserIdError"><code><strong class="tok-constructor">UnknownUserIdError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a></code><div class="doc-child-prose">No user account exists with the requested numeric user ID.</div></li><li id="k-UnknownGroupError"><code><strong class="tok-constructor">UnknownGroupError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a></code><div class="doc-child-prose">No group exists with the requested group name.</div></li><li id="k-UnknownGroupIdError"><code><strong class="tok-constructor">UnknownGroupIdError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a></code><div class="doc-child-prose">No group exists with the requested numeric group ID.</div></li><li id="k-IoError"><code><strong class="tok-constructor">IoError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a></code><div class="doc-child-prose">An underlying filesystem or process lookup error occurred.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/user/#instances">text/user</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-GroupInfo">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">GroupInfo</strong></code><span class="doc-sig-links"><a href="#t-GroupInfo" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L82" title="View source at line 82">Source</a></span></div>
<div class="doc-body">

A Unix group account record parsed from a group database entry.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-GroupInfo"><code><strong class="tok-constructor">GroupInfo</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><div class="doc-child-prose">Construct a group record with gid, group name, and member usernames.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/user/#instances">text/user</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-Info">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Info</strong></code><span class="doc-sig-links"><a href="#t-Info" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L36" title="View source at line 36">Source</a></span></div>
<div class="doc-body">

A Unix user account record parsed from an account database entry.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Info"><code><strong class="tok-constructor">Info</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><div class="doc-child-prose">Construct a user account record with uid, gid, username, primary display name, home directory, and login shell.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/user/#instances">text/user</a></span></li></ul></details>
</div>
</article>

<article class="doc-entry" id="t-ProcIdentity">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ProcIdentity</strong></code><span class="doc-sig-links"><a href="#t-ProcIdentity" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L162" title="View source at line 162">Source</a></span></div>
<div class="doc-body">

Process credential identifiers parsed from `/proc/self/status`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ProcIdentity"><code><strong class="tok-constructor">ProcIdentity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a></code><div class="doc-child-prose">Construct a process identity with real uid, effective uid, real gid, effective gid, and supplementary gids.</div></li></ul></div>
<details class="doc-instances"><summary>Instances (1)</summary><ul><li><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a></code> <span class="doc-inst-meta">implicit · <a href="/packages/stdlib/text/user/#instances">text/user</a></span></li></ul></details>
</div>
</article>

# Values

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L133" title="View source at line 133">Source</a></span></div>
<div class="doc-body">

Format a `UserError` as a human-readable diagnostic message.

</div>
</article>

<article class="doc-entry" id="v-gid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-gid" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L46" title="View source at line 46">Source</a></span></div>
<div class="doc-body">

Primary group identifier string for the user.

</div>
</article>

<article class="doc-entry" id="v-group-gid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-group-gid" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L87" title="View source at line 87">Source</a></span></div>
<div class="doc-body">

Numeric group identifier string.

</div>
</article>

<article class="doc-entry" id="v-group-ids-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-ids-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-group-ids-in" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L533" title="View source at line 533">Source</a></span></div>
<div class="doc-body">

Compute the deduplicated list of group IDs for a user against a parsed group table.
The list begins with the user's primary GID (when non-empty), followed by each group
GID whose explicit member list includes the user's username.

</div>
</article>

<article class="doc-entry" id="v-group-members">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-members</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-group-members" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L97" title="View source at line 97">Source</a></span></div>
<div class="doc-body">

Explicit supplementary member usernames listed in the group entry.

</div>
</article>

<article class="doc-entry" id="v-group-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-group-name" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L92" title="View source at line 92">Source</a></span></div>
<div class="doc-body">

Group name.

</div>
</article>

<article class="doc-entry" id="v-home-dir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">home-dir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-home-dir" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L61" title="View source at line 61">Source</a></span></div>
<div class="doc-body">

Absolute path to the user's home directory.

</div>
</article>

<article class="doc-entry" id="v-lookup-group-id-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-group-id-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><span class="doc-sig-links"><a href="#v-lookup-group-id-in" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L515" title="View source at line 515">Source</a></span></div>
<div class="doc-body">

Look up a group by exact numeric GID string within a parsed list of `GroupInfo` records.

</div>
</article>

<article class="doc-entry" id="v-lookup-group-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-group-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><span class="doc-sig-links"><a href="#v-lookup-group-in" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L507" title="View source at line 507">Source</a></span></div>
<div class="doc-body">

Look up a group by exact group name within a parsed list of `GroupInfo` records.

</div>
</article>

<article class="doc-entry" id="v-lookup-id-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-id-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-lookup-id-in" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L499" title="View source at line 499">Source</a></span></div>
<div class="doc-body">

Look up a user by exact numeric UID string within a parsed list of `UserInfo` records.

</div>
</article>

<article class="doc-entry" id="v-lookup-in">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-in</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-lookup-in" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L491" title="View source at line 491">Source</a></span></div>
<div class="doc-body">

Look up a user by exact username within a parsed list of `UserInfo` records.

</div>
</article>

<article class="doc-entry" id="v-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L56" title="View source at line 56">Source</a></span></div>
<div class="doc-body">

Primary display name extracted from the GECOS field before the first comma.

</div>
</article>

<article class="doc-entry" id="v-parse-group">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><span class="doc-sig-links"><a href="#v-parse-group" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L391" title="View source at line 391">Source</a></span></div>
<div class="doc-body">

Parse colon-delimited Unix `/etc/group` content into a list of `GroupInfo` records.
Skips blank lines, `#` comments, and malformed lines with fewer than 3 fields,
strips trailing `\r`, and splits the comma-delimited member list.

</div>
</article>

<article class="doc-entry" id="v-parse-passwd">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-passwd</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-parse-passwd" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L342" title="View source at line 342">Source</a></span></div>
<div class="doc-body">

Parse colon-delimited Unix `/etc/passwd` content into a list of `UserInfo` records.
Skips blank lines, `#` comments, and malformed lines with fewer than 6 fields,
strips trailing `\r`, and extracts the primary GECOS name before the first comma.

</div>
</article>

<article class="doc-entry" id="v-parse-proc-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-proc-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a></code><span class="doc-sig-links"><a href="#v-parse-proc-status" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L441" title="View source at line 441">Source</a></span></div>
<div class="doc-body">

Parse Linux `/proc/self/status` text for `Uid:`, `Gid:`, and `Groups:` lines.
Returns `None` if either `Uid:` or `Gid:` is absent or carries no numeric tokens.

</div>
</article>

<article class="doc-entry" id="v-proc-effective-gid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proc-effective-gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proc-effective-gid" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L182" title="View source at line 182">Source</a></span></div>
<div class="doc-body">

Effective group ID of the process.

</div>
</article>

<article class="doc-entry" id="v-proc-effective-uid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proc-effective-uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proc-effective-uid" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

Effective user ID of the process.

</div>
</article>

<article class="doc-entry" id="v-proc-real-gid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proc-real-gid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proc-real-gid" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Real group ID of the process.

</div>
</article>

<article class="doc-entry" id="v-proc-real-uid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proc-real-uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proc-real-uid" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L167" title="View source at line 167">Source</a></span></div>
<div class="doc-body">

Real user ID of the process.

</div>
</article>

<article class="doc-entry" id="v-proc-supplementary-gids">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">proc-supplementary-gids</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-proc-supplementary-gids" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L187" title="View source at line 187">Source</a></span></div>
<div class="doc-body">

Supplementary group IDs reported for the process.

</div>
</article>

<article class="doc-entry" id="v-shell">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">shell</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-shell" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L66" title="View source at line 66">Source</a></span></div>
<div class="doc-body">

Configured login shell path for the user, or empty when omitted.

</div>
</article>

<article class="doc-entry" id="v-uid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">uid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-uid" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L41" title="View source at line 41">Source</a></span></div>
<div class="doc-body">

Numeric user identifier string (for example, `"1000"`).

</div>
</article>

<article class="doc-entry" id="v-username">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">username</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-username" title="Permalink">#</a><a href="/packages/stdlib/text/user/source/#L51" title="View source at line 51">Source</a></span></div>
<div class="doc-body">

Login username for the user.

</div>
</article>

# Instances

Exported checked instances declared in this module. For law checking, see [rewrites and optimization](../../reference/12-rewrites-and-optimization.md).

<ul class="doc-module-instances">
<li id="i-Eq_GroupInfo"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code> <span class="doc-inst-meta">Implicit · <code>text/user.Eq_GroupInfo</code></span><div class="doc-child-prose">Structural equality for group account records.</div></li>
<li id="i-Eq_ProcIdentity"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-ProcIdentity" title="text/user.ProcIdentity">ProcIdentity</a></code> <span class="doc-inst-meta">Implicit · <code>text/user.Eq_ProcIdentity</code></span><div class="doc-child-prose">Structural equality for process identity records.</div></li>
<li id="i-Eq_UserError"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a></code> <span class="doc-inst-meta">Implicit · <code>text/user.Eq_UserError</code></span><div class="doc-child-prose">Structural equality for user lookup errors.</div></li>
<li id="i-Eq_UserInfo"><code><a class="doc-type-link tok-constructor" href="/packages/stdlib/relation/eq/#c-Eq" title="relation/eq.Eq">Eq</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code> <span class="doc-inst-meta">Implicit · <code>text/user.Eq_UserInfo</code></span><div class="doc-child-prose">Structural equality for user account records.</div></li>
</ul>
