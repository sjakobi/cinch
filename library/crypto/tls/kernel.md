# crypto/tls/kernel

Single-source-of-truth executable TLS 1.3 (RFC 8446) protocol state-transition kernel shared by: 1.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/tls/kernel</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/tls/kernel/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/tls/kernel">Search module</a><a href="/reference-sources/crypto/tls/kernel.cinch" download="kernel.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../../data/bool.md), [data/machine](../../data/machine.md).

<details class="doc-notes"><summary>Module notes</summary>

Single-source-of-truth executable TLS 1.3 (RFC 8446) protocol state-transition
kernel shared by:
  1. `Crypto.Tls` (sans-I/O client & server handshake engines),
  2. `Net.Tls.Fast` (zero-copy `#[no-alloc]` DMA record layer & `TlsTypedChannel`),
  3. `Net.Tls.Fast.Spec` (compile-time TLA+ model checking & stuttering refinement).

Every safety invariant below is proved directly against the live executable
transition functions via `by bv_decide` (SAT + independently checked LRAT
`KernelCert`) over all bit-vector states and events. Mutating any state guard,
sequence-number overflow check, KeyUpdate epoch increment, handshake ordering
rule, or record header wire codec causes compilation to fail immediately with
a concrete SAT counterexample.

</details>

<details class="doc-synopsis"><summary>Synopsis (52 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-RecordState">RecordState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordState</strong></code></li><li><a class="syn-name" href="#v-check-downgrade-canary">check-downgrade-canary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">check-downgrade-canary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cli-alert">cli-alert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-closed">cli-closed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-established">cli-established</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-wait-cert">cli-wait-cert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-wait-cert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-wait-cert-or-req">cli-wait-cert-or-req</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-wait-cert-or-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-wait-cv">cli-wait-cv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-wait-cv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-wait-ee">cli-wait-ee</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-wait-ee</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-wait-fin">cli-wait-fin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-wait-fin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-cli-wait-sh">cli-wait-sh</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cli-wait-sh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-downgrade-canary-tls11">downgrade-canary-tls11</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">downgrade-canary-tls11</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-downgrade-canary-tls12">downgrade-canary-tls12</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">downgrade-canary-tls12</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-evt-close">evt-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evt-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-evt-fatal-alert">evt-fatal-alert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evt-fatal-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-evt-open">evt-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evt-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-evt-rx-key-update">evt-rx-key-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evt-rx-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-evt-seal">evt-seal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evt-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-evt-tx-key-update">evt-tx-key-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">evt-tx-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kernel-max-epoch">kernel-max-epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-max-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-kernel-max-seq">kernel-max-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-max-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-kernel-record-next-ok">kernel-record-next-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kernel-record-next-phase">kernel-record-next-phase</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kernel-record-next-rx-epoch">kernel-record-next-rx-epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-rx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-kernel-record-next-rx-seq">kernel-record-next-rx-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-rx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-kernel-record-next-tx-epoch">kernel-record-next-tx-epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-tx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-kernel-record-next-tx-seq">kernel-record-next-tx-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-tx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-kernel-step-client-hrr">kernel-step-client-hrr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-step-client-hrr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kernel-step-client-hs">kernel-step-client-hs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-step-client-hs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-kernel-step-record">kernel-step-record</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-step-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a></code></li><li><a class="syn-name" href="#v-kernel-step-server-hs">kernel-step-server-hs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">kernel-step-server-hs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-nonce-lex-gt">nonce-lex-gt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">nonce-lex-gt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rec-phase-alert">rec-phase-alert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rec-phase-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rec-phase-closed">rec-phase-closed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rec-phase-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rec-phase-established">rec-phase-established</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rec-phase-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rec-phase-handshake">rec-phase-handshake</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rec-phase-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-record-header-decode-inner-len">record-header-decode-inner-len</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-header-decode-inner-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-record-header-pack-u64">record-header-pack-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-header-pack-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-record-state-established">record-state-established</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-state-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a></code></li><li><a class="syn-name" href="#v-record-state-init">record-state-init</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-state-init</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a></code></li><li><a class="syn-name" href="#v-rs-last-ok">rs-last-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rs-last-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rs-phase">rs-phase</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rs-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-rs-rx-epoch">rs-rx-epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rs-rx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rs-rx-seq">rs-rx-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rs-rx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-rs-tx-epoch">rs-tx-epoch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rs-tx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-rs-tx-seq">rs-tx-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rs-tx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-srv-alert">srv-alert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">srv-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-srv-closed">srv-closed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">srv-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-srv-established">srv-established</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">srv-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-srv-wait-ch-one">srv-wait-ch-one</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">srv-wait-ch-one</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-srv-wait-ch-two">srv-wait-ch-two</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">srv-wait-ch-two</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><a class="syn-name" href="#v-srv-wait-fin">srv-wait-fin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">srv-wait-fin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-RecordState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RecordState</strong></code><span class="doc-sig-links"><a href="#t-RecordState" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

32-byte `#[repr(C, value)]` POD record tracking live TLS 1.3 record-layer
phase, key epochs, and 64-bit TX/RX sequence numbers.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RecordState"><code><strong class="tok-constructor">RecordState</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">rs-phase</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">rs-last-ok</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code></li><li><code><span class="tok-variable">rs-pad</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a></code></li><li><code><span class="tok-variable">rs-tx-epoch</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">rs-rx-epoch</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">rs-pad-two</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><code><span class="tok-variable">rs-tx-seq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><code><span class="tok-variable">rs-rx-seq</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-check-downgrade-canary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">check-downgrade-canary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-check-downgrade-canary" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L582" title="View source at line 582">Source</a></span></div>
<div class="doc-body">

Pure RFC 8446 §4.1.3 downgrade canary detector over the big-endian last 8 bytes
of `ServerHello.random`. Returns `True` iff `tail64` equals `"DOWNGRD\x01"` or `"DOWNGRD\x00"`.

</div>
</article>

<article class="doc-entry" id="v-cli-alert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-alert" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L79" title="View source at line 79">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-closed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-closed" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L74" title="View source at line 74">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-established">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-established" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L69" title="View source at line 69">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-wait-cert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-wait-cert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-wait-cert" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L54" title="View source at line 54">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-wait-cert-or-req">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-wait-cert-or-req</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-wait-cert-or-req" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L49" title="View source at line 49">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-wait-cv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-wait-cv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-wait-cv" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L59" title="View source at line 59">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-wait-ee">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-wait-ee</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-wait-ee" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L44" title="View source at line 44">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-wait-fin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-wait-fin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-wait-fin" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L64" title="View source at line 64">Source</a></span></div>
</article>

<article class="doc-entry" id="v-cli-wait-sh">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cli-wait-sh</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-cli-wait-sh" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L39" title="View source at line 39">Source</a></span></div>
</article>

<article class="doc-entry" id="v-downgrade-canary-tls11">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">downgrade-canary-tls11</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-downgrade-canary-tls11" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L575" title="View source at line 575">Source</a></span></div>
<div class="doc-body">

RFC 8446 §4.1.3 TLS 1.1/1.0 downgrade canary (`"DOWNGRD\x00"` = `0x444F574E47524400`).

</div>
</article>

<article class="doc-entry" id="v-downgrade-canary-tls12">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">downgrade-canary-tls12</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-downgrade-canary-tls12" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L569" title="View source at line 569">Source</a></span></div>
<div class="doc-body">

RFC 8446 §4.1.3 TLS 1.2 downgrade canary (`"DOWNGRD\x01"` = `0x444F574E47524401`).

</div>
</article>

<article class="doc-entry" id="v-evt-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evt-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-evt-close" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L154" title="View source at line 154">Source</a></span></div>
</article>

<article class="doc-entry" id="v-evt-fatal-alert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evt-fatal-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-evt-fatal-alert" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L159" title="View source at line 159">Source</a></span></div>
</article>

<article class="doc-entry" id="v-evt-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evt-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-evt-open" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L139" title="View source at line 139">Source</a></span></div>
</article>

<article class="doc-entry" id="v-evt-rx-key-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evt-rx-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-evt-rx-key-update" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L149" title="View source at line 149">Source</a></span></div>
</article>

<article class="doc-entry" id="v-evt-seal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evt-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-evt-seal" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L134" title="View source at line 134">Source</a></span></div>
</article>

<article class="doc-entry" id="v-evt-tx-key-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">evt-tx-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-evt-tx-key-update" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L144" title="View source at line 144">Source</a></span></div>
</article>

<article class="doc-entry" id="v-kernel-max-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-max-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-kernel-max-epoch" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L171" title="View source at line 171">Source</a></span></div>
<div class="doc-body">

Maximum 32-bit key-rotation epoch (`2^32 - 1`).

</div>
</article>

<article class="doc-entry" id="v-kernel-max-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-max-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-kernel-max-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Maximum 64-bit RFC 8446 record sequence number (`2^64 - 1`).

</div>
</article>

<article class="doc-entry" id="v-kernel-record-next-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kernel-record-next-ok" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L327" title="View source at line 327">Source</a></span></div>
</article>

<article class="doc-entry" id="v-kernel-record-next-phase">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kernel-record-next-phase" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L307" title="View source at line 307">Source</a></span></div>
<div class="doc-body">

Pure scalar record-layer transition rules shared directly by `tls-kernel-step-record`,
`Net.Tls.Fast`, and the compile-time TLA+ model checker in `Net.Tls.Fast.Spec`.

</div>
</article>

<article class="doc-entry" id="v-kernel-record-next-rx-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-rx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-kernel-record-next-rx-epoch" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L357" title="View source at line 357">Source</a></span></div>
</article>

<article class="doc-entry" id="v-kernel-record-next-rx-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-rx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-kernel-record-next-rx-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L379" title="View source at line 379">Source</a></span></div>
</article>

<article class="doc-entry" id="v-kernel-record-next-tx-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-tx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-kernel-record-next-tx-epoch" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L347" title="View source at line 347">Source</a></span></div>
</article>

<article class="doc-entry" id="v-kernel-record-next-tx-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-record-next-tx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-kernel-record-next-tx-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L367" title="View source at line 367">Source</a></span></div>
</article>

<article class="doc-entry" id="v-kernel-step-client-hrr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-step-client-hrr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kernel-step-client-hrr" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L277" title="View source at line 277">Source</a></span></div>
<div class="doc-body">

RFC 8446 §4.1.4 client HelloRetryRequest authorization kernel:
at most one HRR is ever permitted, and only while waiting for ServerHello.

</div>
</article>

<article class="doc-entry" id="v-kernel-step-client-hs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-step-client-hs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kernel-step-client-hs" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L249" title="View source at line 249">Source</a></span></div>
<div class="doc-body">

RFC 8446 §4 client handshake message authorization kernel.
Returns the authorized next client phase, or `tls-cli-alert` on any invalid
message type or out-of-order transition.

</div>
</article>

<article class="doc-entry" id="v-kernel-step-record">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-step-record</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a></code><span class="doc-sig-links"><a href="#v-kernel-step-record" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Executable TLS 1.3 record-layer state transition kernel.
Enforces:
  * No sealing or opening outside `tls-rec-phase-established`.
  * Strict non-wrapping 64-bit sequence counter (`seq < 2^64 - 1`).
  * Strict lexicographic `(epoch, seq)` increase across seals and KeyUpdates.
  * Absorbing `Closed` and `Alert` terminal states.

</div>
</article>

<article class="doc-entry" id="v-kernel-step-server-hs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">kernel-step-server-hs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-kernel-step-server-hs" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L287" title="View source at line 287">Source</a></span></div>
<div class="doc-body">

RFC 8446 §4 server handshake message authorization kernel.
`send-hrr == 1` requests a HelloRetryRequest (forbidden after the first CH).

</div>
</article>

<article class="doc-entry" id="v-nonce-lex-gt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">nonce-lex-gt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-nonce-lex-gt" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L412" title="View source at line 412">Source</a></span></div>
<div class="doc-body">

Lexicographic strict ordering on `(key-epoch, record-seq)` nonce coordinates.

</div>
</article>

<article class="doc-entry" id="v-rec-phase-alert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rec-phase-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rec-phase-alert" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L129" title="View source at line 129">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rec-phase-closed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rec-phase-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rec-phase-closed" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L124" title="View source at line 124">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rec-phase-established">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rec-phase-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rec-phase-established" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L119" title="View source at line 119">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rec-phase-handshake">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rec-phase-handshake</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rec-phase-handshake" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L114" title="View source at line 114">Source</a></span></div>
</article>

<article class="doc-entry" id="v-record-header-decode-inner-len">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-header-decode-inner-len</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-record-header-decode-inner-len" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L439" title="View source at line 439">Source</a></span></div>
<div class="doc-body">

Validate a 5-byte TLS 1.3 outer record header packed in the low 40 bits of `hdr40`
against `wire-len`. Returns `inner-len` (`plaintext-len + 1`) on valid headers, else `0`.

</div>
</article>

<article class="doc-entry" id="v-record-header-pack-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-header-pack-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-record-header-pack-u64" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L426" title="View source at line 426">Source</a></span></div>
<div class="doc-body">

Pack the 5-byte RFC 8446 outer record header (`0x17 0x03 0x03 len_hi len_lo`)
for a `plaintext-len` payload (`ct-len = plaintext-len + 17`) into the low 40 bits of `U64`.

</div>
</article>

<article class="doc-entry" id="v-record-state-established">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-state-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a></code><span class="doc-sig-links"><a href="#v-record-state-established" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L210" title="View source at line 210">Source</a></span></div>
</article>

<article class="doc-entry" id="v-record-state-init">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-state-init</strong>: <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a></code><span class="doc-sig-links"><a href="#v-record-state-init" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L205" title="View source at line 205">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rs-last-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rs-last-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rs-last-ok" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L221" title="View source at line 221">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rs-phase">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rs-phase</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-rs-phase" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L216" title="View source at line 216">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rs-rx-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rs-rx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rs-rx-epoch" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L231" title="View source at line 231">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rs-rx-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rs-rx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-rs-rx-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L241" title="View source at line 241">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rs-tx-epoch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rs-tx-epoch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-rs-tx-epoch" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L226" title="View source at line 226">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rs-tx-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rs-tx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/kernel/#t-RecordState" title="crypto/tls/kernel.RecordState">RecordState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-rs-tx-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L236" title="View source at line 236">Source</a></span></div>
</article>

<article class="doc-entry" id="v-srv-alert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">srv-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-srv-alert" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L109" title="View source at line 109">Source</a></span></div>
</article>

<article class="doc-entry" id="v-srv-closed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">srv-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-srv-closed" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L104" title="View source at line 104">Source</a></span></div>
</article>

<article class="doc-entry" id="v-srv-established">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">srv-established</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-srv-established" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L99" title="View source at line 99">Source</a></span></div>
</article>

<article class="doc-entry" id="v-srv-wait-ch-one">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">srv-wait-ch-one</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-srv-wait-ch-one" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L84" title="View source at line 84">Source</a></span></div>
</article>

<article class="doc-entry" id="v-srv-wait-ch-two">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">srv-wait-ch-two</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-srv-wait-ch-two" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L89" title="View source at line 89">Source</a></span></div>
</article>

<article class="doc-entry" id="v-srv-wait-fin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">srv-wait-fin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a></code><span class="doc-sig-links"><a href="#v-srv-wait-fin" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/kernel/source/#L94" title="View source at line 94">Source</a></span></div>
</article>
