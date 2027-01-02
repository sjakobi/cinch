# crypto/tls

Pure sans-I/O RFC 8446 TLS 1.3 client and server handshake state machine, key schedule, record AEAD framing, ALPN/SNI and X.509 verification.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/tls</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/tls/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/tls">Search module</a><a href="/reference-sources/crypto/tls.cinch" download="tls.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [crypto/aes](aes.md), [crypto/chacha20-poly1305](chacha20-poly1305.md), [crypto/cipher](cipher.md), [crypto/constant-time](constant-time.md), [crypto/ecdsa](ecdsa.md), [crypto/ed25519](ed25519.md), [crypto/hmac](hmac.md), [crypto/kdf](kdf.md), [crypto/ml-dsa](ml-dsa.md), [crypto/ml-kem](ml-kem.md), [crypto/p256](p256.md), [crypto/p384](p384.md), [crypto/rsa](rsa.md), [crypto/tls/kernel](tls/kernel.md), [crypto/x25519](x25519.md), [crypto/x509](x509.md), [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/net-ip](../data/net-ip.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/pem](../text/pem.md), [text/sha256](../text/sha256.md), [text/sha512](../text/sha512.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure sans-I/O TLS 1.3 (RFC 8446 / RFC 10024) and safe-subset TLS 1.2 client and
server state machines, key schedule, record AEAD protection, certificate chain and
signature verification, ALPN, SNI, HelloRetryRequest, KeyUpdate, and clean close_notify alerts.

Supports all three RFC 8446 mandatory cipher suites (`TLS_AES_128_GCM_SHA256`,
`TLS_AES_256_GCM_SHA384`, `TLS_CHACHA20_POLY1305_SHA256`), post-quantum hybrid
(`X25519MLKEM768`, `SecP384r1MLKEM1024`), pure ML-KEM (`ML-KEM-768`, `ML-KEM-1024`),
and classical ECDHE (`P-384`, `X25519`, `P-256`) key exchange, plus ML-DSA (44/65/87),
ECDSA P-384, Ed25519, ECDSA P-256, and RSA-PSS (SHA-256/384/512) certificate
authentication over `Crypto.X509`.

All state transitions are pure and immutable; callers supply explicit entropy and
timestamps and drive network I/O externally (see `Effect.Tls` for sockets).

</details>

<details class="doc-synopsis"><summary>Synopsis (139 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Alert">Alert</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Alert</strong></code></li><li><a class="syn-name" href="#t-Certificate">Certificate</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Certificate</strong></code></li><li><a class="syn-name" href="#t-CipherSuite">CipherSuite</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CipherSuite</strong></code></li><li><a class="syn-name" href="#t-Client">Client</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Client</strong></code></li><li><a class="syn-name" href="#t-Config">Config</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code></li><li><a class="syn-name" href="#t-ConnectionState">ConnectionState</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConnectionState</strong></code></li><li><a class="syn-name" href="#t-Curve">Curve</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Curve</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Feature">Feature</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Feature</strong></code></li><li><a class="syn-name" href="#t-FeaturePolicy">FeaturePolicy</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FeaturePolicy</strong></code></li><li><a class="syn-name" href="#t-Output">Output</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Output</strong> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#t-Server">Server</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Server</strong></code></li><li><a class="syn-name" href="#t-SignatureScheme">SignatureScheme</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SignatureScheme</strong></code></li><li><a class="syn-name" href="#t-TrafficKeyMaterial">TrafficKeyMaterial</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TrafficKeyMaterial</strong></code></li><li><a class="syn-name" href="#t-Version">Version</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Version</strong></code></li><li><a class="syn-name" href="#v-alert-code">alert-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alert-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-alert-from-code">alert-from-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alert-from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code></li><li><a class="syn-name" href="#v-alert-message">alert-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alert-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-certificate">certificate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-Certificate" title="crypto/x509.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-PrivateKey" title="crypto/x509.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a></code></li><li><a class="syn-name" href="#v-certificate-chain">certificate-chain</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">certificate-chain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-Certificate" title="crypto/x509.Certificate">Certificate</a></code></li><li><a class="syn-name" href="#v-certificate-key">certificate-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">certificate-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-PrivateKey" title="crypto/x509.PrivateKey">PrivateKey</a></code></li><li><a class="syn-name" href="#v-cipher-suite-equal">cipher-suite-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cipher-suite-from-id">cipher-suite-from-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code></li><li><a class="syn-name" href="#v-cipher-suite-id">cipher-suite-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-cipher-suite-is-aead">cipher-suite-is-aead</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-is-aead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cipher-suite-key-bits">cipher-suite-key-bits</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-key-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-cipher-suite-name">cipher-suite-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-cipher-suite-uses-rsa-auth">cipher-suite-uses-rsa-auth</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-uses-rsa-auth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-cipher-suite-version">cipher-suite-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cipher-suite-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code></li><li><a class="syn-name" href="#v-client-close">client-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-client-export-keying-material">client-export-keying-material</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-export-keying-material</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-client-feed">client-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>)</code></li><li><a class="syn-name" href="#v-client-handshake-complete">client-handshake-complete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-handshake-complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-client-key-update">client-key-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-client-send">client-send</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-client-start">client-start</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-client-state">client-state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a></code></li><li><a class="syn-name" href="#v-client-traffic-keys">client-traffic-keys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">client-traffic-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a></code></li><li><a class="syn-name" href="#v-config-alpn">config-alpn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-alpn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-config-certificate">config-certificate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a></code></li><li><a class="syn-name" href="#v-config-cipher-suites">config-cipher-suites</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-cipher-suites</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code></li><li><a class="syn-name" href="#v-config-client-default">config-client-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-client-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-curves">config-curves</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-curves</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code></li><li><a class="syn-name" href="#v-config-default">config-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-aes128">config-disable-aes128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-aes128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-chacha20">config-disable-chacha20</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-chacha20</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-cipher-suite">config-disable-cipher-suite</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-cipher-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-curve">config-disable-curve</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-curve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-ecc256">config-disable-ecc256</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-ecc256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-feature">config-disable-feature</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-feature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-rsa">config-disable-rsa</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-rsa</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-signature-scheme">config-disable-signature-scheme</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-signature-scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-disable-version">config-disable-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-disable-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-feature-policy">config-feature-policy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-feature-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code></li><li><a class="syn-name" href="#v-config-insecure-skip-verify">config-insecure-skip-verify</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-insecure-skip-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-config-now">config-now</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-config-pqc">config-pqc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-pqc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-roots">config-roots</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-roots</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-CertPool" title="crypto/x509.CertPool">CertPool</a></code></li><li><a class="syn-name" href="#v-config-server-default">config-server-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-server-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-server-name">config-server-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-server-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-config-signature-schemes">config-signature-schemes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-signature-schemes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code></li><li><a class="syn-name" href="#v-config-strict">config-strict</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-validate">config-validate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-validate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-config-versions">config-versions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-versions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code></li><li><a class="syn-name" href="#v-config-with-alpn">config-with-alpn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-alpn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-certificate">config-with-certificate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-cipher-suites">config-with-cipher-suites</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-cipher-suites</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-curves">config-with-curves</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-curves</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-feature-policy">config-with-feature-policy</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-feature-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-insecure-skip-verify">config-with-insecure-skip-verify</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-insecure-skip-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-now">config-with-now</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-roots">config-with-roots</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-roots</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-CertPool" title="crypto/x509.CertPool">CertPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-server-name">config-with-server-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-server-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-session-tickets">config-with-session-tickets</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-session-tickets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-signature-schemes">config-with-signature-schemes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-signature-schemes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-config-with-versions">config-with-versions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">config-with-versions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code></li><li><a class="syn-name" href="#v-curve-equal">curve-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">curve-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-curve-from-id">curve-from-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">curve-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code></li><li><a class="syn-name" href="#v-curve-id">curve-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">curve-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-derive-secret">derive-secret</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">derive-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-error-alert">error-alert</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-export-keying-material">export-keying-material</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">export-keying-material</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-feature-policy-default">feature-policy-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">feature-policy-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code></li><li><a class="syn-name" href="#v-feature-policy-pqc">feature-policy-pqc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">feature-policy-pqc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code></li><li><a class="syn-name" href="#v-feature-policy-strict">feature-policy-strict</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">feature-policy-strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code></li><li><a class="syn-name" href="#v-finished-verify-data">finished-verify-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">finished-verify-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hkdf-expand-label">hkdf-expand-label</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hkdf-expand-label</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-hkdf-extract">hkdf-extract</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">hkdf-extract</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-load-x509-key-pair">load-x509-key-pair</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">load-x509-key-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a></code></li><li><a class="syn-name" href="#v-max-record-seq">max-record-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">max-record-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-out-data">out-data</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">out-data</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-out-eof">out-eof</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">out-eof</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-out-state">out-state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">out-state</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code></li><li><a class="syn-name" href="#v-out-wire">out-wire</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">out-wire</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-record-max-ciphertext">record-max-ciphertext</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-max-ciphertext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-record-max-plaintext">record-max-plaintext</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-max-plaintext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-record-nonce">record-nonce</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-nonce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-record-open">record-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-record-seal">record-seal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">record-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-server-close">server-close</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-server-export-keying-material">server-export-keying-material</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-export-keying-material</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-server-feed">server-feed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>)</code></li><li><a class="syn-name" href="#v-server-handshake-complete">server-handshake-complete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-handshake-complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-server-key-update">server-key-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-server-new">server-new</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a></code></li><li><a class="syn-name" href="#v-server-send">server-send</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-server-state">server-state</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a></code></li><li><a class="syn-name" href="#v-server-traffic-keys">server-traffic-keys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">server-traffic-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a></code></li><li><a class="syn-name" href="#v-signature-scheme-equal">signature-scheme-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">signature-scheme-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-signature-scheme-from-id">signature-scheme-from-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">signature-scheme-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code></li><li><a class="syn-name" href="#v-signature-scheme-id">signature-scheme-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">signature-scheme-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-state-cipher-suite">state-cipher-suite</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-cipher-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code></li><li><a class="syn-name" href="#v-state-handshake-complete">state-handshake-complete</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-handshake-complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-state-negotiated-protocol">state-negotiated-protocol</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-negotiated-protocol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-state-peer-certificates">state-peer-certificates</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-peer-certificates</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-Certificate" title="crypto/x509.Certificate">Certificate</a></code></li><li><a class="syn-name" href="#v-state-peer-closed">state-peer-closed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-peer-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-state-server-name">state-server-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-server-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-state-version">state-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">state-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code></li><li><a class="syn-name" href="#v-tkm-rx-iv">tkm-rx-iv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-rx-iv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tkm-rx-key">tkm-rx-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-rx-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tkm-rx-secret">tkm-rx-secret</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-rx-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tkm-rx-seq">tkm-rx-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-rx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tkm-suite">tkm-suite</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code></li><li><a class="syn-name" href="#v-tkm-tx-iv">tkm-tx-iv</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-tx-iv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tkm-tx-key">tkm-tx-key</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-tx-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tkm-tx-secret">tkm-tx-secret</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-tx-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tkm-tx-seq">tkm-tx-seq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-tx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-tkm-version">tkm-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tkm-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code></li><li><a class="syn-name" href="#v-tls12-prf-sha256">tls12-prf-sha256</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tls12-prf-sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tls12-prf-sha384">tls12-prf-sha384</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tls12-prf-sha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-tls12-record-open">tls12-record-open</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tls12-record-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-tls12-record-seal">tls12-record-seal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">tls12-record-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-traffic-keys">traffic-keys</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">traffic-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-update-traffic-secret">update-traffic-secret</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">update-traffic-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-version-equal">version-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-version-from-id">version-from-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code></li><li><a class="syn-name" href="#v-version-id">version-id</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-version-name">version-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">version-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Alert">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Alert</strong></code><span class="doc-sig-links"><a href="#t-Alert" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L395" title="View source at line 395">Source</a></span></div>
<div class="doc-body">

TLS 1.3 alert descriptions (RFC 8446 section 6).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AlertCloseNotify"><code><strong class="tok-constructor">AlertCloseNotify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Graceful stream shutdown (0).</div></li><li id="k-AlertUnexpectedMessage"><code><strong class="tok-constructor">AlertUnexpectedMessage</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Unexpected record or handshake message (10).</div></li><li id="k-AlertBadRecordMac"><code><strong class="tok-constructor">AlertBadRecordMac</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">AEAD authentication failure (20).</div></li><li id="k-AlertRecordOverflow"><code><strong class="tok-constructor">AlertRecordOverflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Record exceeded RFC 8446 size limits (22).</div></li><li id="k-AlertHandshakeFailure"><code><strong class="tok-constructor">AlertHandshakeFailure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Negotiating acceptable security parameters failed (40).</div></li><li id="k-AlertBadCertificate"><code><strong class="tok-constructor">AlertBadCertificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Peer certificate was malformed or invalid (42).</div></li><li id="k-AlertUnsupportedCertificate"><code><strong class="tok-constructor">AlertUnsupportedCertificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Peer certificate type is not supported (43).</div></li><li id="k-AlertCertificateExpired"><code><strong class="tok-constructor">AlertCertificateExpired</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Peer certificate is expired or not yet valid (45).</div></li><li id="k-AlertCertificateUnknown"><code><strong class="tok-constructor">AlertCertificateUnknown</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Unspecified certificate issue (46).</div></li><li id="k-AlertIllegalParameter"><code><strong class="tok-constructor">AlertIllegalParameter</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Field value violated protocol constraints (47).</div></li><li id="k-AlertUnknownCa"><code><strong class="tok-constructor">AlertUnknownCa</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Peer certificate chain did not anchor to a trusted root (48).</div></li><li id="k-AlertDecodeError"><code><strong class="tok-constructor">AlertDecodeError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Wire message could not be decoded (50).</div></li><li id="k-AlertDecryptError"><code><strong class="tok-constructor">AlertDecryptError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Handshake cryptographic verification failed (51).</div></li><li id="k-AlertProtocolVersion"><code><strong class="tok-constructor">AlertProtocolVersion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Peer requested an unsupported TLS version (70).</div></li><li id="k-AlertInsufficientSecurity"><code><strong class="tok-constructor">AlertInsufficientSecurity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Security requirements were not met (71).</div></li><li id="k-AlertInternalError"><code><strong class="tok-constructor">AlertInternalError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Internal state or cryptographic failure (80).</div></li><li id="k-AlertUserCanceled"><code><strong class="tok-constructor">AlertUserCanceled</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Handshake canceled by peer (90).</div></li><li id="k-AlertNoRenegotiation"><code><strong class="tok-constructor">AlertNoRenegotiation</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Renegotiation was requested and refused (100).</div></li><li id="k-AlertMissingExtension"><code><strong class="tok-constructor">AlertMissingExtension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Required TLS extension was absent (109).</div></li><li id="k-AlertUnsupportedExtension"><code><strong class="tok-constructor">AlertUnsupportedExtension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Unsolicited or unsupported extension was present (110).</div></li><li id="k-AlertUnrecognizedName"><code><strong class="tok-constructor">AlertUnrecognizedName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Requested SNI host was not recognized (112).</div></li><li id="k-AlertCertificateRequired"><code><strong class="tok-constructor">AlertCertificateRequired</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Required client certificate was omitted (116).</div></li><li id="k-AlertNoApplicationProtocol"><code><strong class="tok-constructor">AlertNoApplicationProtocol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">No mutually supported ALPN protocol was found (120).</div></li><li id="k-AlertOther"><code><strong class="tok-constructor">AlertOther</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><div class="doc-child-prose">Any other 8-bit alert description code.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Certificate">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Certificate</strong></code><span class="doc-sig-links"><a href="#t-Certificate" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L626" title="View source at line 626">Source</a></span></div>
<div class="doc-body">

A leaf certificate chain paired with its private signing key.

</div>
</article>

<article class="doc-entry" id="t-CipherSuite">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CipherSuite</strong></code><span class="doc-sig-links"><a href="#t-CipherSuite" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L174" title="View source at line 174">Source</a></span></div>
<div class="doc-body">

Supported modern AEAD cipher suites across TLS 1.3 (RFC 8446) and safe-subset TLS 1.2 (ECDHE + AEAD only).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Aes128GcmSha256"><code><strong class="tok-constructor">Aes128GcmSha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSAES128GCMSHA256 (0x1301, TLS 1.3).</div></li><li id="k-Aes256GcmSha384"><code><strong class="tok-constructor">Aes256GcmSha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSAES256GCMSHA384 (0x1302, TLS 1.3).</div></li><li id="k-Chacha20Poly1305Sha256"><code><strong class="tok-constructor">Chacha20Poly1305Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSCHACHA20POLY1305SHA256 (0x1303, TLS 1.3).</div></li><li id="k-EcdheEcdsaWithAes128GcmSha256"><code><strong class="tok-constructor">EcdheEcdsaWithAes128GcmSha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSECDHEECDSAWITHAES128GCMSHA256 (0xC02B, TLS 1.2).</div></li><li id="k-EcdheRsaWithAes128GcmSha256"><code><strong class="tok-constructor">EcdheRsaWithAes128GcmSha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSECDHERSAWITHAES128GCMSHA256 (0xC02F, TLS 1.2).</div></li><li id="k-EcdheEcdsaWithAes256GcmSha384"><code><strong class="tok-constructor">EcdheEcdsaWithAes256GcmSha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSECDHEECDSAWITHAES256GCMSHA384 (0xC02C, TLS 1.2).</div></li><li id="k-EcdheRsaWithAes256GcmSha384"><code><strong class="tok-constructor">EcdheRsaWithAes256GcmSha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSECDHERSAWITHAES256GCMSHA384 (0xC030, TLS 1.2).</div></li><li id="k-EcdheEcdsaWithChacha20Poly1305Sha256"><code><strong class="tok-constructor">EcdheEcdsaWithChacha20Poly1305Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSECDHEECDSAWITHCHACHA20POLY1305SHA256 (0xCCA9, TLS 1.2).</div></li><li id="k-EcdheRsaWithChacha20Poly1305Sha256"><code><strong class="tok-constructor">EcdheRsaWithChacha20Poly1305Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><div class="doc-child-prose">TLSECDHERSAWITHCHACHA20POLY1305SHA256 (0xCCA8, TLS 1.2).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Client">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Client</strong></code><span class="doc-sig-links"><a href="#t-Client" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3120" title="View source at line 3120">Source</a></span></div>
<div class="doc-body">

Immutable sans-I/O TLS 1.3 / safe-subset TLS 1.2 client state machine.

</div>
</article>

<article class="doc-entry" id="t-Config">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Config</strong></code><span class="doc-sig-links"><a href="#t-Config" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L793" title="View source at line 793">Source</a></span></div>
<div class="doc-body">

Configuration for TLS 1.3 and safe-subset TLS 1.2 client and server handshakes.

</div>
</article>

<article class="doc-entry" id="t-ConnectionState">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">ConnectionState</strong></code><span class="doc-sig-links"><a href="#t-ConnectionState" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1181" title="View source at line 1181">Source</a></span></div>
<div class="doc-body">

Snapshot of negotiated parameters for a TLS 1.3 connection.

</div>
</article>

<article class="doc-entry" id="t-Curve">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Curve</strong></code><span class="doc-sig-links"><a href="#t-Curve" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L268" title="View source at line 268">Source</a></span></div>
<div class="doc-body">

Named key-exchange groups supported for TLS 1.3 (ECDHE, hybrid PQ/T, pure ML-KEM) and TLS 1.2 (classical ECDHE).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-X25519"><code><strong class="tok-constructor">X25519</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><div class="doc-child-prose">X25519 (0x001d).</div></li><li id="k-P256"><code><strong class="tok-constructor">P256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><div class="doc-child-prose">NIST P-256 / secp256r1 (0x0017).</div></li><li id="k-P384"><code><strong class="tok-constructor">P384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><div class="doc-child-prose">NIST P-384 / secp384r1 (0x0018).</div></li><li id="k-X25519MlKem768"><code><strong class="tok-constructor">X25519MlKem768</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><div class="doc-child-prose">Hybrid ML-KEM-768 + X25519 (0x11EC, RFC 10024).</div></li><li id="k-SecP384r1MlKem1024"><code><strong class="tok-constructor">SecP384r1MlKem1024</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><div class="doc-child-prose">Hybrid secp384r1 + ML-KEM-1024 (0x11ED, RFC 10024).</div></li><li id="k-MlKem768"><code><strong class="tok-constructor">MlKem768</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><div class="doc-child-prose">Pure ML-KEM-768 (0x0201, draft-ietf-tls-mlkem).</div></li><li id="k-MlKem1024"><code><strong class="tok-constructor">MlKem1024</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><div class="doc-child-prose">Pure ML-KEM-1024 (0x0202, draft-ietf-tls-mlkem).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L530" title="View source at line 530">Source</a></span></div>
<div class="doc-body">

Structured errors returned by TLS 1.3 key schedule, record, and handshake operations.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-ProtocolError"><code><strong class="tok-constructor">ProtocolError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Wire protocol or state machine violation with corresponding TLS alert.</div></li><li id="k-AlertReceived"><code><strong class="tok-constructor">AlertReceived</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Fatal or unrecognized alert received from the remote peer.</div></li><li id="k-BadRecordMac"><code><strong class="tok-constructor">BadRecordMac</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Record AEAD authentication failed or tag was invalid.</div></li><li id="k-RecordOverflow"><code><strong class="tok-constructor">RecordOverflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Record payload or ciphertext exceeded RFC 8446 length limits.</div></li><li id="k-SeqOverflow"><code><strong class="tok-constructor">SeqOverflow</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Record sequence number reached the RFC 8446 section 5.3 64-bit limit (must rekey).</div></li><li id="k-UnsupportedVersion"><code><strong class="tok-constructor">UnsupportedVersion</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Peer did not negotiate an enabled TLS version.</div></li><li id="k-DowngradeDetected"><code><strong class="tok-constructor">DowngradeDetected</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">RFC 8446 §4.1.3 downgrade attack sentinel detected in ServerHello.random.</div></li><li id="k-NoCommonCipherSuite"><code><strong class="tok-constructor">NoCommonCipherSuite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Client and server share no supported cipher suite.</div></li><li id="k-NoCommonCurve"><code><strong class="tok-constructor">NoCommonCurve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Client and server share no supported ECDHE named group.</div></li><li id="k-NoCommonSignatureScheme"><code><strong class="tok-constructor">NoCommonSignatureScheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Client and server share no compatible certificate signature scheme.</div></li><li id="k-BadSignature"><code><strong class="tok-constructor">BadSignature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Peer CertificateVerify signature verification failed.</div></li><li id="k-VerifyDataMismatch"><code><strong class="tok-constructor">VerifyDataMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Peer Finished verifydata did not match expected HMAC.</div></li><li id="k-CertVerifyFailed"><code><strong class="tok-constructor">CertVerifyFailed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-Error" title="crypto/x509.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">X.509 certificate parsing or chain/hostname verification failed.</div></li><li id="k-InvalidConfig"><code><strong class="tok-constructor">InvalidConfig</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Invalid TLS configuration (such as missing server certificate or empty lists).</div></li><li id="k-InvalidEntropy"><code><strong class="tok-constructor">InvalidEntropy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Caller provided fewer than 32 bytes of random entropy.</div></li><li id="k-HandshakeNotComplete"><code><strong class="tok-constructor">HandshakeNotComplete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Operation requires a completed handshake.</div></li><li id="k-ConnectionClosed"><code><strong class="tok-constructor">ConnectionClosed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">Operation attempted after local closenotify shutdown.</div></li><li id="k-KeyExchangeFailed"><code><strong class="tok-constructor">KeyExchangeFailed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a></code><div class="doc-child-prose">ECDHE key generation or shared secret computation failed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Feature">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Feature</strong></code><span class="doc-sig-links"><a href="#t-Feature" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L756" title="View source at line 756">Source</a></span></div>
<div class="doc-body">

Coarse-grained TLS protocol and algorithm features that can be disabled via `tls-config-disable-feature`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FeatureKeyUpdate"><code><strong class="tok-constructor">FeatureKeyUpdate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a></code><div class="doc-child-prose">TLS 1.3 post-handshake KeyUpdate.</div></li><li id="k-FeatureSessionTickets"><code><strong class="tok-constructor">FeatureSessionTickets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a></code><div class="doc-child-prose">TLS 1.3 session ticket issuance/acceptance.</div></li><li id="k-FeatureRsa"><code><strong class="tok-constructor">FeatureRsa</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a></code><div class="doc-child-prose">All RSA cipher suites and RSA signature schemes.</div></li><li id="k-FeatureTls12"><code><strong class="tok-constructor">FeatureTls12</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a></code><div class="doc-child-prose">TLS 1.2 protocol version.</div></li><li id="k-FeatureAes128"><code><strong class="tok-constructor">FeatureAes128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a></code><div class="doc-child-prose">All 128-bit AES-GCM cipher suites.</div></li><li id="k-FeatureChacha20"><code><strong class="tok-constructor">FeatureChacha20</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a></code><div class="doc-child-prose">All ChaCha20-Poly1305 cipher suites.</div></li><li id="k-FeatureEcc256"><code><strong class="tok-constructor">FeatureEcc256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a></code><div class="doc-child-prose">All standalone 256-bit ECC key exchange curves (X25519, P-256), 256-bit ECC signature schemes (Ed25519, P-256), and 256-bit ECC X.509 certificates/trust anchors.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-FeaturePolicy">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">FeaturePolicy</strong></code><span class="doc-sig-links"><a href="#t-FeaturePolicy" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L690" title="View source at line 690">Source</a></span></div>
<div class="doc-body">

Futureproof feature and cryptographic hardening policy for TLS connections.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-FeaturePolicy"><code><strong class="tok-constructor">FeaturePolicy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code></li></ul></div>
<div class="doc-children"><h4>Fields</h4><ul><li><code><span class="tok-variable">fp-require-ems</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Require RFC 7627 Extended Master Secret on TLS 1.2 connections (default True).</div></li><li><code><span class="tok-variable">fp-require-reneg-info</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Require RFC 5746 renegotiationinfo on TLS 1.2; renegotiation is always forbidden (default True).</div></li><li><code><span class="tok-variable">fp-enforce-downgrade-canary</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Enforce RFC 8446 section 4.1.3 downgrade canary checks on ServerHello.random (default True).</div></li><li><code><span class="tok-variable">fp-allow-key-update</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Permit TLS 1.3 post-handshake KeyUpdate messages (default True).</div></li><li><code><span class="tok-variable">fp-allow-session-tickets</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Permit TLS 1.3 session ticket retention/issuance (default False).</div></li><li><code><span class="tok-variable">fp-require-alpn</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Fail closed when ALPN protocols are configured locally and peer selects none (default False).</div></li><li><code><span class="tok-variable">fp-min-rsa-bits</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><div class="doc-child-prose">Minimum RSA public key modulus size in bits (default 2048).</div></li><li><code><span class="tok-variable">fp-reject-ecc256</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Reject 256-bit ECC (P-256, Ed25519, X25519) in X.509 leaf, intermediate, and root certificates (default False, True in strict/PQC).</div></li><li><code><span class="tok-variable">fp-pqc-only</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><div class="doc-child-prose">Require post-quantum ML-DSA certificate chains and trust anchors only (default False, True in PQC-only).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Output">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Output</strong> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#t-Output" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1214" title="View source at line 1214">Source</a></span></div>
<div class="doc-body">

Output produced by feeding incoming wire bytes into a client or server state machine.

</div>
</article>

<article class="doc-entry" id="t-Server">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Server</strong></code><span class="doc-sig-links"><a href="#t-Server" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3977" title="View source at line 3977">Source</a></span></div>
<div class="doc-body">

Immutable sans-I/O TLS 1.3 / safe-subset TLS 1.2 server state machine.

</div>
</article>

<article class="doc-entry" id="t-SignatureScheme">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">SignatureScheme</strong></code><span class="doc-sig-links"><a href="#t-SignatureScheme" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L327" title="View source at line 327">Source</a></span></div>
<div class="doc-body">

TLS `SignatureScheme` values supported for TLS 1.3 `CertificateVerify` and TLS 1.2 `ServerKeyExchange`.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RsaPssRsaeSha256"><code><strong class="tok-constructor">RsaPssRsaeSha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">RSASSA-PSS with SHA-256 and rsaEncryption key (0x0804).</div></li><li id="k-RsaPssRsaeSha384"><code><strong class="tok-constructor">RsaPssRsaeSha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">RSASSA-PSS with SHA-384 and rsaEncryption key (0x0805).</div></li><li id="k-RsaPssRsaeSha512"><code><strong class="tok-constructor">RsaPssRsaeSha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">RSASSA-PSS with SHA-512 and rsaEncryption key (0x0806).</div></li><li id="k-EcdsaSecp256r1Sha256"><code><strong class="tok-constructor">EcdsaSecp256r1Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">ECDSA on NIST P-256 with SHA-256 (0x0403).</div></li><li id="k-EcdsaSecp384r1Sha384"><code><strong class="tok-constructor">EcdsaSecp384r1Sha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">ECDSA on NIST P-384 with SHA-384 (0x0503).</div></li><li id="k-Ed25519"><code><strong class="tok-constructor">Ed25519</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">PureEd25519 (0x0807).</div></li><li id="k-MlDsa44"><code><strong class="tok-constructor">MlDsa44</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">ML-DSA-44 (0x0904, FIPS 204 / draft-ietf-tls-mldsa, TLS 1.3 only).</div></li><li id="k-MlDsa65"><code><strong class="tok-constructor">MlDsa65</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">ML-DSA-65 (0x0905, FIPS 204 / draft-ietf-tls-mldsa, TLS 1.3 only).</div></li><li id="k-MlDsa87"><code><strong class="tok-constructor">MlDsa87</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">ML-DSA-87 (0x0906, FIPS 204 / draft-ietf-tls-mldsa, TLS 1.3 only).</div></li><li id="k-RsaPkcs1Sha256"><code><strong class="tok-constructor">RsaPkcs1Sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">RSASSA-PKCS1-v15 with SHA-256 (0x0401, TLS 1.2 only).</div></li><li id="k-RsaPkcs1Sha384"><code><strong class="tok-constructor">RsaPkcs1Sha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">RSASSA-PKCS1-v15 with SHA-384 (0x0501, TLS 1.2 only).</div></li><li id="k-RsaPkcs1Sha512"><code><strong class="tok-constructor">RsaPkcs1Sha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><div class="doc-child-prose">RSASSA-PKCS1-v15 with SHA-512 (0x0601, TLS 1.2 only).</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-TrafficKeyMaterial">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">TrafficKeyMaterial</strong></code><span class="doc-sig-links"><a href="#t-TrafficKeyMaterial" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1236" title="View source at line 1236">Source</a></span></div>
<div class="doc-body">

Negotiated traffic key material exported from an established TLS 1.3 or TLS 1.2 connection
for zero-copy userspace (`Net.Tls.Fast`) or Linux kernel (`Net.Tls.Ktls`) offload.

</div>
</article>

<article class="doc-entry" id="t-Version">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Version</strong></code><span class="doc-sig-links"><a href="#t-Version" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Supported TLS protocol versions.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Tls12"><code><strong class="tok-constructor">Tls12</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code><div class="doc-child-prose">Safe-subset TLS 1.2 (RFC 5246 / RFC 5288 / RFC 7905 / RFC 7627, wire code 0x0303).</div></li><li id="k-Tls13"><code><strong class="tok-constructor">Tls13</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code><div class="doc-child-prose">TLS 1.3 (RFC 8446, wire code 0x0304).</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-alert-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alert-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-alert-code" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L446" title="View source at line 446">Source</a></span></div>
<div class="doc-body">

Return the 8-bit wire code of a `TlsAlert`.

</div>
</article>

<article class="doc-entry" id="v-alert-from-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alert-from-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><span class="doc-sig-links"><a href="#v-alert-from-code" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L474" title="View source at line 474">Source</a></span></div>
<div class="doc-body">

Decode an 8-bit wire alert description code into a `TlsAlert`.

</div>
</article>

<article class="doc-entry" id="v-alert-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alert-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-alert-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L502" title="View source at line 502">Source</a></span></div>
<div class="doc-body">

Render a readable name for a `TlsAlert`.

</div>
</article>

<article class="doc-entry" id="v-certificate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-Certificate" title="crypto/x509.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-PrivateKey" title="crypto/x509.PrivateKey">PrivateKey</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a></code><span class="doc-sig-links"><a href="#v-certificate" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L631" title="View source at line 631">Source</a></span></div>
<div class="doc-body">

Construct a `TlsCertificate` from a certificate chain (leaf first) and private key.

</div>
</article>

<article class="doc-entry" id="v-certificate-chain">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">certificate-chain</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-Certificate" title="crypto/x509.Certificate">Certificate</a></code><span class="doc-sig-links"><a href="#v-certificate-chain" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L635" title="View source at line 635">Source</a></span></div>
<div class="doc-body">

Return the certificate chain (leaf first) of a `TlsCertificate`.

</div>
</article>

<article class="doc-entry" id="v-certificate-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">certificate-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-PrivateKey" title="crypto/x509.PrivateKey">PrivateKey</a></code><span class="doc-sig-links"><a href="#v-certificate-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L640" title="View source at line 640">Source</a></span></div>
<div class="doc-body">

Return the private signing key of a `TlsCertificate`.

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

Return `True` when two `TlsCipherSuite` values are equal.

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-from-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-from-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L208" title="View source at line 208">Source</a></span></div>
<div class="doc-body">

Decode a 16-bit wire identifier into a supported `TlsCipherSuite`.

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L195" title="View source at line 195">Source</a></span></div>
<div class="doc-body">

Return the 16-bit wire identifier of a `TlsCipherSuite`.

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-is-aead">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-is-aead</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-is-aead" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L247" title="View source at line 247">Source</a></span></div>
<div class="doc-body">

Return `True` for every AEAD cipher suite (always `True` for every supported suite).

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-key-bits">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-key-bits</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-key-bits" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L260" title="View source at line 260">Source</a></span></div>
<div class="doc-body">

Return the symmetric AEAD key bit-width (`128` or `256`) of a `TlsCipherSuite`.

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L222" title="View source at line 222">Source</a></span></div>
<div class="doc-body">

Return the IANA standard name of a `TlsCipherSuite`.

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-uses-rsa-auth">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-uses-rsa-auth</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-uses-rsa-auth" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L252" title="View source at line 252">Source</a></span></div>
<div class="doc-body">

Return `True` when a TLS 1.2 cipher suite uses RSA authentication.

</div>
</article>

<article class="doc-entry" id="v-cipher-suite-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cipher-suite-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code><span class="doc-sig-links"><a href="#v-cipher-suite-version" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

Return the `TlsVersion` to which a `TlsCipherSuite` belongs.

</div>
</article>

<article class="doc-entry" id="v-client-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-client-close" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3235" title="View source at line 3235">Source</a></span></div>
<div class="doc-body">

Emit an encrypted `close_notify` alert from a `TlsClient` and mark it closed.

</div>
</article>

<article class="doc-entry" id="v-client-export-keying-material">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-export-keying-material</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-client-export-keying-material" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3141" title="View source at line 3141">Source</a></span></div>
<div class="doc-body">

Export keying material from an established `TlsClient` (RFC 8446 section 7.5 for TLS 1.3; RFC 5705 for TLS 1.2).

</div>
</article>

<article class="doc-entry" id="v-client-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>)</code><span class="doc-sig-links"><a href="#v-client-feed" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3248" title="View source at line 3248">Source</a></span></div>
<div class="doc-body">

Feed incoming wire bytes into a `TlsClient`, processing all complete TLS records.

</div>
</article>

<article class="doc-entry" id="v-client-handshake-complete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-handshake-complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-client-handshake-complete" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3125" title="View source at line 3125">Source</a></span></div>
<div class="doc-body">

Return `True` if a `TlsClient` has completed the TLS handshake.

</div>
</article>

<article class="doc-entry" id="v-client-key-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-client-key-update" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3214" title="View source at line 3214">Source</a></span></div>
<div class="doc-body">

Initiate a TLS 1.3 `KeyUpdate` from an established `TlsClient` and advance its write keys.

</div>
</article>

<article class="doc-entry" id="v-client-send">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-client-send" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3204" title="View source at line 3204">Source</a></span></div>
<div class="doc-body">

Encrypt application data for transmission by an established `TlsClient`.

</div>
</article>

<article class="doc-entry" id="v-client-start">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-start</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-client-start" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3172" title="View source at line 3172">Source</a></span></div>
<div class="doc-body">

Start a new TLS client handshake using `cfg` and at least 32 bytes of `entropy`, returning `(client, client_hello_wire_bytes)`.

</div>
</article>

<article class="doc-entry" id="v-client-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a></code><span class="doc-sig-links"><a href="#v-client-state" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3133" title="View source at line 3133">Source</a></span></div>
<div class="doc-body">

Inspect the negotiated `TlsConnectionState` of a `TlsClient`.

</div>
</article>

<article class="doc-entry" id="v-client-traffic-keys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">client-traffic-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Client" title="crypto/tls.Client">Client</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a></code><span class="doc-sig-links"><a href="#v-client-traffic-keys" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3151" title="View source at line 3151">Source</a></span></div>
<div class="doc-body">

Extract active traffic keys, static/fixed IVs, negotiated version, and sequence numbers from an established `TlsClient`.

</div>
</article>

<article class="doc-entry" id="v-config-alpn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-alpn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-config-alpn" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L974" title="View source at line 974">Source</a></span></div>
<div class="doc-body">

Return the configured list of ALPN protocols.

</div>
</article>

<article class="doc-entry" id="v-config-certificate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a></code><span class="doc-sig-links"><a href="#v-config-certificate" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L954" title="View source at line 954">Source</a></span></div>
<div class="doc-body">

Return the configured local certificate chain and key, if any.

</div>
</article>

<article class="doc-entry" id="v-config-cipher-suites">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-cipher-suites</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><span class="doc-sig-links"><a href="#v-config-cipher-suites" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L962" title="View source at line 962">Source</a></span></div>
<div class="doc-body">

Return the configured list of cipher suites.

</div>
</article>

<article class="doc-entry" id="v-config-client-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-client-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-client-default" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L815" title="View source at line 815">Source</a></span></div>
<div class="doc-body">

Default TLS client configuration: prefers TLS 1.3 with safe-subset TLS 1.2 fallback (`[Tls13, Tls12]`).

</div>
</article>

<article class="doc-entry" id="v-config-curves">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-curves</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><span class="doc-sig-links"><a href="#v-config-curves" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L966" title="View source at line 966">Source</a></span></div>
<div class="doc-body">

Return the configured list of ECDHE/KEM key-exchange groups.

</div>
</article>

<article class="doc-entry" id="v-config-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-default" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L798" title="View source at line 798">Source</a></span></div>
<div class="doc-body">

Default TLS configuration: TLS 1.3 only, prefers post-quantum hybrid `X25519MLKEM768` and `SecP384r1MLKEM1024` first with P-384/X25519/P-256 fallback, ML-DSA + P-384 + classical signatures.

</div>
</article>

<article class="doc-entry" id="v-config-disable-aes128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-aes128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-aes128" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1067" title="View source at line 1067">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: disable all 128-bit cipher suites in one call.

</div>
</article>

<article class="doc-entry" id="v-config-disable-chacha20">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-chacha20</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-chacha20" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1073" title="View source at line 1073">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: disable all ChaCha20-Poly1305 cipher suites in one call.

</div>
</article>

<article class="doc-entry" id="v-config-disable-cipher-suite">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-cipher-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-cipher-suite" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1008" title="View source at line 1008">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: remove `suite` from the configured cipher suites.

</div>
</article>

<article class="doc-entry" id="v-config-disable-curve">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-curve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-curve" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1014" title="View source at line 1014">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: remove `curve` from the configured ECDHE/KEM groups.

</div>
</article>

<article class="doc-entry" id="v-config-disable-ecc256">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-ecc256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-ecc256" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1079" title="View source at line 1079">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: disable standalone 256-bit ECC key exchange (`X25519`, `P-256`), 256-bit ECC signatures (`Ed25519`, `P-256`), and reject 256-bit ECC in X.509 chains and trust anchors.

</div>
</article>

<article class="doc-entry" id="v-config-disable-feature">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-feature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Feature" title="crypto/tls.Feature">Feature</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-feature" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1098" title="View source at line 1098">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: disable a coarse-grained `TlsFeature` on `cfg`.

</div>
</article>

<article class="doc-entry" id="v-config-disable-rsa">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-rsa</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-rsa" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1060" title="View source at line 1060">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: disable ALL RSA cipher suites and ALL RSA signature schemes in one call.

</div>
</article>

<article class="doc-entry" id="v-config-disable-signature-scheme">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-signature-scheme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-signature-scheme" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1020" title="View source at line 1020">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: remove `scheme` from the configured signature schemes.

</div>
</article>

<article class="doc-entry" id="v-config-disable-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-disable-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-disable-version" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1002" title="View source at line 1002">Source</a></span></div>
<div class="doc-body">

Subtractive kill-switch: remove `ver` from the configured TLS versions.

</div>
</article>

<article class="doc-entry" id="v-config-feature-policy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-feature-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code><span class="doc-sig-links"><a href="#v-config-feature-policy" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L982" title="View source at line 982">Source</a></span></div>
<div class="doc-body">

Return the configured `TlsFeaturePolicy`.

</div>
</article>

<article class="doc-entry" id="v-config-insecure-skip-verify">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-insecure-skip-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-config-insecure-skip-verify" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L950" title="View source at line 950">Source</a></span></div>
<div class="doc-body">

Return whether certificate verification is skipped.

</div>
</article>

<article class="doc-entry" id="v-config-now">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-config-now" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L978" title="View source at line 978">Source</a></span></div>
<div class="doc-body">

Return the configured Unix timestamp in seconds.

</div>
</article>

<article class="doc-entry" id="v-config-pqc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-pqc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-pqc" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L841" title="View source at line 841">Source</a></span></div>
<div class="doc-body">

CNSA 2.0 / pure post-quantum TLS configuration: TLS 1.3 with `TLS_AES_256_GCM_SHA384`, ML-KEM-1024 / hybrid ML-KEM key exchange, and ML-DSA-only certificate chains and signatures.

</div>
</article>

<article class="doc-entry" id="v-config-roots">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-roots</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-CertPool" title="crypto/x509.CertPool">CertPool</a></code><span class="doc-sig-links"><a href="#v-config-roots" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L946" title="View source at line 946">Source</a></span></div>
<div class="doc-body">

Return the configured root CA pool.

</div>
</article>

<article class="doc-entry" id="v-config-server-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-server-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-server-default" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L820" title="View source at line 820">Source</a></span></div>
<div class="doc-body">

Default TLS server configuration: TLS 1.3 only (`[Tls13]`); TLS 1.2 is off unless explicitly opted in.

</div>
</article>

<article class="doc-entry" id="v-config-server-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-server-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-config-server-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L942" title="View source at line 942">Source</a></span></div>
<div class="doc-body">

Return the configured server name.

</div>
</article>

<article class="doc-entry" id="v-config-signature-schemes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-signature-schemes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><span class="doc-sig-links"><a href="#v-config-signature-schemes" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L970" title="View source at line 970">Source</a></span></div>
<div class="doc-body">

Return the configured list of allowed signature schemes.

</div>
</article>

<article class="doc-entry" id="v-config-strict">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-strict" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L824" title="View source at line 824">Source</a></span></div>
<div class="doc-body">

Strict NSA-advisory-hardened TLS configuration: TLS 1.3 only, zero standalone 256-bit ECC key exchange or signatures, >=3072-bit RSA minimum, and chain-wide 256-bit ECC rejection (including trust anchors).

</div>
</article>

<article class="doc-entry" id="v-config-validate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-validate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-config-validate" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1156" title="View source at line 1156">Source</a></span></div>
<div class="doc-body">

Fail-closed startup validator for `TlsConfig`.
Rejects empty versions, curves, or signature schemes, or any enabled version with zero matching cipher suites.

</div>
</article>

<article class="doc-entry" id="v-config-versions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-versions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code><span class="doc-sig-links"><a href="#v-config-versions" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L958" title="View source at line 958">Source</a></span></div>
<div class="doc-body">

Return the configured ordered list of allowed TLS versions.

</div>
</article>

<article class="doc-entry" id="v-config-with-alpn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-alpn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-alpn" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L924" title="View source at line 924">Source</a></span></div>
<div class="doc-body">

Set the ordered list of supported ALPN application protocols (e.g. `["h2", "http/1.1"]`).

</div>
</article>

<article class="doc-entry" id="v-config-with-certificate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-certificate" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L878" title="View source at line 878">Source</a></span></div>
<div class="doc-body">

Attach a local certificate chain and private key (required for servers, optional for mTLS clients).
A configuration with a certificate answers handshakes, so it also gains the
table that makes each X25519 key share cheap (a few milliseconds to build, once).

</div>
</article>

<article class="doc-entry" id="v-config-with-cipher-suites">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-cipher-suites</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-cipher-suites" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L906" title="View source at line 906">Source</a></span></div>
<div class="doc-body">

Override the ordered list of allowed AEAD cipher suites.

</div>
</article>

<article class="doc-entry" id="v-config-with-curves">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-curves</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-curves" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L912" title="View source at line 912">Source</a></span></div>
<div class="doc-body">

Override the ordered list of allowed ECDHE/KEM key-exchange groups.

</div>
</article>

<article class="doc-entry" id="v-config-with-feature-policy">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-feature-policy</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-feature-policy" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L936" title="View source at line 936">Source</a></span></div>
<div class="doc-body">

Override the `TlsFeaturePolicy` hardening flags.

</div>
</article>

<article class="doc-entry" id="v-config-with-insecure-skip-verify">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-insecure-skip-verify</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-insecure-skip-verify" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L870" title="View source at line 870">Source</a></span></div>
<div class="doc-body">

Enable or disable certificate chain and hostname verification (testing only).

</div>
</article>

<article class="doc-entry" id="v-config-with-now">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-now</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-now" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L930" title="View source at line 930">Source</a></span></div>
<div class="doc-body">

Set the verification wall-clock timestamp in Unix seconds.

</div>
</article>

<article class="doc-entry" id="v-config-with-roots">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-roots</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-CertPool" title="crypto/x509.CertPool">CertPool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-roots" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L864" title="View source at line 864">Source</a></span></div>
<div class="doc-body">

Set the trusted root CA `CertPool` used to verify peer certificates.

</div>
</article>

<article class="doc-entry" id="v-config-with-server-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-server-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-server-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L858" title="View source at line 858">Source</a></span></div>
<div class="doc-body">

Set the expected server hostname (used for SNI when non-IP and X.509 hostname verification).

</div>
</article>

<article class="doc-entry" id="v-config-with-session-tickets">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-session-tickets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-session-tickets" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L894" title="View source at line 894">Source</a></span></div>
<div class="doc-body">

Let a server resume sessions (RFC 8446 section 2.2). After each handshake
it gives the client a ticket: the session's resumption secret, sealed under
`key` with ChaCha20-Poly1305. A client that returns the ticket and proves it
knows the secret skips the certificate and its signature, though not the
key exchange, so a resumed session keeps forward secrecy against a later
loss of `key`.

Use a dedicated random 32-byte key shared by workers for this certificate.
Rotate it when changing policy. Also enable `fp-allow-session-tickets` and
provide current Unix seconds with `tls-config-with-now` at each handshake.
Tickets expire after two hours. An empty key disables them.

</div>
</article>

<article class="doc-entry" id="v-config-with-signature-schemes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-signature-schemes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-signature-schemes" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L918" title="View source at line 918">Source</a></span></div>
<div class="doc-body">

Override the ordered list of allowed signature schemes.

</div>
</article>

<article class="doc-entry" id="v-config-with-versions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">config-with-versions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a></code><span class="doc-sig-links"><a href="#v-config-with-versions" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L900" title="View source at line 900">Source</a></span></div>
<div class="doc-body">

Override the ordered list of allowed TLS protocol versions.

</div>
</article>

<article class="doc-entry" id="v-curve-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">curve-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-curve-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L308" title="View source at line 308">Source</a></span></div>
<div class="doc-body">

Return `True` when two `TlsCurve` values are equal.

</div>
</article>

<article class="doc-entry" id="v-curve-from-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">curve-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a></code><span class="doc-sig-links"><a href="#v-curve-from-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L296" title="View source at line 296">Source</a></span></div>
<div class="doc-body">

Decode a 16-bit NamedGroup wire identifier into a supported `TlsCurve`.

</div>
</article>

<article class="doc-entry" id="v-curve-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">curve-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Curve" title="crypto/tls.Curve">Curve</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-curve-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L285" title="View source at line 285">Source</a></span></div>
<div class="doc-body">

Return the 16-bit NamedGroup wire identifier of a `TlsCurve`.

</div>
</article>

<article class="doc-entry" id="v-derive-secret">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">derive-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-derive-secret" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1601" title="View source at line 1601">Source</a></span></div>
<div class="doc-body">

RFC 8446 section 7.1 `Derive-Secret(secret, label, transcript_hash)`.

</div>
</article>

<article class="doc-entry" id="v-error-alert">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-alert</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Alert" title="crypto/tls.Alert">Alert</a></code><span class="doc-sig-links"><a href="#v-error-alert" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L591" title="View source at line 591">Source</a></span></div>
<div class="doc-body">

Map a `TlsError` to the RFC 8446 alert description suitable for notifying a peer.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L569" title="View source at line 569">Source</a></span></div>
<div class="doc-body">

Render a readable diagnostic for a `TlsError`.

</div>
</article>

<article class="doc-entry" id="v-export-keying-material">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">export-keying-material</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-export-keying-material" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1628" title="View source at line 1628">Source</a></span></div>
<div class="doc-body">

Derive RFC 8446 section 7.5 TLS-Exporter keying material from an exporter master secret.

</div>
</article>

<article class="doc-entry" id="v-feature-policy-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">feature-policy-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code><span class="doc-sig-links"><a href="#v-feature-policy-default" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L711" title="View source at line 711">Source</a></span></div>
<div class="doc-body">

Default hardened TLS feature policy (EMS, `renegotiation_info`, downgrade canary, >=2048-bit RSA).

</div>
</article>

<article class="doc-entry" id="v-feature-policy-pqc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">feature-policy-pqc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code><span class="doc-sig-links"><a href="#v-feature-policy-pqc" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L741" title="View source at line 741">Source</a></span></div>
<div class="doc-body">

CNSA 2.0 / post-quantum-only TLS feature policy (ML-DSA certificate chains and trust anchors only, rejecting all classical keys).

</div>
</article>

<article class="doc-entry" id="v-feature-policy-strict">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">feature-policy-strict</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-FeaturePolicy" title="crypto/tls.FeaturePolicy">FeaturePolicy</a></code><span class="doc-sig-links"><a href="#v-feature-policy-strict" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L726" title="View source at line 726">Source</a></span></div>
<div class="doc-body">

Strict TLS feature policy (all default protections plus 3072-bit minimum RSA and 256-bit ECC rejection across leaf, intermediates, and trust anchors).

</div>
</article>

<article class="doc-entry" id="v-finished-verify-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">finished-verify-data</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-finished-verify-data" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1616" title="View source at line 1616">Source</a></span></div>
<div class="doc-body">

Compute the RFC 8446 section 4.4.4 `Finished` verify_data from a traffic secret and transcript hash.

</div>
</article>

<article class="doc-entry" id="v-hkdf-expand-label">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hkdf-expand-label</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hkdf-expand-label" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1583" title="View source at line 1583">Source</a></span></div>
<div class="doc-body">

RFC 8446 section 7.1 `HKDF-Expand-Label(secret, label, context, length)`.

</div>
</article>

<article class="doc-entry" id="v-hkdf-extract">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">hkdf-extract</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-hkdf-extract" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1534" title="View source at line 1534">Source</a></span></div>
<div class="doc-body">

RFC 5869 `HKDF-Extract(salt, ikm)` using the cipher suite's hash function.

</div>
</article>

<article class="doc-entry" id="v-load-x509-key-pair">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">load-x509-key-pair</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Certificate" title="crypto/tls.Certificate">Certificate</a></code><span class="doc-sig-links"><a href="#v-load-x509-key-pair" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L645" title="View source at line 645">Source</a></span></div>
<div class="doc-body">

Parse a PEM-encoded certificate chain and PEM-encoded private key into a `TlsCertificate`.

</div>
</article>

<article class="doc-entry" id="v-max-record-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">max-record-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-max-record-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1763" title="View source at line 1763">Source</a></span></div>
<div class="doc-body">

RFC 8446 section 5.3 exclusive upper bound on 64-bit record sequence numbers (`2^64 - 1`).
Reaching this limit MUST trigger a KeyUpdate or connection termination rather than wrapping.

</div>
</article>

<article class="doc-entry" id="v-out-data">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">out-data</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-out-data" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1227" title="View source at line 1227">Source</a></span></div>
<div class="doc-body">

Extract decrypted application payload bytes received from the peer from a `TlsOutput`.

</div>
</article>

<article class="doc-entry" id="v-out-eof">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">out-eof</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-out-eof" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1231" title="View source at line 1231">Source</a></span></div>
<div class="doc-body">

Return `True` if the peer has sent `close_notify`.

</div>
</article>

<article class="doc-entry" id="v-out-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">out-state</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <span class="tok-variable">a</span></code><span class="doc-sig-links"><a href="#v-out-state" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1219" title="View source at line 1219">Source</a></span></div>
<div class="doc-body">

Extract the updated state machine from a `TlsOutput`.

</div>
</article>

<article class="doc-entry" id="v-out-wire">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">out-wire</strong>: <span class="tok-keyword">forall</span> <span class="tok-variable">a</span>. <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <span class="tok-variable">a</span> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-out-wire" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1223" title="View source at line 1223">Source</a></span></div>
<div class="doc-body">

Extract outbound TLS wire bytes to send to the peer from a `TlsOutput`.

</div>
</article>

<article class="doc-entry" id="v-record-max-ciphertext">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-max-ciphertext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-record-max-ciphertext" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1758" title="View source at line 1758">Source</a></span></div>
<div class="doc-body">

RFC 8446 section 5.2 maximum `TLSCiphertext` payload length (`2^14 + 256 = 16640` bytes).

</div>
</article>

<article class="doc-entry" id="v-record-max-plaintext">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-max-plaintext</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-record-max-plaintext" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1754" title="View source at line 1754">Source</a></span></div>
<div class="doc-body">

RFC 8446 section 5.1 maximum unencrypted plaintext fragment length (`2^14 = 16384` bytes).

</div>
</article>

<article class="doc-entry" id="v-record-nonce">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-nonce</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-record-nonce" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1767" title="View source at line 1767">Source</a></span></div>
<div class="doc-body">

Compute the 12-byte per-record AEAD nonce by XORing the static IV with the big-endian sequence number.

</div>
</article>

<article class="doc-entry" id="v-record-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-record-open" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1979" title="View source at line 1979">Source</a></span></div>
<div class="doc-body">

Open a single TLS 1.3 encrypted record (5-byte header + ciphertext + tag), returning `(inner_content_type, plaintext)`.

</div>
</article>

<article class="doc-entry" id="v-record-seal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">record-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-record-seal" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1970" title="View source at line 1970">Source</a></span></div>
<div class="doc-body">

Seal a single TLS 1.3 encrypted record from explicit key, IV, sequence number, inner content type, and plaintext.

</div>
</article>

<article class="doc-entry" id="v-server-close">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-close</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-server-close" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L4072" title="View source at line 4072">Source</a></span></div>
<div class="doc-body">

Emit an encrypted `close_notify` alert from a `TlsServer` and mark it closed.

</div>
</article>

<article class="doc-entry" id="v-server-export-keying-material">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-export-keying-material</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-server-export-keying-material" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3997" title="View source at line 3997">Source</a></span></div>
<div class="doc-body">

Export keying material from an established `TlsServer` (RFC 8446 section 7.5 for TLS 1.3; RFC 5705 for TLS 1.2).

</div>
</article>

<article class="doc-entry" id="v-server-feed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-feed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Output" title="crypto/tls.Output">Output</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>)</code><span class="doc-sig-links"><a href="#v-server-feed" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L4085" title="View source at line 4085">Source</a></span></div>
<div class="doc-body">

Feed incoming wire bytes into a `TlsServer`, processing all complete TLS records.

</div>
</article>

<article class="doc-entry" id="v-server-handshake-complete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-handshake-complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-server-handshake-complete" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3982" title="View source at line 3982">Source</a></span></div>
<div class="doc-body">

Return `True` if a `TlsServer` has completed the TLS handshake.

</div>
</article>

<article class="doc-entry" id="v-server-key-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-key-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-server-key-update" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L4051" title="View source at line 4051">Source</a></span></div>
<div class="doc-body">

Initiate a TLS 1.3 `KeyUpdate` from an established `TlsServer` and advance its write keys.

</div>
</article>

<article class="doc-entry" id="v-server-new">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-new</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Config" title="crypto/tls.Config">Config</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a></code><span class="doc-sig-links"><a href="#v-server-new" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L4021" title="View source at line 4021">Source</a></span></div>
<div class="doc-body">

Create a new sans-I/O TLS server ready to accept a `ClientHello`.

</div>
</article>

<article class="doc-entry" id="v-server-send">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-send</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-server-send" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L4041" title="View source at line 4041">Source</a></span></div>
<div class="doc-body">

Encrypt application data for transmission by an established `TlsServer`.

</div>
</article>

<article class="doc-entry" id="v-server-state">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-state</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a></code><span class="doc-sig-links"><a href="#v-server-state" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L3990" title="View source at line 3990">Source</a></span></div>
<div class="doc-body">

Inspect the negotiated `TlsConnectionState` of a `TlsServer`.

</div>
</article>

<article class="doc-entry" id="v-server-traffic-keys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">server-traffic-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Server" title="crypto/tls.Server">Server</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a></code><span class="doc-sig-links"><a href="#v-server-traffic-keys" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L4007" title="View source at line 4007">Source</a></span></div>
<div class="doc-body">

Extract active traffic keys, static/fixed IVs, negotiated version, and sequence numbers from an established `TlsServer`.

</div>
</article>

<article class="doc-entry" id="v-signature-scheme-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">signature-scheme-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-signature-scheme-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L387" title="View source at line 387">Source</a></span></div>
<div class="doc-body">

Return `True` when two `TlsSignatureScheme` values are equal.

</div>
</article>

<article class="doc-entry" id="v-signature-scheme-from-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">signature-scheme-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a></code><span class="doc-sig-links"><a href="#v-signature-scheme-from-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L370" title="View source at line 370">Source</a></span></div>
<div class="doc-body">

Decode a 16-bit wire identifier into a supported `TlsSignatureScheme`.

</div>
</article>

<article class="doc-entry" id="v-signature-scheme-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">signature-scheme-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-SignatureScheme" title="crypto/tls.SignatureScheme">SignatureScheme</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-signature-scheme-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L354" title="View source at line 354">Source</a></span></div>
<div class="doc-body">

Return the 16-bit wire identifier of a `TlsSignatureScheme`.

</div>
</article>

<article class="doc-entry" id="v-state-cipher-suite">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-cipher-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><span class="doc-sig-links"><a href="#v-state-cipher-suite" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1190" title="View source at line 1190">Source</a></span></div>
<div class="doc-body">

Return the negotiated cipher suite.

</div>
</article>

<article class="doc-entry" id="v-state-handshake-complete">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-handshake-complete</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-state-handshake-complete" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1206" title="View source at line 1206">Source</a></span></div>
<div class="doc-body">

Return `True` once the TLS 1.3 handshake has completed.

</div>
</article>

<article class="doc-entry" id="v-state-negotiated-protocol">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-negotiated-protocol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-state-negotiated-protocol" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1198" title="View source at line 1198">Source</a></span></div>
<div class="doc-body">

Return the negotiated ALPN protocol, or empty string if none was negotiated.

</div>
</article>

<article class="doc-entry" id="v-state-peer-certificates">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-peer-certificates</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/x509/#t-Certificate" title="crypto/x509.Certificate">Certificate</a></code><span class="doc-sig-links"><a href="#v-state-peer-certificates" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1202" title="View source at line 1202">Source</a></span></div>
<div class="doc-body">

Return the peer's presented certificate chain (leaf first).

</div>
</article>

<article class="doc-entry" id="v-state-peer-closed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-peer-closed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-state-peer-closed" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1210" title="View source at line 1210">Source</a></span></div>
<div class="doc-body">

Return `True` once the remote peer has sent `close_notify`.

</div>
</article>

<article class="doc-entry" id="v-state-server-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-server-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-state-server-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1194" title="View source at line 1194">Source</a></span></div>
<div class="doc-body">

Return the SNI server name negotiated or requested on the connection.

</div>
</article>

<article class="doc-entry" id="v-state-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">state-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-ConnectionState" title="crypto/tls.ConnectionState">ConnectionState</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code><span class="doc-sig-links"><a href="#v-state-version" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1186" title="View source at line 1186">Source</a></span></div>
<div class="doc-body">

Return the negotiated TLS version.

</div>
</article>

<article class="doc-entry" id="v-tkm-rx-iv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-rx-iv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tkm-rx-iv" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1273" title="View source at line 1273">Source</a></span></div>
<div class="doc-body">

Return the active receive static IV (12 bytes for TLS 1.3 / TLS 1.2 ChaCha20, 4-byte fixed IV for TLS 1.2 AES-GCM).

</div>
</article>

<article class="doc-entry" id="v-tkm-rx-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-rx-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tkm-rx-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1269" title="View source at line 1269">Source</a></span></div>
<div class="doc-body">

Return the active receive AEAD key bytes of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tkm-rx-secret">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-rx-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tkm-rx-secret" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1265" title="View source at line 1265">Source</a></span></div>
<div class="doc-body">

Return the active receive traffic secret of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tkm-rx-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-rx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tkm-rx-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1277" title="View source at line 1277">Source</a></span></div>
<div class="doc-body">

Return the next receive record sequence number of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tkm-suite">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-suite</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a></code><span class="doc-sig-links"><a href="#v-tkm-suite" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1245" title="View source at line 1245">Source</a></span></div>
<div class="doc-body">

Return the negotiated cipher suite of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tkm-tx-iv">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-tx-iv</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tkm-tx-iv" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1257" title="View source at line 1257">Source</a></span></div>
<div class="doc-body">

Return the active transmit static IV (12 bytes for TLS 1.3 / TLS 1.2 ChaCha20, 4-byte fixed IV for TLS 1.2 AES-GCM).

</div>
</article>

<article class="doc-entry" id="v-tkm-tx-key">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-tx-key</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tkm-tx-key" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1253" title="View source at line 1253">Source</a></span></div>
<div class="doc-body">

Return the active transmit AEAD key bytes of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tkm-tx-secret">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-tx-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tkm-tx-secret" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1249" title="View source at line 1249">Source</a></span></div>
<div class="doc-body">

Return the active transmit traffic secret of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tkm-tx-seq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-tx-seq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-tkm-tx-seq" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1261" title="View source at line 1261">Source</a></span></div>
<div class="doc-body">

Return the next transmit record sequence number of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tkm-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tkm-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-TrafficKeyMaterial" title="crypto/tls.TrafficKeyMaterial">TrafficKeyMaterial</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code><span class="doc-sig-links"><a href="#v-tkm-version" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1241" title="View source at line 1241">Source</a></span></div>
<div class="doc-body">

Return the negotiated `TlsVersion` of exported traffic key material.

</div>
</article>

<article class="doc-entry" id="v-tls12-prf-sha256">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tls12-prf-sha256</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tls12-prf-sha256" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1694" title="View source at line 1694">Source</a></span></div>
<div class="doc-body">

RFC 5246 section 5 TLS 1.2 PRF with HMAC-SHA-256 (`P_SHA256(secret, label || seed)`).

</div>
</article>

<article class="doc-entry" id="v-tls12-prf-sha384">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tls12-prf-sha384</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tls12-prf-sha384" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1702" title="View source at line 1702">Source</a></span></div>
<div class="doc-body">

RFC 5246 section 5 TLS 1.2 PRF with HMAC-SHA-384 (`P_SHA384(secret, label || seed)`).

</div>
</article>

<article class="doc-entry" id="v-tls12-record-open">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tls12-record-open</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-tls12-record-open" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L2015" title="View source at line 2015">Source</a></span></div>
<div class="doc-body">

Open a single TLS 1.2 AEAD record (5-byte header + optional 8B explicit nonce + ciphertext + 16B tag).

</div>
</article>

<article class="doc-entry" id="v-tls12-record-seal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">tls12-record-seal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-tls12-record-seal" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L2006" title="View source at line 2006">Source</a></span></div>
<div class="doc-body">

Seal a single TLS 1.2 AEAD record (RFC 5288 AES-GCM with 8B explicit nonce, or RFC 7905 ChaCha20-Poly1305).

</div>
</article>

<article class="doc-entry" id="v-traffic-keys">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">traffic-keys</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-traffic-keys" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1606" title="View source at line 1606">Source</a></span></div>
<div class="doc-body">

Derive the `(key, iv)` pair from a TLS 1.3 traffic secret (RFC 8446 section 7.3).

</div>
</article>

<article class="doc-entry" id="v-update-traffic-secret">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">update-traffic-secret</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-CipherSuite" title="crypto/tls.CipherSuite">CipherSuite</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Error" title="crypto/tls.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-update-traffic-secret" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L1623" title="View source at line 1623">Source</a></span></div>
<div class="doc-body">

Advance an application traffic secret via `HKDF-Expand-Label(secret, "traffic upd", "", Hash.length)`.

</div>
</article>

<article class="doc-entry" id="v-version-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-version-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L170" title="View source at line 170">Source</a></span></div>
<div class="doc-body">

Return `True` when two `TlsVersion` values are equal.

</div>
</article>

<article class="doc-entry" id="v-version-from-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-from-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a></code><span class="doc-sig-links"><a href="#v-version-from-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

Decode a 16-bit wire identifier into a supported `TlsVersion`.

</div>
</article>

<article class="doc-entry" id="v-version-id">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-id</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-version-id" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L151" title="View source at line 151">Source</a></span></div>
<div class="doc-body">

Return the 16-bit wire identifier of a `TlsVersion`.

</div>
</article>

<article class="doc-entry" id="v-version-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">version-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/tls/#t-Version" title="crypto/tls.Version">Version</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-version-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/tls/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

Return the standard display name of a `TlsVersion`.

</div>
</article>
