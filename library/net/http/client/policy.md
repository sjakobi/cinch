# net/http/client/policy

Defense-in-depth, zero-allocation-capable HTTP client security & resilience policy module (`net/http/client/policy`) with machine-checked `by bv_decide` LRAT `KernelCert` proofs.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import net/http/client/policy</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/net/http/client/policy/source/">View source</a><a href="/packages/search/?q=%2Bnet/http/client/policy">Search module</a><a href="/reference-sources/net/http/client/policy.cinch" download="policy.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../../data/bool.md), [data/bytes](../../../data/bytes.md), [data/core](../../../data/core.md), [data/list](../../../data/list.md), [data/machine](../../../data/machine.md), [data/nat](../../../data/nat.md), [data/option](../../../data/option.md), [data/string](../../../data/string.md), [net/http/types](../types.md).

<details class="doc-notes"><summary>Module notes</summary>

Defense-in-depth, zero-allocation-capable HTTP client security & resilience
policy module (`Net.Http.Client.Policy`) with machine-checked `by bv_decide`
LRAT `KernelCert` proofs.

Covers:
  1. **Redirect Policy (RFC 9110 §15.4):** `RedirectMode`, `RedirectPolicy`,
     `RedirectDecision`, exact `301`/`302`/`303`/`307`/`308` method & body
     rewrite rules, exact origin equality (`scheme`, case-insensitive `host`,
     normalized default port `http=80`/`https=443`), cross-origin stripping of
     `Authorization` / `Proxy-Authorization` / `Cookie`, and relative/absolute
     `Location` URL resolution with CTL/CRLF & non-HTTP(S) scheme rejection.
  2. **SSRF IPv4 & IPv6 CIDR Guard (`#[no-alloc]`):** `SsrfPolicy` presets
     (`ssrf-policy-default`, `ssrf-policy-allow-loopback`,
     `ssrf-policy-permissive`), IPv4 CIDR filtering (loopback, RFC 1918,
     link-local / cloud metadata `169.254.0.0/16`, CGNAT `100.64.0.0/10`,
     unspecified `0.0.0.0/8`, multicast `224.0.0.0/4`, reserved `240.0.0.0/4`),
     IPv6 CIDR filtering (`::`, `::1`, `fc00::/7`, `fe80::/10`, `ff00::/8`,
     and **IPv4-mapped IPv6 `::ffff:0:0/96`** unwrapping), plus host/IP
     literal guard (`localhost`, `*.localhost`, `metadata.google.internal`).
  3. **Retry & Idempotency Safety Policy (`#[no-alloc]`):** strict guard
     forbidding replay of non-idempotent methods once bytes hit the wire,
     retryable status classification (`408`/`429`/`500`/`502`/`503`/`504`),
     bounded deterministic exponential backoff with jitter, and clamped
     `Retry-After` delta-seconds parsing.
  4. **Timeout Budget & Bounded Decompression Guard (`#[no-alloc]`):**
     underflow-free phase deadline clamping (`ClientTimeouts`) and zip-bomb
     output/expansion-ratio enforcement (`DecompressPolicy`).
  5. **Machine-Checked `by bv_decide` LRAT `KernelCert` Proofs** directly over
     the live executable policy predicates.

</details>

<details class="doc-synopsis"><summary>Synopsis (77 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-DecompressPolicy">DecompressPolicy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecompressPolicy</strong></code></li><li><a class="syn-name" href="#t-Ipv6Addr128">Ipv6Addr128</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ipv6Addr128</strong></code></li><li><a class="syn-name" href="#t-RedirectDecision">RedirectDecision</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectDecision</strong></code></li><li><a class="syn-name" href="#t-RedirectMode">RedirectMode</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectMode</strong></code></li><li><a class="syn-name" href="#t-RedirectOutcome">RedirectOutcome</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectOutcome</strong></code></li><li><a class="syn-name" href="#t-RedirectPolicy">RedirectPolicy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectPolicy</strong></code></li><li><a class="syn-name" href="#t-RetryPolicy">RetryPolicy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RetryPolicy</strong></code></li><li><a class="syn-name" href="#t-SsrfPolicy">SsrfPolicy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SsrfPolicy</strong></code></li><li><a class="syn-name" href="#t-Timeouts">Timeouts</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Timeouts</strong></code></li><li><a class="syn-name" href="#t-Url">Url</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Url</strong></code></li><li><a class="syn-name" href="#v-check-decompress-bounds">check-decompress-bounds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">check-decompress-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-DecompressPolicy" title="net/http/client/policy.DecompressPolicy">DecompressPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-decompress-default">decompress-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decompress-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-DecompressPolicy" title="net/http/client/policy.DecompressPolicy">DecompressPolicy</a></code></li><li><a class="syn-name" href="#v-is-redirect-status">is-redirect-status</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">is-redirect-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-location-has-ctl">location-has-ctl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">location-has-ctl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-method-is-idempotent">method-is-idempotent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">method-is-idempotent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-normalize-port">normalize-port</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">normalize-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-parse-retry-after-secs">parse-retry-after-secs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-retry-after-secs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-parse-url">parse-url</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a></code></li><li><a class="syn-name" href="#v-phase-deadline-ns">phase-deadline-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">phase-deadline-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-redirect-dec-bad-location">redirect-dec-bad-location</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-dec-bad-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-dec-cross-origin-blocked">redirect-dec-cross-origin-blocked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-dec-cross-origin-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-dec-downgrade">redirect-dec-downgrade</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-dec-downgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-dec-follow">redirect-dec-follow</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-dec-follow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-dec-ssrf-blocked">redirect-dec-ssrf-blocked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-dec-ssrf-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-dec-stop">redirect-dec-stop</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-dec-stop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-dec-too-many-hops">redirect-dec-too-many-hops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-dec-too-many-hops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-decide">redirect-decide</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-decide</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li><a class="syn-name" href="#v-redirect-decide-code">redirect-decide-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-decide-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-decision-eq">redirect-decision-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-decision-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-redirect-decision-from-u8">redirect-decision-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-decision-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li><a class="syn-name" href="#v-redirect-decision-to-u8">redirect-decision-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-decision-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-default">redirect-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li><li><a class="syn-name" href="#v-redirect-drops-body">redirect-drops-body</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-drops-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-redirect-mode-eq">redirect-mode-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-mode-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-redirect-mode-from-u8">redirect-mode-from-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-mode-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a></code></li><li><a class="syn-name" href="#v-redirect-mode-off">redirect-mode-off</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-mode-off</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-mode-safe">redirect-mode-safe</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-mode-safe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-mode-same-origin">redirect-mode-same-origin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-mode-same-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-mode-to-u8">redirect-mode-to-u8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-mode-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-off">redirect-off</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-off</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li><li><a class="syn-name" href="#v-redirect-policy-with-https-downgrade">redirect-policy-with-https-downgrade</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-https-downgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li><li><a class="syn-name" href="#v-redirect-policy-with-max-hops">redirect-policy-with-max-hops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-max-hops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li><li><a class="syn-name" href="#v-redirect-policy-with-mode">redirect-policy-with-mode</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li><li><a class="syn-name" href="#v-redirect-policy-with-strip-sensitive">redirect-policy-with-strip-sensitive</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-strip-sensitive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li><li><a class="syn-name" href="#v-redirect-rewrite-method">redirect-rewrite-method</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-rewrite-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-redirect-same-origin">redirect-same-origin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">redirect-same-origin</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li><li><a class="syn-name" href="#v-remaining-budget-ns">remaining-budget-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">remaining-budget-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-resolve-location">resolve-location</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">resolve-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a></code></li><li><a class="syn-name" href="#v-resolve-location-str">resolve-location-str</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">resolve-location-str</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-retry-backoff-ns">retry-backoff-ns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">retry-backoff-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-retry-default">retry-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">retry-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code></li><li><a class="syn-name" href="#v-retry-policy-none">retry-policy-none</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">retry-policy-none</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code></li><li><a class="syn-name" href="#v-retry-policy-with-allow-non-idempotent">retry-policy-with-allow-non-idempotent</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">retry-policy-with-allow-non-idempotent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code></li><li><a class="syn-name" href="#v-retry-policy-with-backoff">retry-policy-with-backoff</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">retry-policy-with-backoff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code></li><li><a class="syn-name" href="#v-retry-policy-with-max-retries">retry-policy-with-max-retries</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">retry-policy-with-max-retries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code></li><li><a class="syn-name" href="#v-same-origin">same-origin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">same-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-scheme-default-port">scheme-default-port</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scheme-default-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><a class="syn-name" href="#v-should-retry">should-retry</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">should-retry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-should-strip-header">should-strip-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">should-strip-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-should-strip-known-header">should-strip-known-header</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">should-strip-known-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ssrf-check-host-ip">ssrf-check-host-ip</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-check-host-ip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ssrf-default">ssrf-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a></code></li><li><a class="syn-name" href="#v-ssrf-host-is-blocked">ssrf-host-is-blocked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-host-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ssrf-ipv4-from-octets">ssrf-ipv4-from-octets</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-ipv4-from-octets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-ssrf-ipv4-is-blocked">ssrf-ipv4-is-blocked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-ipv4-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ssrf-ipv6-is-blocked">ssrf-ipv6-is-blocked</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-ipv6-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ssrf-parse-ipv4">ssrf-parse-ipv4</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-parse-ipv4</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-ssrf-parse-ipv6">ssrf-parse-ipv6</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-parse-ipv6</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Ipv6Addr128" title="net/http/client/policy.Ipv6Addr128">Ipv6Addr128</a></code></li><li><a class="syn-name" href="#v-ssrf-policy-allow-loopback">ssrf-policy-allow-loopback</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-policy-allow-loopback</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a></code></li><li><a class="syn-name" href="#v-ssrf-policy-permissive">ssrf-policy-permissive</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ssrf-policy-permissive</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a></code></li><li><a class="syn-name" href="#v-status-is-retryable">status-is-retryable</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">status-is-retryable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-step-redirect">step-redirect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">step-redirect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectOutcome" title="net/http/client/policy.RedirectOutcome">RedirectOutcome</a></code></li><li><a class="syn-name" href="#v-timeouts-default">timeouts-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">timeouts-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Timeouts" title="net/http/client/policy.Timeouts">Timeouts</a></code></li><li><a class="syn-name" href="#v-url-eq">url-eq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-url-is-https-downgrade">url-is-https-downgrade</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-is-https-downgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-url-same-origin">url-same-origin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-same-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-url-to-string">url-to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">url-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-DecompressPolicy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">DecompressPolicy</strong></code><span class="doc-sig-links"><a href="#t-DecompressPolicy" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1427" title="View source at line 1427">Source</a></span></div>
<div class="doc-body">

16-byte `#[repr(C, value)]` POD decompression zip-bomb guard policy.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-DecompressPolicy"><code><strong class="tok-constructor">DecompressPolicy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-DecompressPolicy" title="net/http/client/policy.DecompressPolicy">DecompressPolicy</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">max-decompressed-bytes</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">max-expansion-ratio</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">dp-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Ipv6Addr128">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Ipv6Addr128</strong></code><span class="doc-sig-links"><a href="#t-Ipv6Addr128" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L831" title="View source at line 831">Source</a></span></div>
<div class="doc-body">

Parsed 128-bit IPv6 address (`v6-hi`, `v6-lo` in big-endian host order).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Ipv6Addr128"><code><strong class="tok-constructor">Ipv6Addr128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Ipv6Addr128" title="net/http/client/policy.Ipv6Addr128">Ipv6Addr128</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">v6-hi</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">v6-lo</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RedirectDecision">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectDecision</strong></code><span class="doc-sig-links"><a href="#t-RedirectDecision" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L337" title="View source at line 337">Source</a></span></div>
<div class="doc-body">

Outcome of evaluating a candidate HTTP redirect response.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Follow"><code><strong class="tok-constructor">Follow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li id="k-Stop"><code><strong class="tok-constructor">Stop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li id="k-ErrorTooManyHops"><code><strong class="tok-constructor">ErrorTooManyHops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li id="k-ErrorDowngrade"><code><strong class="tok-constructor">ErrorDowngrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li id="k-ErrorBadLocation"><code><strong class="tok-constructor">ErrorBadLocation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li id="k-ErrorCrossOriginBlocked"><code><strong class="tok-constructor">ErrorCrossOriginBlocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li id="k-ErrorSsrfBlocked"><code><strong class="tok-constructor">ErrorSsrfBlocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RedirectMode">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectMode</strong></code><span class="doc-sig-links"><a href="#t-RedirectMode" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

High-level redirect following policy mode.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Off"><code><strong class="tok-constructor">Off</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a></code></li><li id="k-Safe"><code><strong class="tok-constructor">Safe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a></code></li><li id="k-SameOriginOnly"><code><strong class="tok-constructor">SameOriginOnly</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RedirectOutcome">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectOutcome</strong></code><span class="doc-sig-links"><a href="#t-RedirectOutcome" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1163" title="View source at line 1163">Source</a></span></div>
<div class="doc-body">

Full evaluated result of a single HTTP redirect step.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RedirectOutcome"><code><strong class="tok-constructor">RedirectOutcome</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectOutcome" title="net/http/client/policy.RedirectOutcome">RedirectOutcome</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">decision</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code></li><li><code><span class="tok-variable">next-url</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a></code></li><li><code><span class="tok-variable">next-method</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">drop-body</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">same-origin</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><code><span class="tok-variable">strip-sensitive</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RedirectPolicy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RedirectPolicy</strong></code><span class="doc-sig-links"><a href="#t-RedirectPolicy" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L284" title="View source at line 284">Source</a></span></div>
<div class="doc-body">

4-byte `#[repr(C, value)]` POD redirect policy (`0` = False, non-zero = True for flags).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RedirectPolicy"><code><strong class="tok-constructor">RedirectPolicy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">mode</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">max-hops</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">allow-https-downgrade</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">strip-sensitive-cross-origin</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RetryPolicy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RetryPolicy</strong></code><span class="doc-sig-links"><a href="#t-RetryPolicy" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1207" title="View source at line 1207">Source</a></span></div>
<div class="doc-body">

24-byte `#[repr(C, value)]` POD retry policy (`0` = False, non-zero = True for flags).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RetryPolicy"><code><strong class="tok-constructor">RetryPolicy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">retry-max-retries</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">retry-allow-non-idempotent</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">retry-respect-retry-after</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">retry-pad0</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">retry-pad1</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">retry-base-backoff-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">retry-max-backoff-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-SsrfPolicy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SsrfPolicy</strong></code><span class="doc-sig-links"><a href="#t-SsrfPolicy" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L815" title="View source at line 815">Source</a></span></div>
<div class="doc-body">

8-byte `#[repr(C, value)]` POD SSRF blocking policy (`0` = allow, non-zero = block).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-SsrfPolicy"><code><strong class="tok-constructor">SsrfPolicy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">ssrf-block-loopback</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ssrf-block-private</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ssrf-block-link-local</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ssrf-block-cgnat</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ssrf-block-unspecified</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ssrf-block-multicast</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ssrf-block-reserved</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">ssrf-block-metadata-host</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Timeouts">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Timeouts</strong></code><span class="doc-sig-links"><a href="#t-Timeouts" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1388" title="View source at line 1388">Source</a></span></div>
<div class="doc-body">

40-byte `#[repr(C, value)]` POD timeout budget per request phase.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Timeouts"><code><strong class="tok-constructor">Timeouts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Timeouts" title="net/http/client/policy.Timeouts">Timeouts</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">connect-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">tls-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">header-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">body-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">total-ns</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Url">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Url</strong></code><span class="doc-sig-links"><a href="#t-Url" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L534" title="View source at line 534">Source</a></span></div>
<div class="doc-body">

Normalized HTTP/HTTPS URL representation.
  * `cu-scheme`: `"http"` or `"https"` (lowercase)
  * `cu-host`: lowercase host (without brackets for IPv6)
  * `cu-port`: normalized non-zero port (`80` for http, `443` for https unless explicit)
  * `cu-path`: normalized path starting with `'/'`
  * `cu-query`: `""` or `"?..."`

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Url"><code><strong class="tok-constructor">Url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">scheme</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">host</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">port</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">path</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><code><span class="tok-variable">query</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-check-decompress-bounds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">check-decompress-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-DecompressPolicy" title="net/http/client/policy.DecompressPolicy">DecompressPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-check-decompress-bounds" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1466" title="View source at line 1466">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` zip-bomb decompression guard.
Returns `True` iff `(compressed-bytes, decompressed-bytes)` is within both
`dp-max-decompressed-bytes` and `dp-max-expansion-ratio`.

</div>
</article>

<article class="doc-entry" id="v-decompress-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decompress-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-DecompressPolicy" title="net/http/client/policy.DecompressPolicy">DecompressPolicy</a></code><span class="doc-sig-links"><a href="#v-decompress-default" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1441" title="View source at line 1441">Source</a></span></div>
<div class="doc-body">

Safe default decompression guard: 16 MiB max output, 100x max expansion ratio.

</div>
</article>

<article class="doc-entry" id="v-is-redirect-status">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">is-redirect-status</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-is-redirect-status" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L411" title="View source at line 411">Source</a></span></div>
<div class="doc-body">

True iff `status` is one of RFC 9110 §15.4 redirect codes (`301, 302, 303, 307, 308`).

</div>
</article>

<article class="doc-entry" id="v-location-has-ctl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">location-has-ctl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-location-has-ctl" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L512" title="View source at line 512">Source</a></span></div>
<div class="doc-body">

True iff `loc` contains any ASCII CTL (`0x00..0x1F` including `\r`, `\n`, `\0`) or DEL (`0x7F`).

</div>
</article>

<article class="doc-entry" id="v-method-is-idempotent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">method-is-idempotent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-method-is-idempotent" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1258" title="View source at line 1258">Source</a></span></div>
<div class="doc-body">

RFC 9110 §9.2.2 idempotent method predicate (`#[no-alloc]`):
`GET`, `HEAD`, `PUT`, `DELETE`, `OPTIONS`, `TRACE` -> `True`;
`POST`, `PATCH`, `CONNECT`, `CUSTOM` -> `False`.

</div>
</article>

<article class="doc-entry" id="v-normalize-port">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">normalize-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-normalize-port" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L477" title="View source at line 477">Source</a></span></div>
<div class="doc-body">

Normalize a port number (`0` maps to the scheme's default port).

</div>
</article>

<article class="doc-entry" id="v-parse-retry-after-secs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-retry-after-secs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-parse-retry-after-secs" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1338" title="View source at line 1338">Source</a></span></div>
<div class="doc-body">

Parse an RFC 9110 §10.2.3 `Retry-After` delta-seconds header value into
nanoseconds, clamped to `max-backoff-ns`. Returns `None` if empty or non-numeric.

</div>
</article>

<article class="doc-entry" id="v-parse-url">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-url</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a></code><span class="doc-sig-links"><a href="#v-parse-url" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L676" title="View source at line 676">Source</a></span></div>
<div class="doc-body">

Parse an absolute `http://` or `https://` URL.
Rejects empty strings, CTL/CRLF bytes, non-HTTP(S) schemes (`file://`,
`gopher://`, `javascript:`, `ftp://`, etc.), malformed hosts, and invalid ports.

</div>
</article>

<article class="doc-entry" id="v-phase-deadline-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">phase-deadline-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-phase-deadline-ns" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1421" title="View source at line 1421">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` absolute phase deadline clamped to `total-deadline-ns`.

</div>
</article>

<article class="doc-entry" id="v-redirect-dec-bad-location">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-dec-bad-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-dec-bad-location" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L368" title="View source at line 368">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-dec-cross-origin-blocked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-dec-cross-origin-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-dec-cross-origin-blocked" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L373" title="View source at line 373">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-dec-downgrade">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-dec-downgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-dec-downgrade" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L363" title="View source at line 363">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-dec-follow">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-dec-follow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-dec-follow" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L348" title="View source at line 348">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-dec-ssrf-blocked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-dec-ssrf-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-dec-ssrf-blocked" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L378" title="View source at line 378">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-dec-stop">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-dec-stop</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-dec-stop" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L353" title="View source at line 353">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-dec-too-many-hops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-dec-too-many-hops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-dec-too-many-hops" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L358" title="View source at line 358">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-decide">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-decide</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code><span class="doc-sig-links"><a href="#v-redirect-decide" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L464" title="View source at line 464">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-decide-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-decide-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-decide-code" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L452" title="View source at line 452">Source</a></span></div>
<div class="doc-body">

Pure `#[no-alloc]` redirect decision kernel returning `redirect-dec-*`.

</div>
</article>

<article class="doc-entry" id="v-redirect-decision-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-decision-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-redirect-decision-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L405" title="View source at line 405">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-decision-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-decision-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a></code><span class="doc-sig-links"><a href="#v-redirect-decision-from-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L393" title="View source at line 393">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-decision-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-decision-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectDecision" title="net/http/client/policy.RedirectDecision">RedirectDecision</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-decision-to-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L383" title="View source at line 383">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code><span class="doc-sig-links"><a href="#v-redirect-default" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L299" title="View source at line 299">Source</a></span></div>
<div class="doc-body">

Safe default redirect policy: up to 10 hops, blocks `https -> http`
downgrade, strips `Authorization`/`Proxy-Authorization`/`Cookie` cross-origin.

</div>
</article>

<article class="doc-entry" id="v-redirect-drops-body">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-drops-body</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-redirect-drops-body" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L439" title="View source at line 439">Source</a></span></div>
<div class="doc-body">

RFC 9110 §15.4 request body drop rule: True iff the rewritten redirect
MUST drop any request body and `Content-*` payload headers.

</div>
</article>

<article class="doc-entry" id="v-redirect-mode-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-mode-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-redirect-mode-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L279" title="View source at line 279">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-mode-from-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-mode-from-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a></code><span class="doc-sig-links"><a href="#v-redirect-mode-from-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L271" title="View source at line 271">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-mode-off">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-mode-off</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-mode-off" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L250" title="View source at line 250">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-mode-safe">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-mode-safe</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-mode-safe" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L255" title="View source at line 255">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-mode-same-origin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-mode-same-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-mode-same-origin" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L260" title="View source at line 260">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-mode-to-u8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-mode-to-u8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-mode-to-u8" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L265" title="View source at line 265">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-off">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-off</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code><span class="doc-sig-links"><a href="#v-redirect-off" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L304" title="View source at line 304">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-policy-with-https-downgrade">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-https-downgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code><span class="doc-sig-links"><a href="#v-redirect-policy-with-https-downgrade" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L326" title="View source at line 326">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-policy-with-max-hops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-max-hops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code><span class="doc-sig-links"><a href="#v-redirect-policy-with-max-hops" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L320" title="View source at line 320">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-policy-with-mode">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-mode</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectMode" title="net/http/client/policy.RedirectMode">RedirectMode</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code><span class="doc-sig-links"><a href="#v-redirect-policy-with-mode" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L314" title="View source at line 314">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-policy-with-strip-sensitive">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-policy-with-strip-sensitive</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code><span class="doc-sig-links"><a href="#v-redirect-policy-with-strip-sensitive" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L332" title="View source at line 332">Source</a></span></div>
</article>

<article class="doc-entry" id="v-redirect-rewrite-method">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-rewrite-method</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-redirect-rewrite-method" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L424" title="View source at line 424">Source</a></span></div>
<div class="doc-body">

RFC 9110 §15.4 exact HTTP method rewrite rule for redirects:
  * `301` / `302`: `POST` -> `GET`, all other methods preserved.
  * `303`: non-`GET`/non-`HEAD` -> `GET`, `GET`/`HEAD` preserved.
  * `307` / `308`: method strictly preserved.

</div>
</article>

<article class="doc-entry" id="v-redirect-same-origin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">redirect-same-origin</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a></code><span class="doc-sig-links"><a href="#v-redirect-same-origin" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L309" title="View source at line 309">Source</a></span></div>
</article>

<article class="doc-entry" id="v-remaining-budget-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">remaining-budget-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-remaining-budget-ns" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1413" title="View source at line 1413">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` remaining timeout budget in nanoseconds:
computes `min(saturating_sub(total-deadline-ns, now-ns), phase-budget-ns)`.
Never underflows; returns `0` whenever `now-ns >= total-deadline-ns`.

</div>
</article>

<article class="doc-entry" id="v-resolve-location">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">resolve-location</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a></code><span class="doc-sig-links"><a href="#v-resolve-location" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L724" title="View source at line 724">Source</a></span></div>
<div class="doc-body">

Resolve a `Location` header value (absolute `http://`/`https://`,
protocol-relative `//host/path`, root-relative `/path`, relative `sub/path`,
or query-only `?k=v`) against `base`.
Rejects empty locations, CRLF/CTL bytes, backslash authority tricks, and
non-http/https schemes (`file://`, `gopher://`, `javascript:`, etc.).

</div>
</article>

<article class="doc-entry" id="v-resolve-location-str">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">resolve-location-str</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-resolve-location-str" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L784" title="View source at line 784">Source</a></span></div>
<div class="doc-body">

Resolve a `Location` string against a base URL string.

</div>
</article>

<article class="doc-entry" id="v-retry-backoff-ns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">retry-backoff-ns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-retry-backoff-ns" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1318" title="View source at line 1318">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` deterministic bounded exponential backoff with equal jitter
in `[cap/2, cap]` where `cap = min(base * 2^attempt, max-backoff-ns)`.
Never overflows `U64` and is universally proved `<= policy.retry-max-backoff-ns`.

</div>
</article>

<article class="doc-entry" id="v-retry-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">retry-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code><span class="doc-sig-links"><a href="#v-retry-default" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1227" title="View source at line 1227">Source</a></span></div>
<div class="doc-body">

Safe default retry policy: up to 3 retries, 100ms base backoff, 10s cap,
NEVER retries non-idempotent methods once bytes were written on the wire.

</div>
</article>

<article class="doc-entry" id="v-retry-policy-none">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">retry-policy-none</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code><span class="doc-sig-links"><a href="#v-retry-policy-none" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1232" title="View source at line 1232">Source</a></span></div>
</article>

<article class="doc-entry" id="v-retry-policy-with-allow-non-idempotent">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">retry-policy-with-allow-non-idempotent</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code><span class="doc-sig-links"><a href="#v-retry-policy-with-allow-non-idempotent" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1249" title="View source at line 1249">Source</a></span></div>
</article>

<article class="doc-entry" id="v-retry-policy-with-backoff">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">retry-policy-with-backoff</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code><span class="doc-sig-links"><a href="#v-retry-policy-with-backoff" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1243" title="View source at line 1243">Source</a></span></div>
</article>

<article class="doc-entry" id="v-retry-policy-with-max-retries">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">retry-policy-with-max-retries</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a></code><span class="doc-sig-links"><a href="#v-retry-policy-with-max-retries" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1237" title="View source at line 1237">Source</a></span></div>
</article>

<article class="doc-entry" id="v-same-origin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">same-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-same-origin" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L483" title="View source at line 483">Source</a></span></div>
<div class="doc-body">

Exact RFC 6454 origin equality over `(scheme, host, port)` with
case-insensitive scheme/host and default-port normalization (`http=80`, `https=443`).

</div>
</article>

<article class="doc-entry" id="v-scheme-default-port">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scheme-default-port</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code><span class="doc-sig-links"><a href="#v-scheme-default-port" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L470" title="View source at line 470">Source</a></span></div>
<div class="doc-body">

Default port for an HTTP/HTTPS scheme (`http -> 80`, `https -> 443`, else `0`).

</div>
</article>

<article class="doc-entry" id="v-should-retry">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">should-retry</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RetryPolicy" title="net/http/client/policy.RetryPolicy">RetryPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-should-retry" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1289" title="View source at line 1289">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` retry eligibility decision:
  * `policy`: retry configuration
  * `method-code`: `Net.Http.Types.method-code-*`
  * `status`: HTTP status code, or `0` for a transport/connect error
  * `bytes-sent-on-wire`: `True` once any request bytes have been transmitted
  * `attempt`: zero-based count of retries already performed (`< retry-max-retries`)

NEVER retries non-idempotent methods once `bytes-sent-on-wire == True` unless
`retry-allow-non-idempotent == True`.

</div>
</article>

<article class="doc-entry" id="v-should-strip-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">should-strip-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-should-strip-header" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L503" title="View source at line 503">Source</a></span></div>
<div class="doc-body">

Case-insensitive header name strip check for redirects.

</div>
</article>

<article class="doc-entry" id="v-should-strip-known-header">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">should-strip-known-header</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-should-strip-known-header" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L495" title="View source at line 495">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` sensitive header strip check using `Net.Http.Types.KnownHeader` ID.
Strips `Authorization`, `Proxy-Authorization`, and `Cookie` whenever cross-origin.

</div>
</article>

<article class="doc-entry" id="v-ssrf-check-host-ip">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-check-host-ip</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ssrf-check-host-ip" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1155" title="View source at line 1155">Source</a></span></div>
<div class="doc-body">

Returns `True` iff `host` is ALLOWED (safe to connect) under `policy`,
and `False` if it is blocked by the SSRF guard.

</div>
</article>

<article class="doc-entry" id="v-ssrf-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a></code><span class="doc-sig-links"><a href="#v-ssrf-default" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L840" title="View source at line 840">Source</a></span></div>
<div class="doc-body">

Public-internet-safe default SSRF policy: blocks loopback, RFC 1918 private,
link-local / cloud metadata (`169.254.0.0/16`, `fe80::/10`, `metadata.google.internal`),
CGNAT (`100.64.0.0/10`), unspecified (`0.0.0.0/8`, `::`), multicast, and reserved.

</div>
</article>

<article class="doc-entry" id="v-ssrf-host-is-blocked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-host-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ssrf-host-is-blocked" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1115" title="View source at line 1115">Source</a></span></div>
<div class="doc-body">

Returns `True` iff `host` (IPv4 literal, IPv6 literal including `[::ffff:...]`,
`localhost`, `*.localhost`, `metadata.google.internal`, or obfuscated numeric IP)
MUST be blocked under `policy`.

</div>
</article>

<article class="doc-entry" id="v-ssrf-ipv4-from-octets">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-ipv4-from-octets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ssrf-ipv4-from-octets" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L860" title="View source at line 860">Source</a></span></div>
<div class="doc-body">

Pack four big-endian IPv4 octets `a.b.c.d` into a `U32`.

</div>
</article>

<article class="doc-entry" id="v-ssrf-ipv4-is-blocked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-ipv4-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ssrf-ipv4-is-blocked" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L870" title="View source at line 870">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` IPv4 CIDR SSRF check over a host-order big-endian `U32` address.
Returns `True` iff `ip` MUST be blocked under `policy`.

</div>
</article>

<article class="doc-entry" id="v-ssrf-ipv6-is-blocked">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-ipv6-is-blocked</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ssrf-ipv6-is-blocked" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L895" title="View source at line 895">Source</a></span></div>
<div class="doc-body">

`#[no-alloc]` IPv6 CIDR SSRF check over `(hi, lo)` 64-bit big-endian halves.
Unwraps **IPv4-mapped IPv6 `::ffff:0:0/96`** so `::ffff:127.0.0.1` and
`::ffff:169.254.169.254` are evaluated identically to their IPv4 targets.

</div>
</article>

<article class="doc-entry" id="v-ssrf-parse-ipv4">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-parse-ipv4</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-ssrf-parse-ipv4" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L953" title="View source at line 953">Source</a></span></div>
<div class="doc-body">

Parse a strict dotted-quad IPv4 literal (e.g. `"169.254.169.254"`) into a `U32`.

</div>
</article>

<article class="doc-entry" id="v-ssrf-parse-ipv6">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-parse-ipv6</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Ipv6Addr128" title="net/http/client/policy.Ipv6Addr128">Ipv6Addr128</a></code><span class="doc-sig-links"><a href="#v-ssrf-parse-ipv6" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1037" title="View source at line 1037">Source</a></span></div>
<div class="doc-body">

Parse an IPv6 literal (with optional `[...]` brackets, optional `%zone`,
`::` compression, AND embedded IPv4 suffix such as `::ffff:127.0.0.1` or
`::ffff:169.254.169.254`) into an `Ipv6Addr128`.

</div>
</article>

<article class="doc-entry" id="v-ssrf-policy-allow-loopback">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-policy-allow-loopback</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a></code><span class="doc-sig-links"><a href="#v-ssrf-policy-allow-loopback" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L848" title="View source at line 848">Source</a></span></div>
<div class="doc-body">

Local testing & `Net.Http.Server` loopback interop policy: allows loopback
(`127.0.0.0/8`, `::1`, `localhost`) while still blocking RFC 1918, cloud
metadata (`169.254.0.0/16`), CGNAT, unspecified, multicast, and reserved.

</div>
</article>

<article class="doc-entry" id="v-ssrf-policy-permissive">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ssrf-policy-permissive</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a></code><span class="doc-sig-links"><a href="#v-ssrf-policy-permissive" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L854" title="View source at line 854">Source</a></span></div>
<div class="doc-body">

Permissive SSRF policy (blocks nothing — for trusted private-network clients).

</div>
</article>

<article class="doc-entry" id="v-status-is-retryable">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">status-is-retryable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-status-is-retryable" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1270" title="View source at line 1270">Source</a></span></div>
<div class="doc-body">

Transient retryable HTTP status codes (`408, 429, 500, 502, 503, 504`).

</div>
</article>

<article class="doc-entry" id="v-step-redirect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">step-redirect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectPolicy" title="net/http/client/policy.RedirectPolicy">RedirectPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-SsrfPolicy" title="net/http/client/policy.SsrfPolicy">SsrfPolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-RedirectOutcome" title="net/http/client/policy.RedirectOutcome">RedirectOutcome</a></code><span class="doc-sig-links"><a href="#v-step-redirect" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1175" title="View source at line 1175">Source</a></span></div>
<div class="doc-body">

Evaluate a redirect response (`status`, `location`) against `policy` and `ssrf`.
Enforces max-hops, RFC 9110 §15.4 method/body rewrites, `https -> http`
downgrade protection, same-origin enforcement, cross-origin sensitive header
stripping, CRLF/non-HTTP(S) scheme rejection, and SSRF host/IP blocking.

</div>
</article>

<article class="doc-entry" id="v-timeouts-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">timeouts-default</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Timeouts" title="net/http/client/policy.Timeouts">Timeouts</a></code><span class="doc-sig-links"><a href="#v-timeouts-default" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L1405" title="View source at line 1405">Source</a></span></div>
<div class="doc-body">

Production default timeouts: 5s connect, 5s TLS, 10s response headers,
30s body, 60s total end-to-end budget.

</div>
</article>

<article class="doc-entry" id="v-url-eq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-eq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-url-eq" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L804" title="View source at line 804">Source</a></span></div>
<div class="doc-body">

Exact equality of two normalized `ClientUrl`s (for redirect loop detection).

</div>
</article>

<article class="doc-entry" id="v-url-is-https-downgrade">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-is-https-downgrade</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-url-is-https-downgrade" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L799" title="View source at line 799">Source</a></span></div>
<div class="doc-body">

True iff transitioning from `base` to `next-url` downgrades `https -> http`.

</div>
</article>

<article class="doc-entry" id="v-url-same-origin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-same-origin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-url-same-origin" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L794" title="View source at line 794">Source</a></span></div>
<div class="doc-body">

True iff two `ClientUrl`s share the exact same RFC 6454 origin.

</div>
</article>

<article class="doc-entry" id="v-url-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">url-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/net/http/client/policy/#t-Url" title="net/http/client/policy.Url">Url</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-url-to-string" title="Permalink">#</a><a href="/packages/stdlib/net/http/client/policy/source/#L768" title="View source at line 768">Source</a></span></div>
<div class="doc-body">

Render a normalized `ClientUrl` back into canonical `http(s)://...` form.

</div>
</article>
