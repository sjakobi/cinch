# net/http/uring

A share-nothing HTTP/1.1 server worker over Linux io_uring.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/uring</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/uring/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/uring">Search module</a><a href="/reference-sources/net/http/uring.cinch" download="uring.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [crypto/tls](../../crypto/tls.md), [data/array](../../data/array.md), [data/bool](../../data/bool.md), [data/bytes](../../data/bytes.md), [data/bytes/word](../../data/bytes/word.md), [data/core](../../data/core.md), [data/list](../../data/list.md), [data/machine](../../data/machine.md), [data/nat](../../data/nat.md), [data/option](../../data/option.md), [data/result](../../data/result.md), [data/string](../../data/string.md), [effect/concurrent/mvar](../../effect/concurrent/mvar.md), [effect/random](../../effect/random.md), [engine/mem/dma-pool](../../engine/mem/dma-pool.md), [engine/reactor/linux](../../engine/reactor/linux.md), [engine/timer](../../engine/timer.md), [engine/types](../../engine/types.md), [net/http/router](router.md), [net/http/types](types.md), [net/http/v1/conn](v1/conn.md), [net/http/v1/parser](v1/parser.md), [net/tls/fast](../tls/fast.md), [prim/atomic](../../prim/atomic.md), [prim/sys/io/linux](../../prim/sys/io/linux.md).

<details class="doc-notes"><summary>Module notes</summary>

Share-nothing HTTP/1.1 server worker over Linux `io_uring` (`Net.Http.Uring`).

One worker owns one ring, one `SO_REUSEPORT` listener, one provided-buffer
ring and one connection table, and never shares any of them. A program runs
one worker per core; the kernel spreads connections over the listeners.

The request path is the rest of the HTTP stack, unchanged:
  * `Net.Http.V1.Conn.h1-conn-step-dma` parses each request in the receive
    buffer the kernel filled and steps the connection state machine;
  * `Net.Http.Router.router-match-dma` resolves the route;
  * the `Net.Http.V1.Conn` serializers write the response.

What this module adds is the I/O schedule:
  * multishot accept, so a listener is armed once;
  * multishot receive into a provided-buffer ring, so a connection is armed
    once and the kernel picks the buffer;
  * one `send` per connection per batch of pipelined requests;
  * one `io_uring_enter` per loop turn, which submits everything queued and
    waits for the next completions.

A route's response head is rendered once per second (when the `Date:` header
changes) into an image, and a keep-alive request to that route is answered by
copying the image. Requests that close the connection, miss the router or
fail to parse take the serializers directly. A body too large for the image
is streamed from the memory it was loaded into.

With a `UringTls` the worker terminates TLS 1.3 itself. The handshake is
`Net.Tls.Fast`'s server state machine fed from the receive buffers; once it
completes, records are opened in place in the buffer the kernel filled and
a send batches records of at most 16,384 plaintext bytes each. A partial
send resubmits the sealed suffix without advancing the TLS sequence again.

Nothing on the request path allocates. Connection state lives in one slab
mapped when the worker is made; only a handshake in progress is a heap value.

</details>

<details class="doc-synopsis" open><summary>Synopsis (12 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Tls">Tls</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Tls</strong></code></li><li><a class="syn-name" href="#t-Worker">Worker</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Worker</strong></code></li><li><a class="syn-name" href="#v-max-connections">max-connections</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-connections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-max-routes">max-routes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-routes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-tls-new">tls-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tls-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Tls" title="net/http/uring.Tls">Tls</a></code></li><li><a class="syn-name" href="#v-worker-asset">worker-asset</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">worker-asset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-worker-connections">worker-connections</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">worker-connections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-worker-new">worker-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">worker-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a></code></li><li><a class="syn-name" href="#v-worker-requests">worker-requests</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">worker-requests</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-worker-route">worker-route</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">worker-route</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-worker-run">worker-run</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">worker-run</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li><li><a class="syn-name" href="#v-worker-run-tls">worker-run-tls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">worker-run-tls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Tls" title="net/http/uring.Tls">Tls</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Tls">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Tls</strong></code><span class="doc-sig-links"><a href="#t-Tls" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L837" title="View source at line 837">Source</a></span></div>
<div class="doc-body">

What a TLS-terminating worker needs beyond the worker itself: the server
configuration and one handshake cell per connection slot.

</div>
</article>

<article class="doc-entry" id="t-Worker">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Worker</strong></code><span class="doc-sig-links"><a href="#t-Worker" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L269" title="View source at line 269">Source</a></span></div>
<div class="doc-body">

One worker: a ring, a listener and everything its connections need.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Worker"><code><strong class="tok-constructor">Worker</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/linux/#t-Reactor" title="engine/reactor/linux.Reactor">Reactor</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">slab</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">reactor</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/reactor/linux/#t-Reactor" title="engine/reactor/linux.Reactor">Reactor</a></code></li><li><code><span class="tok-variable">router</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a></code></li><li><code><span class="tok-variable">clock</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/timer/#t-CoarseClockCache" title="engine/timer.CoarseClockCache">CoarseClockCache</a></code></li><li><code><span class="tok-variable">pool</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/mem/dma-pool/#t-DmaPool" title="engine/mem/dma-pool.DmaPool">DmaPool</a></code></li><li><code><span class="tok-variable">ring</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><code><span class="tok-variable">listen</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-Fd" title="engine/types.Fd">Fd</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-max-connections">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-connections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-connections" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Connections one worker tracks. Descriptors at or above this are refused.

</div>
</article>

<article class="doc-entry" id="v-max-routes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-routes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-max-routes" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L100" title="View source at line 100">Source</a></span></div>
<div class="doc-body">

Route handler identifiers run from 1 to `uring-max-routes - 1`.

</div>
</article>

<article class="doc-entry" id="v-tls-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tls-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Tls" title="net/http/uring.Tls">Tls</a></code><span class="doc-sig-links"><a href="#v-tls-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L848" title="View source at line 848">Source</a></span></div>
<div class="doc-body">

TLS state for one worker serving `config`, which must carry a certificate.

</div>
</article>

<article class="doc-entry" id="v-worker-asset">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">worker-asset</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-worker-asset" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L491" title="View source at line 491">Source</a></span></div>
<div class="doc-body">

Bind route handler `id` to a `200` response whose body is `body`, copied
once into memory the worker owns. `extra` is zero or more complete header
lines, each ending in CRLF (an `ETag`, a `Last-Modified`), sent with every
response. False when `id` is out of range, the body is 4 GiB or more, or
memory is short.

</div>
</article>

<article class="doc-entry" id="v-worker-connections">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">worker-connections</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-worker-connections" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L1089" title="View source at line 1089">Source</a></span></div>
<div class="doc-body">

Connections this worker has accepted.

</div>
</article>

<article class="doc-entry" id="v-worker-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">worker-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/router/#t-Frozen" title="net/http/router.Frozen">Frozen</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/types/#t-IoError" title="engine/types.IoError">IoError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a></code><span class="doc-sig-links"><a href="#v-worker-new" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L1043" title="View source at line 1043">Source</a></span></div>
<div class="doc-body">

Make a worker listening on `port`. Every worker of a server passes the same
port; `SO_REUSEPORT` gives each its own accept queue.

</div>
</article>

<article class="doc-entry" id="v-worker-requests">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">worker-requests</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-worker-requests" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L1085" title="View source at line 1085">Source</a></span></div>
<div class="doc-body">

Requests this worker has answered.

</div>
</article>

<article class="doc-entry" id="v-worker-route">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">worker-route</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-worker-route" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Bind route handler `id` (`1 .. uring-max-routes - 1`, the identifier the
router returns) to a fixed response held in the worker's string pool. False
when `id` is out of range or the pool is full.

</div>
</article>

<article class="doc-entry" id="v-worker-run">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">worker-run</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-worker-run" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L1076" title="View source at line 1076">Source</a></span></div>
<div class="doc-body">

Serve plain HTTP until the ring fails. Returns the negative `errno` that
stopped it.

</div>
</article>

<article class="doc-entry" id="v-worker-run-tls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">worker-run-tls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Worker" title="net/http/uring.Worker">Worker</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/uring/#t-Tls" title="net/http/uring.Tls">Tls</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/reference/09-effects-and-capabilities/" title="IO">IO</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I32">I32</a></code><span class="doc-sig-links"><a href="#v-worker-run-tls" title="Permalink">#</a><a href="/packages/stdlib/net/http/uring/source/#L1081" title="View source at line 1081">Source</a></span></div>
<div class="doc-body">

Serve HTTP over TLS 1.3 until the ring fails. Returns the negative `errno`
that stopped it.

</div>
</article>
