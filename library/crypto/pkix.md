# crypto/pkix

PKIX distinguished names, OIDs, RFC 4514 formatting, algorithm identifiers, X.509 extensions, times and certificate revocation lists (CRLs).

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import crypto/pkix</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/crypto/pkix/source/">View source</a><a href="/packages/search/?q=%2Bcrypto/pkix">Search module</a><a href="/reference-sources/crypto/pkix.cinch" download="pkix.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/bytes/build](../data/bytes/build.md), [data/int](../data/int.md), [data/list](../data/list.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [text/asn1](../text/asn1.md), [text/hex](../text/hex.md), [text/show](../text/show.md).

<details class="doc-notes"><summary>Module notes</summary>

Public Key Infrastructure (PKIX) data structures for X.509 certificates,
certificate signing requests and certificate revocation lists (RFC 5280, RFC 4514).

Provides ASN.1 DER codecs and structured accessors for distinguished names
(`PkixName`, `PkixRdn`, `PkixAttr`), algorithm identifiers (`PkixAlgorithmIdentifier`),
X.509 v3 extensions (`PkixExtension`), revoked certificate entries
(`PkixRevokedCertificate`) and certificate revocation lists (`PkixCrl`),
together with RFC 4514 string formatting, OID utilities, RFC 5280 time codecs
and exact DER TLV boundary helpers.

</details>

<details class="doc-synopsis"><summary>Synopsis (106 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-AlgorithmIdentifier">AlgorithmIdentifier</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AlgorithmIdentifier</strong></code></li><li><a class="syn-name" href="#t-Attr">Attr</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attr</strong></code></li><li><a class="syn-name" href="#t-Crl">Crl</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Crl</strong></code></li><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Extension">Extension</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Extension</strong></code></li><li><a class="syn-name" href="#t-PkixName">PkixName</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PkixName</strong></code></li><li><a class="syn-name" href="#t-Rdn">Rdn</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rdn</strong></code></li><li><a class="syn-name" href="#t-RevokedCertificate">RevokedCertificate</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RevokedCertificate</strong></code></li><li><a class="syn-name" href="#v-alg-equal">alg-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alg-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-alg-from-asn1">alg-from-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alg-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code></li><li><a class="syn-name" href="#v-alg-oid">alg-oid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alg-oid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-alg-params">alg-params</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alg-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-alg-to-asn1">alg-to-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">alg-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-algorithm-identifier">algorithm-identifier</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">algorithm-identifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code></li><li><a class="syn-name" href="#v-attr">attr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-attr-equal">attr-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-attr-for-string">attr-for-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-for-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-attr-from-asn1">attr-from-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-attr-oid">attr-oid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-oid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-attr-printable">attr-printable</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-printable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-attr-string">attr-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-attr-to-asn1">attr-to-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-attr-utf8">attr-utf8</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-utf8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-attr-value">attr-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">attr-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-common-name">common-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">common-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-country">country</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">country</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-crl-extensions">crl-extensions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code></li><li><a class="syn-name" href="#v-crl-from-parts">crl-from-parts</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-from-parts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a></code></li><li><a class="syn-name" href="#v-crl-issuer">crl-issuer</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-issuer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-crl-next-update">crl-next-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-next-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-crl-raw">crl-raw</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-crl-raw-tbs">crl-raw-tbs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-raw-tbs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-crl-revoked-certificates">crl-revoked-certificates</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-revoked-certificates</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a></code></li><li><a class="syn-name" href="#v-crl-signature">crl-signature</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-signature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-crl-signature-algorithm">crl-signature-algorithm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-signature-algorithm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code></li><li><a class="syn-name" href="#v-crl-tbs-signature-algorithm">crl-tbs-signature-algorithm</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-tbs-signature-algorithm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code></li><li><a class="syn-name" href="#v-crl-this-update">crl-this-update</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-this-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-crl-version">crl-version</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">crl-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-decode-time">decode-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">decode-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-der-element-bounds">der-element-bounds</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">der-element-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-der-first-child-bytes">der-first-child-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">der-first-child-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-der-split-sequence">der-split-sequence</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">der-split-sequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code></li><li><a class="syn-name" href="#v-encode-time">encode-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">encode-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-error-message">error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ext-critical">ext-critical</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ext-critical</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ext-from-asn1">ext-from-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ext-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code></li><li><a class="syn-name" href="#v-ext-oid">ext-oid</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ext-oid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-ext-to-asn1">ext-to-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ext-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-ext-value">ext-value</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ext-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-extension">extension</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">extension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code></li><li><a class="syn-name" href="#v-find-extension">find-extension</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">find-extension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code></li><li><a class="syn-name" href="#v-locality">locality</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">locality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-marshal-crl">marshal-crl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-crl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-marshal-name">marshal-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-marshal-tbs-crl">marshal-tbs-crl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">marshal-tbs-crl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code></li><li><a class="syn-name" href="#v-name-add-attr">name-add-attr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-add-attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-name-add-rdn">name-add-rdn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-add-rdn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-name-empty">name-empty</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-name-equal">name-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-name-from-asn1">name-from-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-name-from-rdns">name-from-rdns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-from-rdns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-name-rdns">name-rdns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-rdns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a></code></li><li><a class="syn-name" href="#v-name-to-asn1">name-to-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-name-to-canonical-string">name-to-canonical-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-to-canonical-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-name-to-string">name-to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">name-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-oid-common-name">oid-common-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-common-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-country">oid-country</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-country</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-equal">oid-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-oid-from-string">oid-from-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code></li><li><a class="syn-name" href="#v-oid-locality">oid-locality</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-locality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-organization">oid-organization</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-organization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-organizational-unit">oid-organizational-unit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-organizational-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-postal-code">oid-postal-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-postal-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-province">oid-province</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-province</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-serial-number">oid-serial-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-serial-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-street-address">oid-street-address</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-street-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-oid-to-string">oid-to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">oid-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-organization">organization</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">organization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-organizational-unit">organizational-unit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">organizational-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-parse-crl">parse-crl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-crl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a></code></li><li><a class="syn-name" href="#v-parse-name">parse-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">parse-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-postal-code">postal-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">postal-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-province">province</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">province</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-rdn">rdn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rdn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a></code></li><li><a class="syn-name" href="#v-rdn-attrs">rdn-attrs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rdn-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code></li><li><a class="syn-name" href="#v-rdn-equal">rdn-equal</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rdn-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-rdn-from-asn1">rdn-from-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rdn-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a></code></li><li><a class="syn-name" href="#v-rdn-to-asn1">rdn-to-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rdn-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-revoked-certificate">revoked-certificate</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">revoked-certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a></code></li><li><a class="syn-name" href="#v-revoked-extensions">revoked-extensions</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">revoked-extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code></li><li><a class="syn-name" href="#v-revoked-from-asn1">revoked-from-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">revoked-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a></code></li><li><a class="syn-name" href="#v-revoked-serial">revoked-serial</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">revoked-serial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code></li><li><a class="syn-name" href="#v-revoked-time">revoked-time</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">revoked-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code></li><li><a class="syn-name" href="#v-revoked-to-asn1">revoked-to-asn1</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">revoked-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code></li><li><a class="syn-name" href="#v-serial-number">serial-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">serial-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-street-address">street-address</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">street-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-with-common-name">with-common-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-common-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-country">with-country</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-country</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-extra-attr">with-extra-attr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-extra-attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-locality">with-locality</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-locality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-organization">with-organization</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-organization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-organizational-unit">with-organizational-unit</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-organizational-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-postal-code">with-postal-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-postal-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-province">with-province</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-province</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-serial-number">with-serial-number</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-serial-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li><li><a class="syn-name" href="#v-with-street-address">with-street-address</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">with-street-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-AlgorithmIdentifier">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">AlgorithmIdentifier</strong></code><span class="doc-sig-links"><a href="#t-AlgorithmIdentifier" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L832" title="View source at line 832">Source</a></span></div>
<div class="doc-body">

An X.509 AlgorithmIdentifier pairing an algorithm OID with optional parameters.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-AlgorithmIdentifier"><code><strong class="tok-constructor">AlgorithmIdentifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code><div class="doc-child-prose">Algorithm OID and optional ASN.1 parameters.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Attr">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Attr</strong></code><span class="doc-sig-links"><a href="#t-Attr" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L384" title="View source at line 384">Source</a></span></div>
<div class="doc-body">

A single X.501 AttributeTypeAndValue pairing an OID with an ASN.1 value.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Attr"><code><strong class="tok-constructor">Attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code><div class="doc-child-prose">Attribute type OID and ASN.1 value.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Crl">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Crl</strong></code><span class="doc-sig-links"><a href="#t-Crl" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L995" title="View source at line 995">Source</a></span></div>
<div class="doc-body">

A parsed or constructed X.509 Certificate Revocation List (RFC 5280 CertificateList).

</div>
</article>

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L73" title="View source at line 73">Source</a></span></div>
<div class="doc-body">

An error encountered while parsing or validating a PKIX structure.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Asn1Error"><code><strong class="tok-constructor">Asn1Error</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Error" title="text/asn1.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a></code><div class="doc-child-prose">Underlying ASN.1 DER decoding failed.</div></li><li id="k-InvalidStructure"><code><strong class="tok-constructor">InvalidStructure</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a></code><div class="doc-child-prose">A DER element did not match the expected PKIX schema.</div></li><li id="k-InvalidTime"><code><strong class="tok-constructor">InvalidTime</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a></code><div class="doc-child-prose">A UTCTime or GeneralizedTime field was malformed or out of I64 range.</div></li><li id="k-InvalidOid"><code><strong class="tok-constructor">InvalidOid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a></code><div class="doc-child-prose">A dotted object identifier string could not be parsed.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Extension">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Extension</strong></code><span class="doc-sig-links"><a href="#t-Extension" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L873" title="View source at line 873">Source</a></span></div>
<div class="doc-body">

An X.509 v3 extension (RFC 5280 Section 4.1).

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Extension"><code><strong class="tok-constructor">Extension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code><div class="doc-child-prose">Extension OID, critical flag, and raw DER extnValue octets.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-PkixName">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">PkixName</strong></code><span class="doc-sig-links"><a href="#t-PkixName" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L545" title="View source at line 545">Source</a></span></div>
<div class="doc-body">

An X.509 distinguished name represented as an ordered sequence of RDNs.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-PkixName"><code><strong class="tok-constructor">PkixName</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><div class="doc-child-prose">The RDNSequence preserving exact order and multi-valued RDNs.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Rdn">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Rdn</strong></code><span class="doc-sig-links"><a href="#t-Rdn" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L499" title="View source at line 499">Source</a></span></div>
<div class="doc-body">

A RelativeDistinguishedName: a SET OF AttributeTypeAndValue.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Rdn"><code><strong class="tok-constructor">Rdn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a></code><div class="doc-child-prose">Attributes belonging to this RDN.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-RevokedCertificate">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">RevokedCertificate</strong></code><span class="doc-sig-links"><a href="#t-RevokedCertificate" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L936" title="View source at line 936">Source</a></span></div>
<div class="doc-body">

One entry in a CRL's revokedCertificates sequence.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RevokedCertificate"><code><strong class="tok-constructor">RevokedCertificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a></code><div class="doc-child-prose">Revoked certificate serial number, revocation Unix timestamp, and entry extensions.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-alg-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alg-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-alg-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L865" title="View source at line 865">Source</a></span></div>
<div class="doc-body">

Return True iff two `PkixAlgorithmIdentifier` values have identical DER encodings.

</div>
</article>

<article class="doc-entry" id="v-alg-from-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alg-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code><span class="doc-sig-links"><a href="#v-alg-from-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L856" title="View source at line 856">Source</a></span></div>
<div class="doc-body">

Decode an ASN.1 AlgorithmIdentifier SEQUENCE.

</div>
</article>

<article class="doc-entry" id="v-alg-oid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alg-oid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-alg-oid" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L841" title="View source at line 841">Source</a></span></div>
<div class="doc-body">

Return the OID of a `PkixAlgorithmIdentifier`.

</div>
</article>

<article class="doc-entry" id="v-alg-params">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alg-params</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-alg-params" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L845" title="View source at line 845">Source</a></span></div>
<div class="doc-body">

Return the optional ASN.1 parameters of a `PkixAlgorithmIdentifier`.

</div>
</article>

<article class="doc-entry" id="v-alg-to-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">alg-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-alg-to-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L849" title="View source at line 849">Source</a></span></div>
<div class="doc-body">

Encode a `PkixAlgorithmIdentifier` as an ASN.1 SEQUENCE.

</div>
</article>

<article class="doc-entry" id="v-algorithm-identifier">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">algorithm-identifier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code><span class="doc-sig-links"><a href="#v-algorithm-identifier" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L837" title="View source at line 837">Source</a></span></div>
<div class="doc-body">

Construct a `PkixAlgorithmIdentifier`.

</div>
</article>

<article class="doc-entry" id="v-attr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-attr" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L389" title="View source at line 389">Source</a></span></div>
<div class="doc-body">

Construct a `PkixAttr` from an OID and ASN.1 value.

</div>
</article>

<article class="doc-entry" id="v-attr-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-attr-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L489" title="View source at line 489">Source</a></span></div>
<div class="doc-body">

Return True iff two `PkixAttr` values have the same OID and identical DER-encoded value.

</div>
</article>

<article class="doc-entry" id="v-attr-for-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-for-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-attr-for-string" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

Construct a string `PkixAttr` using PrintableString when all bytes are valid PrintableString characters, else UTF8String.

</div>
</article>

<article class="doc-entry" id="v-attr-from-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-attr-from-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L481" title="View source at line 481">Source</a></span></div>
<div class="doc-body">

Decode an ASN.1 AttributeTypeAndValue into a `PkixAttr`.

</div>
</article>

<article class="doc-entry" id="v-attr-oid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-oid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-attr-oid" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L393" title="View source at line 393">Source</a></span></div>
<div class="doc-body">

Return the OID of a `PkixAttr`.

</div>
</article>

<article class="doc-entry" id="v-attr-printable">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-printable</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-attr-printable" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Construct a PrintableString `PkixAttr`.

</div>
</article>

<article class="doc-entry" id="v-attr-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-attr-string" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L432" title="View source at line 432">Source</a></span></div>
<div class="doc-body">

Extract the UTF-8 string value of a `PkixAttr`, decoding BMPString (UTF-16BE) and Latin-1/T61 strings as well.

</div>
</article>

<article class="doc-entry" id="v-attr-to-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-attr-to-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L476" title="View source at line 476">Source</a></span></div>
<div class="doc-body">

Encode a `PkixAttr` as an ASN.1 SEQUENCE { OBJECT IDENTIFIER, ANY }.

</div>
</article>

<article class="doc-entry" id="v-attr-utf8">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-utf8</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-attr-utf8" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L401" title="View source at line 401">Source</a></span></div>
<div class="doc-body">

Construct a UTF8String `PkixAttr`.

</div>
</article>

<article class="doc-entry" id="v-attr-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">attr-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-attr-value" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Return the raw ASN.1 value of a `PkixAttr`.

</div>
</article>

<article class="doc-entry" id="v-common-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">common-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-common-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L644" title="View source at line 644">Source</a></span></div>
<div class="doc-body">

Extract the CommonName (OID 2.5.4.3), if present.

</div>
</article>

<article class="doc-entry" id="v-country">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">country</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-country" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L652" title="View source at line 652">Source</a></span></div>
<div class="doc-body">

Extract all Country (OID 2.5.4.6) values.

</div>
</article>

<article class="doc-entry" id="v-crl-extensions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code><span class="doc-sig-links"><a href="#v-crl-extensions" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1043" title="View source at line 1043">Source</a></span></div>
<div class="doc-body">

Return the CRL extensions.

</div>
</article>

<article class="doc-entry" id="v-crl-from-parts">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-from-parts</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a></code><span class="doc-sig-links"><a href="#v-crl-from-parts" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1001" title="View source at line 1001">Source</a></span></div>
<div class="doc-body">

Construct a `PkixCrl` from its constituent fields and signature.

</div>
</article>

<article class="doc-entry" id="v-crl-issuer">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-issuer</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-crl-issuer" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1027" title="View source at line 1027">Source</a></span></div>
<div class="doc-body">

Return the CRL issuer distinguished name.

</div>
</article>

<article class="doc-entry" id="v-crl-next-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-next-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-crl-next-update" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1035" title="View source at line 1035">Source</a></span></div>
<div class="doc-body">

Return the optional CRL nextUpdate timestamp in Unix seconds.

</div>
</article>

<article class="doc-entry" id="v-crl-raw">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-raw</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-crl-raw" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1059" title="View source at line 1059">Source</a></span></div>
<div class="doc-body">

Return the complete DER encoding of the CRL.

</div>
</article>

<article class="doc-entry" id="v-crl-raw-tbs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-raw-tbs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-crl-raw-tbs" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1047" title="View source at line 1047">Source</a></span></div>
<div class="doc-body">

Return the exact raw DER bytes of the TBSCertList signed by the issuer.

</div>
</article>

<article class="doc-entry" id="v-crl-revoked-certificates">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-revoked-certificates</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a></code><span class="doc-sig-links"><a href="#v-crl-revoked-certificates" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1039" title="View source at line 1039">Source</a></span></div>
<div class="doc-body">

Return the list of revoked certificate entries.

</div>
</article>

<article class="doc-entry" id="v-crl-signature">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-signature</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-crl-signature" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1055" title="View source at line 1055">Source</a></span></div>
<div class="doc-body">

Return the raw signature bytes.

</div>
</article>

<article class="doc-entry" id="v-crl-signature-algorithm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-signature-algorithm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code><span class="doc-sig-links"><a href="#v-crl-signature-algorithm" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1051" title="View source at line 1051">Source</a></span></div>
<div class="doc-body">

Return the outer signature algorithm identifier.

</div>
</article>

<article class="doc-entry" id="v-crl-tbs-signature-algorithm">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-tbs-signature-algorithm</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a></code><span class="doc-sig-links"><a href="#v-crl-tbs-signature-algorithm" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1023" title="View source at line 1023">Source</a></span></div>
<div class="doc-body">

Return the inner TBS signature algorithm identifier.

</div>
</article>

<article class="doc-entry" id="v-crl-this-update">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-this-update</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-crl-this-update" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1031" title="View source at line 1031">Source</a></span></div>
<div class="doc-body">

Return the CRL thisUpdate timestamp in Unix seconds.

</div>
</article>

<article class="doc-entry" id="v-crl-version">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">crl-version</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-crl-version" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1019" title="View source at line 1019">Source</a></span></div>
<div class="doc-body">

Return the CRL version (1 for v1, 2 for v2).

</div>
</article>

<article class="doc-entry" id="v-decode-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">decode-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-decode-time" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L322" title="View source at line 322">Source</a></span></div>
<div class="doc-body">

Decode an ASN.1 UTCTime or GeneralizedTime into Unix seconds (I64).

</div>
</article>

<article class="doc-entry" id="v-der-element-bounds">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">der-element-bounds</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>, <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-der-element-bounds" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L238" title="View source at line 238">Source</a></span></div>
<div class="doc-body">

Locate the DER element starting at offset `start`: returns Some (start, content-start, end).

</div>
</article>

<article class="doc-entry" id="v-der-first-child-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">der-first-child-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-der-first-child-bytes" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L289" title="View source at line 289">Source</a></span></div>
<div class="doc-body">

Extract the exact raw DER bytes of the first child element of a top-level DER SEQUENCE.
Used to obtain exact wire TBS bytes for signature verification.

</div>
</article>

<article class="doc-entry" id="v-der-split-sequence">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">der-split-sequence</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a>)</code><span class="doc-sig-links"><a href="#v-der-split-sequence" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L303" title="View source at line 303">Source</a></span></div>
<div class="doc-body">

Split a buffer of concatenated top-level DER elements into individual raw element slices.

</div>
</article>

<article class="doc-entry" id="v-encode-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">encode-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-encode-time" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L330" title="View source at line 330">Source</a></span></div>
<div class="doc-body">

Encode Unix seconds (I64) as RFC 5280 Time: UTCTime for years 1950..2049, GeneralizedTime otherwise.

</div>
</article>

<article class="doc-entry" id="v-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-error-message" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

Render a PKIX error as a human-readable diagnostic message.

</div>
</article>

<article class="doc-entry" id="v-ext-critical">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ext-critical</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ext-critical" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L886" title="View source at line 886">Source</a></span></div>
<div class="doc-body">

Return whether a `PkixExtension` is marked critical.

</div>
</article>

<article class="doc-entry" id="v-ext-from-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ext-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code><span class="doc-sig-links"><a href="#v-ext-from-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L901" title="View source at line 901">Source</a></span></div>
<div class="doc-body">

Decode an ASN.1 Extension SEQUENCE.

</div>
</article>

<article class="doc-entry" id="v-ext-oid">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ext-oid</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-ext-oid" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L882" title="View source at line 882">Source</a></span></div>
<div class="doc-body">

Return the OID of a `PkixExtension`.

</div>
</article>

<article class="doc-entry" id="v-ext-to-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ext-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-ext-to-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L894" title="View source at line 894">Source</a></span></div>
<div class="doc-body">

Encode a `PkixExtension` as ASN.1 DER (omitting critical BOOLEAN when False per DER DEFAULT).

</div>
</article>

<article class="doc-entry" id="v-ext-value">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ext-value</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-ext-value" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L890" title="View source at line 890">Source</a></span></div>
<div class="doc-body">

Return the raw DER value bytes of a `PkixExtension`.

</div>
</article>

<article class="doc-entry" id="v-extension">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">extension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code><span class="doc-sig-links"><a href="#v-extension" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L878" title="View source at line 878">Source</a></span></div>
<div class="doc-body">

Construct a `PkixExtension`.

</div>
</article>

<article class="doc-entry" id="v-find-extension">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">find-extension</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code><span class="doc-sig-links"><a href="#v-find-extension" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L912" title="View source at line 912">Source</a></span></div>
<div class="doc-body">

Find the first extension with the given OID in a list.

</div>
</article>

<article class="doc-entry" id="v-locality">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">locality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-locality" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L664" title="View source at line 664">Source</a></span></div>
<div class="doc-body">

Extract all Locality (OID 2.5.4.7) values.

</div>
</article>

<article class="doc-entry" id="v-marshal-crl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-crl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-crl" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1073" title="View source at line 1073">Source</a></span></div>
<div class="doc-body">

Marshal a `PkixCrl` to DER bytes.

</div>
</article>

<article class="doc-entry" id="v-marshal-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L814" title="View source at line 814">Source</a></span></div>
<div class="doc-body">

Marshal a `PkixName` to DER bytes.

</div>
</article>

<article class="doc-entry" id="v-marshal-tbs-crl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">marshal-tbs-crl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-AlgorithmIdentifier" title="crypto/pkix.AlgorithmIdentifier">AlgorithmIdentifier</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a></code><span class="doc-sig-links"><a href="#v-marshal-tbs-crl" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1063" title="View source at line 1063">Source</a></span></div>
<div class="doc-body">

Marshal the TBSCertList portion of a CRL to DER bytes.

</div>
</article>

<article class="doc-entry" id="v-name-add-attr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-add-attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-name-add-attr" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L567" title="View source at line 567">Source</a></span></div>
<div class="doc-body">

Append a single-attribute RDN to a `PkixName`.

</div>
</article>

<article class="doc-entry" id="v-name-add-rdn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-add-rdn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-name-add-rdn" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L562" title="View source at line 562">Source</a></span></div>
<div class="doc-body">

Append one `PkixRdn` to the end of a `PkixName`.

</div>
</article>

<article class="doc-entry" id="v-name-empty">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-empty</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-name-empty" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L550" title="View source at line 550">Source</a></span></div>
<div class="doc-body">

An empty distinguished name.

</div>
</article>

<article class="doc-entry" id="v-name-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-name-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L824" title="View source at line 824">Source</a></span></div>
<div class="doc-body">

Return True iff two `PkixName` values have identical canonical DER encodings.

</div>
</article>

<article class="doc-entry" id="v-name-from-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-name-from-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L800" title="View source at line 800">Source</a></span></div>
<div class="doc-body">

Decode an ASN.1 RDNSequence into a `PkixName`.

</div>
</article>

<article class="doc-entry" id="v-name-from-rdns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-from-rdns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-name-from-rdns" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L554" title="View source at line 554">Source</a></span></div>
<div class="doc-body">

Construct a `PkixName` from an explicit RDN sequence.

</div>
</article>

<article class="doc-entry" id="v-name-rdns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-rdns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a></code><span class="doc-sig-links"><a href="#v-name-rdns" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L558" title="View source at line 558">Source</a></span></div>
<div class="doc-body">

Return the RDN sequence of a `PkixName`.

</div>
</article>

<article class="doc-entry" id="v-name-to-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-name-to-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L789" title="View source at line 789">Source</a></span></div>
<div class="doc-body">

Encode a `PkixName` to its ASN.1 RDNSequence tree.

</div>
</article>

<article class="doc-entry" id="v-name-to-canonical-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-to-canonical-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name-to-canonical-string" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L698" title="View source at line 698">Source</a></span></div>
<div class="doc-body">

Format a `PkixName` in canonical attribute-type order with non-standard attributes placed at the end.

</div>
</article>

<article class="doc-entry" id="v-name-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">name-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-name-to-string" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L694" title="View source at line 694">Source</a></span></div>
<div class="doc-body">

Format a `PkixName` according to RFC 4514 (RDNs in reverse order, joined by ",", multi-valued RDNs by "+").

</div>
</article>

<article class="doc-entry" id="v-oid-common-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-common-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-common-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.3 (commonName / CN).

</div>
</article>

<article class="doc-entry" id="v-oid-country">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-country</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-country" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.6 (countryName / C).

</div>
</article>

<article class="doc-entry" id="v-oid-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-oid-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L172" title="View source at line 172">Source</a></span></div>
<div class="doc-body">

Return True iff two OID arc lists are identical.

</div>
</article>

<article class="doc-entry" id="v-oid-from-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-from-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a>)</code><span class="doc-sig-links"><a href="#v-oid-from-string" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L190" title="View source at line 190">Source</a></span></div>
<div class="doc-body">

Parse a dotted-decimal OID string (at least two valid arcs, first arc 0..2).

</div>
</article>

<article class="doc-entry" id="v-oid-locality">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-locality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-locality" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.7 (localityName / L).

</div>
</article>

<article class="doc-entry" id="v-oid-organization">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-organization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-organization" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L160" title="View source at line 160">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.10 (organizationName / O).

</div>
</article>

<article class="doc-entry" id="v-oid-organizational-unit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-organizational-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-organizational-unit" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L164" title="View source at line 164">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.11 (organizationalUnitName / OU).

</div>
</article>

<article class="doc-entry" id="v-oid-postal-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-postal-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-postal-code" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L168" title="View source at line 168">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.17 (postalCode / POSTALCODE).

</div>
</article>

<article class="doc-entry" id="v-oid-province">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-province</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-province" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.8 (stateOrProvinceName / ST).

</div>
</article>

<article class="doc-entry" id="v-oid-serial-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-serial-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-serial-number" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.5 (serialNumber / SERIALNUMBER).

</div>
</article>

<article class="doc-entry" id="v-oid-street-address">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-street-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-oid-street-address" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L156" title="View source at line 156">Source</a></span></div>
<div class="doc-body">

OID 2.5.4.9 (streetAddress / STREET).

</div>
</article>

<article class="doc-entry" id="v-oid-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">oid-to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-oid-to-string" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L180" title="View source at line 180">Source</a></span></div>
<div class="doc-body">

Format an OID arc list in dotted-decimal notation (e.g. "2.5.4.3").

</div>
</article>

<article class="doc-entry" id="v-organization">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">organization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-organization" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L656" title="View source at line 656">Source</a></span></div>
<div class="doc-body">

Extract all Organization (OID 2.5.4.10) values.

</div>
</article>

<article class="doc-entry" id="v-organizational-unit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">organizational-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-organizational-unit" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L660" title="View source at line 660">Source</a></span></div>
<div class="doc-body">

Extract all OrganizationalUnit (OID 2.5.4.11) values.

</div>
</article>

<article class="doc-entry" id="v-parse-crl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-crl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Crl" title="crypto/pkix.Crl">Crl</a></code><span class="doc-sig-links"><a href="#v-parse-crl" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L1077" title="View source at line 1077">Source</a></span></div>
<div class="doc-body">

Parse a DER-encoded X.509 Certificate Revocation List (RFC 5280 CertificateList).

</div>
</article>

<article class="doc-entry" id="v-parse-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">parse-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-parse-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L818" title="View source at line 818">Source</a></span></div>
<div class="doc-body">

Parse a DER-encoded `PkixName`.

</div>
</article>

<article class="doc-entry" id="v-postal-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">postal-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-postal-code" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L676" title="View source at line 676">Source</a></span></div>
<div class="doc-body">

Extract all PostalCode (OID 2.5.4.17) values.

</div>
</article>

<article class="doc-entry" id="v-province">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">province</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-province" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L668" title="View source at line 668">Source</a></span></div>
<div class="doc-body">

Extract all Province/State (OID 2.5.4.8) values.

</div>
</article>

<article class="doc-entry" id="v-rdn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rdn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a></code><span class="doc-sig-links"><a href="#v-rdn" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L504" title="View source at line 504">Source</a></span></div>
<div class="doc-body">

Construct a `PkixRdn` from a list of attributes.

</div>
</article>

<article class="doc-entry" id="v-rdn-attrs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rdn-attrs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a></code><span class="doc-sig-links"><a href="#v-rdn-attrs" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L508" title="View source at line 508">Source</a></span></div>
<div class="doc-body">

Return the attributes contained in a `PkixRdn`.

</div>
</article>

<article class="doc-entry" id="v-rdn-equal">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rdn-equal</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-rdn-equal" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L537" title="View source at line 537">Source</a></span></div>
<div class="doc-body">

Return True iff two `PkixRdn` values have equal DER encodings.

</div>
</article>

<article class="doc-entry" id="v-rdn-from-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rdn-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a></code><span class="doc-sig-links"><a href="#v-rdn-from-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L523" title="View source at line 523">Source</a></span></div>
<div class="doc-body">

Decode an ASN.1 SET into a `PkixRdn`.

</div>
</article>

<article class="doc-entry" id="v-rdn-to-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rdn-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Rdn" title="crypto/pkix.Rdn">Rdn</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-rdn-to-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L512" title="View source at line 512">Source</a></span></div>
<div class="doc-body">

Encode a `PkixRdn` as an ASN.1 SET OF AttributeTypeAndValue.

</div>
</article>

<article class="doc-entry" id="v-revoked-certificate">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">revoked-certificate</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a></code><span class="doc-sig-links"><a href="#v-revoked-certificate" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L941" title="View source at line 941">Source</a></span></div>
<div class="doc-body">

Construct a `PkixRevokedCertificate`.

</div>
</article>

<article class="doc-entry" id="v-revoked-extensions">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">revoked-extensions</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Extension" title="crypto/pkix.Extension">Extension</a></code><span class="doc-sig-links"><a href="#v-revoked-extensions" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L953" title="View source at line 953">Source</a></span></div>
<div class="doc-body">

Return any CRL entry extensions attached to this revoked certificate entry.

</div>
</article>

<article class="doc-entry" id="v-revoked-from-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">revoked-from-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Error" title="crypto/pkix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a></code><span class="doc-sig-links"><a href="#v-revoked-from-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L964" title="View source at line 964">Source</a></span></div>
<div class="doc-body">

Decode an ASN.1 revokedCertificate entry.

</div>
</article>

<article class="doc-entry" id="v-revoked-serial">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">revoked-serial</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/int/" title="Int">Int</a></code><span class="doc-sig-links"><a href="#v-revoked-serial" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L945" title="View source at line 945">Source</a></span></div>
<div class="doc-body">

Return the revoked certificate's serial number.

</div>
</article>

<article class="doc-entry" id="v-revoked-time">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">revoked-time</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a></code><span class="doc-sig-links"><a href="#v-revoked-time" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L949" title="View source at line 949">Source</a></span></div>
<div class="doc-body">

Return the revocation time in Unix seconds.

</div>
</article>

<article class="doc-entry" id="v-revoked-to-asn1">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">revoked-to-asn1</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-RevokedCertificate" title="crypto/pkix.RevokedCertificate">RevokedCertificate</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/text/asn1/#t-Asn1" title="text/asn1.Asn1">Asn1</a></code><span class="doc-sig-links"><a href="#v-revoked-to-asn1" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L957" title="View source at line 957">Source</a></span></div>
<div class="doc-body">

Encode a `PkixRevokedCertificate` to ASN.1.

</div>
</article>

<article class="doc-entry" id="v-serial-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">serial-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/option/#t-Option" title="data/core.Option">Option</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-serial-number" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L648" title="View source at line 648">Source</a></span></div>
<div class="doc-body">

Extract the SerialNumber (OID 2.5.4.5), if present.

</div>
</article>

<article class="doc-entry" id="v-street-address">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">street-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-street-address" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L672" title="View source at line 672">Source</a></span></div>
<div class="doc-body">

Extract all StreetAddress (OID 2.5.4.9) values.

</div>
</article>

<article class="doc-entry" id="v-with-common-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-common-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-common-name" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L571" title="View source at line 571">Source</a></span></div>
<div class="doc-body">

Append a CommonName (CN) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-country">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-country</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-country" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L579" title="View source at line 579">Source</a></span></div>
<div class="doc-body">

Append a Country (C) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-extra-attr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-extra-attr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-Attr" title="crypto/pkix.Attr">Attr</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-extra-attr" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L607" title="View source at line 607">Source</a></span></div>
<div class="doc-body">

Append an arbitrary attribute RDN to a `PkixName`.

</div>
</article>

<article class="doc-entry" id="v-with-locality">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-locality</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-locality" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L591" title="View source at line 591">Source</a></span></div>
<div class="doc-body">

Append a Locality (L) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-organization">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-organization</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-organization" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L583" title="View source at line 583">Source</a></span></div>
<div class="doc-body">

Append an Organization (O) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-organizational-unit">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-organizational-unit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-organizational-unit" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L587" title="View source at line 587">Source</a></span></div>
<div class="doc-body">

Append an OrganizationalUnit (OU) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-postal-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-postal-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-postal-code" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L603" title="View source at line 603">Source</a></span></div>
<div class="doc-body">

Append a PostalCode (POSTALCODE) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-province">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-province</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-province" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L595" title="View source at line 595">Source</a></span></div>
<div class="doc-body">

Append a Province/State (ST) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-serial-number">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-serial-number</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-serial-number" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L575" title="View source at line 575">Source</a></span></div>
<div class="doc-body">

Append a SerialNumber (SERIALNUMBER) RDN.

</div>
</article>

<article class="doc-entry" id="v-with-street-address">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">with-street-address</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/crypto/pkix/#t-PkixName" title="crypto/pkix.PkixName">PkixName</a></code><span class="doc-sig-links"><a href="#v-with-street-address" title="Permalink">#</a><a href="/packages/stdlib/crypto/pkix/source/#L599" title="View source at line 599">Source</a></span></div>
<div class="doc-body">

Append a StreetAddress (STREET) RDN.

</div>
</article>
