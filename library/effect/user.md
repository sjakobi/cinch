# effect/user

Operating-system user and group lookups (current user, by name/UID/GID, supplementary group IDs) over prim/sys and effect/process.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import effect/user</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/effect/user/source/">View source</a><a href="/packages/search/?q=%2Beffect/user">Search module</a><a href="/reference-sources/effect/user.cinch" download="user.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [algebra/arithmetic](../algebra/arithmetic.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/path](../data/path.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/fs](fs.md), [effect/process](process.md), [prim/sys](../prim/sys.md), [relation/eq](../relation/eq.md), [relation/ord](../relation/ord.md), [text/user](../text/user.md).

<details class="doc-notes"><summary>Module notes</summary>

Effectful Unix user and group account lookups backed by system account files
and process identity records.
On Linux, current-user resolution reads `/proc/self/status` via streaming `Prim.Sys`
reads (avoiding `lseek` on procfs pseudo-files) and resolves the process UID against
`/etc/passwd`, falling back to `/proc/self/environ` synthesis when the UID is absent.
On platforms without `/proc/self/status`, current-user resolution falls back to
`Effect.Process` (`id` and `printenv`) paired with `/etc/passwd`.
Explicit-path variants allow hermetic testing against custom account files.

</details>

<details class="doc-synopsis" open><summary>Synopsis (11 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#v-current">current</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">current</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li><li><a class="syn-name" href="#v-group-ids">group-ids</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-ids</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-group-ids-in-file">group-ids-in-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">group-ids-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code></li><li><a class="syn-name" href="#v-lookup">lookup</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li><li><a class="syn-name" href="#v-lookup-group">lookup-group</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code></li><li><a class="syn-name" href="#v-lookup-group-id">lookup-group-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-group-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code></li><li><a class="syn-name" href="#v-lookup-group-id-in-file">lookup-group-id-in-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-group-id-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code></li><li><a class="syn-name" href="#v-lookup-group-in-file">lookup-group-in-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-group-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code></li><li><a class="syn-name" href="#v-lookup-id">lookup-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li><li><a class="syn-name" href="#v-lookup-id-in-file">lookup-id-in-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-id-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li><li><a class="syn-name" href="#v-lookup-in-file">lookup-in-file</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">lookup-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code></li></ul>
</details>

# Values

<article class="doc-entry" id="v-current">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">current</strong>: [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-current" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L470" title="View source at line 470">Source</a></span></div>
<div class="doc-body">

Return the current process's user account information.
On Linux, reads the process UID from `/proc/self/status` and looks it up in `/etc/passwd`,
falling back to `/proc/self/environ` synthesis when the UID is absent from `/etc/passwd`.
On platforms without `/proc/self/status`, falls back to `id` / `printenv` and `/etc/passwd`.

</div>
</article>

<article class="doc-entry" id="v-group-ids">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-ids</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-group-ids" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L506" title="View source at line 506">Source</a></span></div>
<div class="doc-body">

Return all deduplicated group IDs to which `info` belongs.
Reads `/etc/group` and, when `info` matches the current process's UID, merges
active supplementary group IDs reported by `/proc/self/status`.

</div>
</article>

<article class="doc-entry" id="v-group-ids-in-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">group-ids-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a>)</code><span class="doc-sig-links"><a href="#v-group-ids-in-file" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L554" title="View source at line 554">Source</a></span></div>
<div class="doc-body">

Return deduplicated group IDs for `info` computed strictly from an explicit group-format file path.

</div>
</article>

<article class="doc-entry" id="v-lookup">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-lookup" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L488" title="View source at line 488">Source</a></span></div>
<div class="doc-body">

Look up a user account by username in `/etc/passwd`.

</div>
</article>

<article class="doc-entry" id="v-lookup-group">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-group</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><span class="doc-sig-links"><a href="#v-lookup-group" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L496" title="View source at line 496">Source</a></span></div>
<div class="doc-body">

Look up a group by group name in `/etc/group`.

</div>
</article>

<article class="doc-entry" id="v-lookup-group-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-group-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><span class="doc-sig-links"><a href="#v-lookup-group-id" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L500" title="View source at line 500">Source</a></span></div>
<div class="doc-body">

Look up a group by numeric GID string in `/etc/group`.

</div>
</article>

<article class="doc-entry" id="v-lookup-group-id-in-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-group-id-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><span class="doc-sig-links"><a href="#v-lookup-group-id-in-file" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L546" title="View source at line 546">Source</a></span></div>
<div class="doc-body">

Look up a group by numeric GID string in an explicit group-format file path.

</div>
</article>

<article class="doc-entry" id="v-lookup-group-in-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-group-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-GroupInfo" title="text/user.GroupInfo">GroupInfo</a></code><span class="doc-sig-links"><a href="#v-lookup-group-in-file" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L538" title="View source at line 538">Source</a></span></div>
<div class="doc-body">

Look up a group by group name in an explicit group-format file path.

</div>
</article>

<article class="doc-entry" id="v-lookup-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-lookup-id" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L492" title="View source at line 492">Source</a></span></div>
<div class="doc-body">

Look up a user account by numeric UID string in `/etc/passwd`.

</div>
</article>

<article class="doc-entry" id="v-lookup-id-in-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-id-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-lookup-id-in-file" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L530" title="View source at line 530">Source</a></span></div>
<div class="doc-body">

Look up a user by numeric UID string in an explicit passwd-format file path.

</div>
</article>

<article class="doc-entry" id="v-lookup-in-file">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">lookup-in-file</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/path/#t-Path" title="data/path.Path">Path</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Error" title="text/user.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/user/#t-Info" title="text/user.Info">Info</a></code><span class="doc-sig-links"><a href="#v-lookup-in-file" title="Permalink">#</a><a href="/packages/stdlib/effect/user/source/#L522" title="View source at line 522">Source</a></span></div>
<div class="doc-body">

Look up a user by username in an explicit passwd-format file path.

</div>
</article>
