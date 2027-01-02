# prim/wide

Leaf inline-LLVM 128-bit SIMD lane primitives and target-guarded hardware AES/CLMUL instructions (AES-NI, ARMv8 AES, PCLMULQDQ, PMULL) with portable fallbacks, re-exported through data/wide and shared directly by data/string.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import prim/wide</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/prim/wide/source/">View source</a><a href="/packages/search/?q=%2Bprim/wide">Search module</a><a href="/reference-sources/prim/wide.cinch" download="wide.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [prim/machine](machine.md).

<details class="doc-notes"><summary>Module notes</summary>

Portable 128-bit SIMD lane primitives and hardware AES/CLMUL leaf instructions over U128.
Every lane operation treats a U128 as a packed vector with lane 0 in the
least-significant bits. Target-guarded hardware bodies (AES-NI, ARMv8 AES,
PCLMULQDQ, PMULL) carry explicit `when` guards and portable fallbacks, and
are re-exported through Data.Wide.

</details>

<details class="doc-synopsis"><summary>Synopsis (176 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#c-Adx">Adx</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Adx</strong></code></li><li><a class="syn-name" href="#c-AesNi">AesNi</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AesNi</strong></code></li><li><a class="syn-name" href="#c-AmxBf16">AmxBf16</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AmxBf16</strong></code></li><li><a class="syn-name" href="#c-AmxInt8">AmxInt8</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AmxInt8</strong></code></li><li><a class="syn-name" href="#c-AmxTile">AmxTile</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AmxTile</strong></code></li><li><a class="syn-name" href="#c-ArmAes">ArmAes</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmAes</strong></code></li><li><a class="syn-name" href="#c-ArmBf16">ArmBf16</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmBf16</strong></code></li><li><a class="syn-name" href="#c-ArmBti">ArmBti</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmBti</strong></code></li><li><a class="syn-name" href="#c-ArmCrc32">ArmCrc32</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmCrc32</strong></code></li><li><a class="syn-name" href="#c-ArmCssc">ArmCssc</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmCssc</strong></code></li><li><a class="syn-name" href="#c-ArmDgh">ArmDgh</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmDgh</strong></code></li><li><a class="syn-name" href="#c-ArmDit">ArmDit</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmDit</strong></code></li><li><a class="syn-name" href="#c-ArmDotProd">ArmDotProd</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmDotProd</strong></code></li><li><a class="syn-name" href="#c-ArmFcma">ArmFcma</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFcma</strong></code></li><li><a class="syn-name" href="#c-ArmFhm">ArmFhm</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFhm</strong></code></li><li><a class="syn-name" href="#c-ArmFlagm">ArmFlagm</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFlagm</strong></code></li><li><a class="syn-name" href="#c-ArmFlagm2">ArmFlagm2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFlagm2</strong></code></li><li><a class="syn-name" href="#c-ArmFp16">ArmFp16</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFp16</strong></code></li><li><a class="syn-name" href="#c-ArmFrintts">ArmFrintts</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFrintts</strong></code></li><li><a class="syn-name" href="#c-ArmI8mm">ArmI8mm</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmI8mm</strong></code></li><li><a class="syn-name" href="#c-ArmJscvt">ArmJscvt</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmJscvt</strong></code></li><li><a class="syn-name" href="#c-ArmLse">ArmLse</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmLse</strong></code></li><li><a class="syn-name" href="#c-ArmLse2">ArmLse2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmLse2</strong></code></li><li><a class="syn-name" href="#c-ArmMops">ArmMops</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmMops</strong></code></li><li><a class="syn-name" href="#c-ArmMte">ArmMte</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmMte</strong></code></li><li><a class="syn-name" href="#c-ArmPaca">ArmPaca</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmPaca</strong></code></li><li><a class="syn-name" href="#c-ArmPmull">ArmPmull</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmPmull</strong></code></li><li><a class="syn-name" href="#c-ArmRand">ArmRand</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRand</strong></code></li><li><a class="syn-name" href="#c-ArmRcpc">ArmRcpc</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRcpc</strong></code></li><li><a class="syn-name" href="#c-ArmRcpc2">ArmRcpc2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRcpc2</strong></code></li><li><a class="syn-name" href="#c-ArmRcpc3">ArmRcpc3</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRcpc3</strong></code></li><li><a class="syn-name" href="#c-ArmRdm">ArmRdm</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRdm</strong></code></li><li><a class="syn-name" href="#c-ArmSb">ArmSb</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSb</strong></code></li><li><a class="syn-name" href="#c-ArmSha2">ArmSha2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSha2</strong></code></li><li><a class="syn-name" href="#c-ArmSha3">ArmSha3</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSha3</strong></code></li><li><a class="syn-name" href="#c-ArmSha512">ArmSha512</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSha512</strong></code></li><li><a class="syn-name" href="#c-ArmSm3">ArmSm3</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSm3</strong></code></li><li><a class="syn-name" href="#c-ArmSm4">ArmSm4</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSm4</strong></code></li><li><a class="syn-name" href="#c-ArmSme">ArmSme</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSme</strong></code></li><li><a class="syn-name" href="#c-ArmSme2">ArmSme2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSme2</strong></code></li><li><a class="syn-name" href="#c-ArmSme2p1">ArmSme2p1</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSme2p1</strong></code></li><li><a class="syn-name" href="#c-ArmSmeF64f64">ArmSmeF64f64</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSmeF64f64</strong></code></li><li><a class="syn-name" href="#c-ArmSmeFa64">ArmSmeFa64</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSmeFa64</strong></code></li><li><a class="syn-name" href="#c-ArmSmeI16i64">ArmSmeI16i64</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSmeI16i64</strong></code></li><li><a class="syn-name" href="#c-ArmSve">ArmSve</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve</strong></code></li><li><a class="syn-name" href="#c-ArmSve2">ArmSve2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2</strong></code></li><li><a class="syn-name" href="#c-ArmSve2Aes">ArmSve2Aes</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Aes</strong></code></li><li><a class="syn-name" href="#c-ArmSve2BitPerm">ArmSve2BitPerm</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2BitPerm</strong></code></li><li><a class="syn-name" href="#c-ArmSve2Pmull">ArmSve2Pmull</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Pmull</strong></code></li><li><a class="syn-name" href="#c-ArmSve2Sha3">ArmSve2Sha3</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Sha3</strong></code></li><li><a class="syn-name" href="#c-ArmSve2Sm4">ArmSve2Sm4</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Sm4</strong></code></li><li><a class="syn-name" href="#c-ArmSve2p1">ArmSve2p1</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2p1</strong></code></li><li><a class="syn-name" href="#c-Avx">Avx</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx</strong></code></li><li><a class="syn-name" href="#c-Avx10_1">Avx10_1</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx10_1</strong></code></li><li><a class="syn-name" href="#c-Avx2">Avx2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx2</strong></code></li><li><a class="syn-name" href="#c-Avx512Bf16">Avx512Bf16</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Bf16</strong></code></li><li><a class="syn-name" href="#c-Avx512Bitalg">Avx512Bitalg</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Bitalg</strong></code></li><li><a class="syn-name" href="#c-Avx512Bw">Avx512Bw</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Bw</strong></code></li><li><a class="syn-name" href="#c-Avx512Cd">Avx512Cd</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Cd</strong></code></li><li><a class="syn-name" href="#c-Avx512Dq">Avx512Dq</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Dq</strong></code></li><li><a class="syn-name" href="#c-Avx512F">Avx512F</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512F</strong></code></li><li><a class="syn-name" href="#c-Avx512Fp16">Avx512Fp16</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Fp16</strong></code></li><li><a class="syn-name" href="#c-Avx512Ifma">Avx512Ifma</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Ifma</strong></code></li><li><a class="syn-name" href="#c-Avx512Vbmi">Avx512Vbmi</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vbmi</strong></code></li><li><a class="syn-name" href="#c-Avx512Vbmi2">Avx512Vbmi2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vbmi2</strong></code></li><li><a class="syn-name" href="#c-Avx512Vl">Avx512Vl</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vl</strong></code></li><li><a class="syn-name" href="#c-Avx512Vnni">Avx512Vnni</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vnni</strong></code></li><li><a class="syn-name" href="#c-Avx512Vpopcntdq">Avx512Vpopcntdq</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vpopcntdq</strong></code></li><li><a class="syn-name" href="#c-AvxIfma">AvxIfma</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxIfma</strong></code></li><li><a class="syn-name" href="#c-AvxNeConvert">AvxNeConvert</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxNeConvert</strong></code></li><li><a class="syn-name" href="#c-AvxVnni">AvxVnni</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxVnni</strong></code></li><li><a class="syn-name" href="#c-AvxVnniInt16">AvxVnniInt16</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxVnniInt16</strong></code></li><li><a class="syn-name" href="#c-AvxVnniInt8">AvxVnniInt8</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxVnniInt8</strong></code></li><li><a class="syn-name" href="#c-Bmi1">Bmi1</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Bmi1</strong></code></li><li><a class="syn-name" href="#c-Bmi2">Bmi2</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Bmi2</strong></code></li><li><a class="syn-name" href="#c-Clmul">Clmul</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Clmul</strong></code></li><li><a class="syn-name" href="#c-F16c">F16c</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">F16c</strong></code></li><li><a class="syn-name" href="#c-Fma">Fma</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Fma</strong></code></li><li><a class="syn-name" href="#c-Fsgsbase">Fsgsbase</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Fsgsbase</strong></code></li><li><a class="syn-name" href="#c-Gfni">Gfni</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Gfni</strong></code></li><li><a class="syn-name" href="#c-Lzcnt">Lzcnt</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Lzcnt</strong></code></li><li><a class="syn-name" href="#c-Movbe">Movbe</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Movbe</strong></code></li><li><a class="syn-name" href="#c-Popcnt">Popcnt</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Popcnt</strong></code></li><li><a class="syn-name" href="#c-Rdrand">Rdrand</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Rdrand</strong></code></li><li><a class="syn-name" href="#c-Rdseed">Rdseed</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Rdseed</strong></code></li><li><a class="syn-name" href="#c-Sha512Ni">Sha512Ni</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sha512Ni</strong></code></li><li><a class="syn-name" href="#c-ShaNi">ShaNi</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ShaNi</strong></code></li><li><a class="syn-name" href="#c-Sm3Ni">Sm3Ni</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sm3Ni</strong></code></li><li><a class="syn-name" href="#c-Sm4Ni">Sm4Ni</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sm4Ni</strong></code></li><li><a class="syn-name" href="#c-Sse3">Sse3</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sse3</strong></code></li><li><a class="syn-name" href="#c-Sse41">Sse41</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sse41</strong></code></li><li><a class="syn-name" href="#c-Sse42">Sse42</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sse42</strong></code></li><li><a class="syn-name" href="#c-Ssse3">Ssse3</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Ssse3</strong></code></li><li><a class="syn-name" href="#c-Vaes">Vaes</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Vaes</strong></code></li><li><a class="syn-name" href="#c-Vpclmulqdq">Vpclmulqdq</a><code class="syn-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Vpclmulqdq</strong></code></li><li><a class="syn-name" href="#v-aes-dec-last">aes-dec-last</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">aes-dec-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-aes-dec-round">aes-dec-round</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">aes-dec-round</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-aes-enc-last">aes-enc-last</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">aes-enc-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-aes-enc-round">aes-enc-round</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">aes-enc-round</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-bit-and-u128">bit-and-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bit-and-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-clmul-u64">clmul-u64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clmul-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-clmul-u64-hi">clmul-u64-hi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clmul-u64-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-clmul-u64-lo-hi">clmul-u64-lo-hi</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">clmul-u64-lo-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-cpu-has-aes">cpu-has-aes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-aes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-avx2">cpu-has-avx2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-avx2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-avx512">cpu-has-avx512</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-avx512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-clmul">cpu-has-clmul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-clmul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sha2">cpu-has-sha2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sha2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sha3">cpu-has-sha3</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sha3</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sha512">cpu-has-sha512</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-shani">cpu-has-shani</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-shani</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sme">cpu-has-sme</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sme-fa64">cpu-has-sme-fa64</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sme-fa64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sme2">cpu-has-sme2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sme2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sve">cpu-has-sve</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-sve2">cpu-has-sve2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-sve2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-vaes">cpu-has-vaes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-vaes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-cpu-has-vpclmul">cpu-has-vpclmul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cpu-has-vpclmul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code></li><li><a class="syn-name" href="#v-sha256-h-u128">sha256-h-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha256-h-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha256-h2-u128">sha256-h2-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha256-h2-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha256-rnds2-u128">sha256-rnds2-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha256-rnds2-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha256-su0-u128">sha256-su0-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha256-su0-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha256-su1-u128">sha256-su1-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha256-su1-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha512-h-u128">sha512-h-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha512-h-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha512-h2-u128">sha512-h2-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha512-h2-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha512-su0-u128">sha512-su0-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha512-su0-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-sha512-su1-u128">sha512-su1-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sha512-su1-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-bitselect">simd-bitselect</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-bitselect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-eor3-u128">simd-eor3-u128</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-eor3-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-i16x8-ashr">simd-i16x8-ashr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-ashr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-i16x8-cmplt">simd-i16x8-cmplt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-i16x8-smax">simd-i16x8-smax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-smax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-i16x8-smin">simd-i16x8-smin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-smin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-i32x4-ashr">simd-i32x4-ashr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-i32x4-ashr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-i32x4-smax">simd-i32x4-smax</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-i32x4-smax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-i32x4-smin">simd-i32x4-smin</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-i32x4-smin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-add">simd-u16x8-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-cmpeq">simd-u16x8-cmpeq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-cmpeq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-cmplt">simd-u16x8-cmplt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-mul">simd-u16x8-mul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-shl">simd-u16x8-shl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-shl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-shr">simd-u16x8-shr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-shr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-splat">simd-u16x8-splat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u16x8-sub">simd-u16x8-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-add">simd-u32x4-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-cmpeq">simd-u32x4-cmpeq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-cmpeq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-cmplt">simd-u32x4-cmplt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-mul">simd-u32x4-mul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-pack">simd-u32x4-pack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-pack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-rotl">simd-u32x4-rotl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-rotl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-rotr">simd-u32x4-rotr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-rotr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-shl">simd-u32x4-shl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-shl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-shr">simd-u32x4-shr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-shr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-splat">simd-u32x4-splat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u32x4-sub">simd-u32x4-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-add">simd-u64x2-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-pack">simd-u64x2-pack</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-pack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-rotl">simd-u64x2-rotl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-rotl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-rotr">simd-u64x2-rotr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-rotr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-shl">simd-u64x2-shl</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-shl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-shr">simd-u64x2-shr</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-shr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-splat">simd-u64x2-splat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u64x2-sub">simd-u64x2-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u8x16-add">simd-u8x16-add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u8x16-cmpeq">simd-u8x16-cmpeq</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-cmpeq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u8x16-cmpgt">simd-u8x16-cmpgt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-cmpgt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u8x16-cmplt">simd-u8x16-cmplt</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u8x16-movemask">simd-u8x16-movemask</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-movemask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">cinch-result</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&lt;=</span> 65535 }</code></li><li><a class="syn-name" href="#v-simd-u8x16-splat">simd-u8x16-splat</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-u8x16-sub">simd-u8x16-sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-simd-xar-u64x2">simd-xar-u64x2</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">simd-xar-u64x2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code></li><li><a class="syn-name" href="#v-wide-chacha20-xor-blocks-dma">wide-chacha20-xor-blocks-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wide-chacha20-xor-blocks-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-wide-find-byte-dma">wide-find-byte-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wide-find-byte-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-wide-vaes4x-round">wide-vaes4x-round</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wide-vaes4x-round</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-wide-vpclmul4x">wide-vpclmul4x</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wide-vpclmul4x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li><li><a class="syn-name" href="#v-wide-xor-mask-dma">wide-xor-mask-dma</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">wide-xor-mask-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code></li></ul>
</details>

# Signatures

<article class="doc-entry" id="c-Adx">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Adx</strong></code><span class="doc-sig-links"><a href="#c-Adx" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L237" title="View source at line 237">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AesNi">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AesNi</strong></code><span class="doc-sig-links"><a href="#c-AesNi" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L207" title="View source at line 207">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AmxBf16">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AmxBf16</strong></code><span class="doc-sig-links"><a href="#c-AmxBf16" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L330" title="View source at line 330">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AmxInt8">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AmxInt8</strong></code><span class="doc-sig-links"><a href="#c-AmxInt8" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L327" title="View source at line 327">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AmxTile">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AmxTile</strong></code><span class="doc-sig-links"><a href="#c-AmxTile" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L324" title="View source at line 324">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmAes">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmAes</strong></code><span class="doc-sig-links"><a href="#c-ArmAes" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L47" title="View source at line 47">Source</a></span></div>
<div class="doc-body">

Target-profile evidence that the ARMv8 AES instructions may execute.
Only profiles that guarantee the cryptography extension should name this capability.

</div>
</article>

<article class="doc-entry" id="c-ArmBf16">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmBf16</strong></code><span class="doc-sig-links"><a href="#c-ArmBf16" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L117" title="View source at line 117">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmBti">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmBti</strong></code><span class="doc-sig-links"><a href="#c-ArmBti" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L147" title="View source at line 147">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmCrc32">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmCrc32</strong></code><span class="doc-sig-links"><a href="#c-ArmCrc32" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L54" title="View source at line 54">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmCssc">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmCssc</strong></code><span class="doc-sig-links"><a href="#c-ArmCssc" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L159" title="View source at line 159">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmDgh">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmDgh</strong></code><span class="doc-sig-links"><a href="#c-ArmDgh" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L162" title="View source at line 162">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmDit">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmDit</strong></code><span class="doc-sig-links"><a href="#c-ArmDit" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L138" title="View source at line 138">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmDotProd">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmDotProd</strong></code><span class="doc-sig-links"><a href="#c-ArmDotProd" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L63" title="View source at line 63">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmFcma">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFcma</strong></code><span class="doc-sig-links"><a href="#c-ArmFcma" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L120" title="View source at line 120">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmFhm">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFhm</strong></code><span class="doc-sig-links"><a href="#c-ArmFhm" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L114" title="View source at line 114">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmFlagm">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFlagm</strong></code><span class="doc-sig-links"><a href="#c-ArmFlagm" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L129" title="View source at line 129">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmFlagm2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFlagm2</strong></code><span class="doc-sig-links"><a href="#c-ArmFlagm2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L132" title="View source at line 132">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmFp16">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFp16</strong></code><span class="doc-sig-links"><a href="#c-ArmFp16" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L111" title="View source at line 111">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmFrintts">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmFrintts</strong></code><span class="doc-sig-links"><a href="#c-ArmFrintts" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L126" title="View source at line 126">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmI8mm">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmI8mm</strong></code><span class="doc-sig-links"><a href="#c-ArmI8mm" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L66" title="View source at line 66">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmJscvt">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmJscvt</strong></code><span class="doc-sig-links"><a href="#c-ArmJscvt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L123" title="View source at line 123">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmLse">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmLse</strong></code><span class="doc-sig-links"><a href="#c-ArmLse" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L96" title="View source at line 96">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmLse2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmLse2</strong></code><span class="doc-sig-links"><a href="#c-ArmLse2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L99" title="View source at line 99">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmMops">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmMops</strong></code><span class="doc-sig-links"><a href="#c-ArmMops" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L156" title="View source at line 156">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmMte">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmMte</strong></code><span class="doc-sig-links"><a href="#c-ArmMte" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L153" title="View source at line 153">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmPaca">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmPaca</strong></code><span class="doc-sig-links"><a href="#c-ArmPaca" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L150" title="View source at line 150">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmPmull">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmPmull</strong></code><span class="doc-sig-links"><a href="#c-ArmPmull" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L51" title="View source at line 51">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmRand">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRand</strong></code><span class="doc-sig-links"><a href="#c-ArmRand" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L144" title="View source at line 144">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmRcpc">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRcpc</strong></code><span class="doc-sig-links"><a href="#c-ArmRcpc" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L102" title="View source at line 102">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmRcpc2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRcpc2</strong></code><span class="doc-sig-links"><a href="#c-ArmRcpc2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L105" title="View source at line 105">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmRcpc3">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRcpc3</strong></code><span class="doc-sig-links"><a href="#c-ArmRcpc3" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L108" title="View source at line 108">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmRdm">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmRdm</strong></code><span class="doc-sig-links"><a href="#c-ArmRdm" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L135" title="View source at line 135">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSb">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSb</strong></code><span class="doc-sig-links"><a href="#c-ArmSb" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L141" title="View source at line 141">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSha2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSha2</strong></code><span class="doc-sig-links"><a href="#c-ArmSha2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L57" title="View source at line 57">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSha3">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSha3</strong></code><span class="doc-sig-links"><a href="#c-ArmSha3" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L60" title="View source at line 60">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSha512">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSha512</strong></code><span class="doc-sig-links"><a href="#c-ArmSha512" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L87" title="View source at line 87">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSm3">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSm3</strong></code><span class="doc-sig-links"><a href="#c-ArmSm3" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L90" title="View source at line 90">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSm4">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSm4</strong></code><span class="doc-sig-links"><a href="#c-ArmSm4" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L93" title="View source at line 93">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSme">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSme</strong></code><span class="doc-sig-links"><a href="#c-ArmSme" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L75" title="View source at line 75">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSme2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSme2</strong></code><span class="doc-sig-links"><a href="#c-ArmSme2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L78" title="View source at line 78">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSme2p1">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSme2p1</strong></code><span class="doc-sig-links"><a href="#c-ArmSme2p1" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L186" title="View source at line 186">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSmeF64f64">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSmeF64f64</strong></code><span class="doc-sig-links"><a href="#c-ArmSmeF64f64" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L183" title="View source at line 183">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSmeFa64">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSmeFa64</strong></code><span class="doc-sig-links"><a href="#c-ArmSmeFa64" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L84" title="View source at line 84">Source</a></span></div>
<div class="doc-body">

FEAT_SME_FA64: the full A64 instruction set (including Advanced SIMD / NEON)
is legal inside streaming mode (`smstart sm`). Required by any SME kernel that
mixes NEON `v`/`q` instructions with streaming SVE; without it those trap (SIGILL).

</div>
</article>

<article class="doc-entry" id="c-ArmSmeI16i64">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSmeI16i64</strong></code><span class="doc-sig-links"><a href="#c-ArmSmeI16i64" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L180" title="View source at line 180">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve</strong></code><span class="doc-sig-links"><a href="#c-ArmSve" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L69" title="View source at line 69">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2</strong></code><span class="doc-sig-links"><a href="#c-ArmSve2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L72" title="View source at line 72">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve2Aes">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Aes</strong></code><span class="doc-sig-links"><a href="#c-ArmSve2Aes" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L165" title="View source at line 165">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve2BitPerm">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2BitPerm</strong></code><span class="doc-sig-links"><a href="#c-ArmSve2BitPerm" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L171" title="View source at line 171">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve2Pmull">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Pmull</strong></code><span class="doc-sig-links"><a href="#c-ArmSve2Pmull" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L168" title="View source at line 168">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve2Sha3">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Sha3</strong></code><span class="doc-sig-links"><a href="#c-ArmSve2Sha3" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L174" title="View source at line 174">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve2Sm4">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2Sm4</strong></code><span class="doc-sig-links"><a href="#c-ArmSve2Sm4" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L177" title="View source at line 177">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ArmSve2p1">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ArmSve2p1</strong></code><span class="doc-sig-links"><a href="#c-ArmSve2p1" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L189" title="View source at line 189">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx</strong></code><span class="doc-sig-links"><a href="#c-Avx" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L213" title="View source at line 213">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx10_1">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx10_1</strong></code><span class="doc-sig-links"><a href="#c-Avx10_1" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L333" title="View source at line 333">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx2</strong></code><span class="doc-sig-links"><a href="#c-Avx2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L216" title="View source at line 216">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Bf16">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Bf16</strong></code><span class="doc-sig-links"><a href="#c-Avx512Bf16" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L294" title="View source at line 294">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Bitalg">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Bitalg</strong></code><span class="doc-sig-links"><a href="#c-Avx512Bitalg" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L288" title="View source at line 288">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Bw">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Bw</strong></code><span class="doc-sig-links"><a href="#c-Avx512Bw" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L273" title="View source at line 273">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Cd">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Cd</strong></code><span class="doc-sig-links"><a href="#c-Avx512Cd" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L270" title="View source at line 270">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Dq">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Dq</strong></code><span class="doc-sig-links"><a href="#c-Avx512Dq" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L264" title="View source at line 264">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512F">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512F</strong></code><span class="doc-sig-links"><a href="#c-Avx512F" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L261" title="View source at line 261">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Fp16">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Fp16</strong></code><span class="doc-sig-links"><a href="#c-Avx512Fp16" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L297" title="View source at line 297">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Ifma">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Ifma</strong></code><span class="doc-sig-links"><a href="#c-Avx512Ifma" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L267" title="View source at line 267">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Vbmi">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vbmi</strong></code><span class="doc-sig-links"><a href="#c-Avx512Vbmi" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L279" title="View source at line 279">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Vbmi2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vbmi2</strong></code><span class="doc-sig-links"><a href="#c-Avx512Vbmi2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L282" title="View source at line 282">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Vl">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vl</strong></code><span class="doc-sig-links"><a href="#c-Avx512Vl" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L276" title="View source at line 276">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Vnni">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vnni</strong></code><span class="doc-sig-links"><a href="#c-Avx512Vnni" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L285" title="View source at line 285">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Avx512Vpopcntdq">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Avx512Vpopcntdq</strong></code><span class="doc-sig-links"><a href="#c-Avx512Vpopcntdq" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L291" title="View source at line 291">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AvxIfma">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxIfma</strong></code><span class="doc-sig-links"><a href="#c-AvxIfma" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L303" title="View source at line 303">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AvxNeConvert">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxNeConvert</strong></code><span class="doc-sig-links"><a href="#c-AvxNeConvert" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L306" title="View source at line 306">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AvxVnni">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxVnni</strong></code><span class="doc-sig-links"><a href="#c-AvxVnni" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L300" title="View source at line 300">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AvxVnniInt16">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxVnniInt16</strong></code><span class="doc-sig-links"><a href="#c-AvxVnniInt16" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L312" title="View source at line 312">Source</a></span></div>
</article>

<article class="doc-entry" id="c-AvxVnniInt8">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">AvxVnniInt8</strong></code><span class="doc-sig-links"><a href="#c-AvxVnniInt8" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L309" title="View source at line 309">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Bmi1">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Bmi1</strong></code><span class="doc-sig-links"><a href="#c-Bmi1" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L225" title="View source at line 225">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Bmi2">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Bmi2</strong></code><span class="doc-sig-links"><a href="#c-Bmi2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L228" title="View source at line 228">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Clmul">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Clmul</strong></code><span class="doc-sig-links"><a href="#c-Clmul" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L210" title="View source at line 210">Source</a></span></div>
</article>

<article class="doc-entry" id="c-F16c">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">F16c</strong></code><span class="doc-sig-links"><a href="#c-F16c" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L222" title="View source at line 222">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Fma">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Fma</strong></code><span class="doc-sig-links"><a href="#c-Fma" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L219" title="View source at line 219">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Fsgsbase">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Fsgsbase</strong></code><span class="doc-sig-links"><a href="#c-Fsgsbase" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L246" title="View source at line 246">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Gfni">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Gfni</strong></code><span class="doc-sig-links"><a href="#c-Gfni" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L252" title="View source at line 252">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Lzcnt">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Lzcnt</strong></code><span class="doc-sig-links"><a href="#c-Lzcnt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L231" title="View source at line 231">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Movbe">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Movbe</strong></code><span class="doc-sig-links"><a href="#c-Movbe" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L234" title="View source at line 234">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Popcnt">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Popcnt</strong></code><span class="doc-sig-links"><a href="#c-Popcnt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L204" title="View source at line 204">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Rdrand">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Rdrand</strong></code><span class="doc-sig-links"><a href="#c-Rdrand" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L240" title="View source at line 240">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Rdseed">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Rdseed</strong></code><span class="doc-sig-links"><a href="#c-Rdseed" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L243" title="View source at line 243">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Sha512Ni">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sha512Ni</strong></code><span class="doc-sig-links"><a href="#c-Sha512Ni" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L315" title="View source at line 315">Source</a></span></div>
</article>

<article class="doc-entry" id="c-ShaNi">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">ShaNi</strong></code><span class="doc-sig-links"><a href="#c-ShaNi" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L249" title="View source at line 249">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Sm3Ni">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sm3Ni</strong></code><span class="doc-sig-links"><a href="#c-Sm3Ni" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L318" title="View source at line 318">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Sm4Ni">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sm4Ni</strong></code><span class="doc-sig-links"><a href="#c-Sm4Ni" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L321" title="View source at line 321">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Sse3">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sse3</strong></code><span class="doc-sig-links"><a href="#c-Sse3" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L192" title="View source at line 192">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Sse41">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sse41</strong></code><span class="doc-sig-links"><a href="#c-Sse41" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L198" title="View source at line 198">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Sse42">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Sse42</strong></code><span class="doc-sig-links"><a href="#c-Sse42" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L201" title="View source at line 201">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Ssse3">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Ssse3</strong></code><span class="doc-sig-links"><a href="#c-Ssse3" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L195" title="View source at line 195">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Vaes">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Vaes</strong></code><span class="doc-sig-links"><a href="#c-Vaes" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L255" title="View source at line 255">Source</a></span></div>
</article>

<article class="doc-entry" id="c-Vpclmulqdq">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">signature</span> <strong class="doc-decl-name tok-constructor">Vpclmulqdq</strong></code><span class="doc-sig-links"><a href="#c-Vpclmulqdq" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L258" title="View source at line 258">Source</a></span></div>
</article>

# Values

<article class="doc-entry" id="v-aes-dec-last">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">aes-dec-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-aes-dec-last" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L881" title="View source at line 881">Source</a></span></div>
<div class="doc-body">

Final hardware AES equivalent-inverse decryption round (InvShiftRows, InvSubBytes, AddRoundKey); callers must guard with cpu-has-aes.
Hardware x86_64 AES-NI and aarch64 ARMv8 AES arms are LRAT-verified bit-exact equivalent (`justify verify`).

</div>
</article>

<article class="doc-entry" id="v-aes-dec-round">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">aes-dec-round</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-aes-dec-round" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L859" title="View source at line 859">Source</a></span></div>
<div class="doc-body">

One hardware AES equivalent-inverse decryption round (InvShiftRows, InvSubBytes, InvMixColumns, AddRoundKey); callers must guard with cpu-has-aes.
Hardware x86_64 AES-NI and aarch64 ARMv8 AES arms are LRAT-verified bit-exact equivalent (`justify verify`).

</div>
</article>

<article class="doc-entry" id="v-aes-enc-last">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">aes-enc-last</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-aes-enc-last" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L837" title="View source at line 837">Source</a></span></div>
<div class="doc-body">

Final hardware AES encryption round (SubBytes, ShiftRows, AddRoundKey); callers must guard with cpu-has-aes.
Hardware x86_64 AES-NI and aarch64 ARMv8 AES arms are LRAT-verified bit-exact equivalent (`justify verify`).

</div>
</article>

<article class="doc-entry" id="v-aes-enc-round">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">aes-enc-round</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-aes-enc-round" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L814" title="View source at line 814">Source</a></span></div>
<div class="doc-body">

One hardware AES encryption round (SubBytes, ShiftRows, MixColumns, AddRoundKey); callers must guard with cpu-has-aes.
Hardware x86_64 AES-NI and aarch64 ARMv8 AES arms are LRAT-verified bit-exact equivalent (`justify verify`).

</div>
</article>

<article class="doc-entry" id="v-bit-and-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bit-and-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-bit-and-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L337" title="View source at line 337">Source</a></span></div>
<div class="doc-body">

Bitwise AND over two U128 values.

</div>
</article>

<article class="doc-entry" id="v-clmul-u64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clmul-u64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-clmul-u64" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L903" title="View source at line 903">Source</a></span></div>
<div class="doc-body">

64x64-bit carry-less multiplication into U128 (`GF(2)[x]` polynomial product).
All three arms (`x86_64` PCLMULQDQ, `aarch64` PMULL, and portable LLVM) are LRAT-verified bit-exact equivalent (`TrustTier::KernelCert`).

</div>
</article>

<article class="doc-entry" id="v-clmul-u64-hi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clmul-u64-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-clmul-u64-hi" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L1307" title="View source at line 1307">Source</a></span></div>
<div class="doc-body">

64x64-bit carry-less multiplication of the high 64-bit lanes of two U128 values.
All three arms (`x86_64` PCLMULQDQ, `aarch64` PMULL, and portable LLVM) are LRAT-verified bit-exact equivalent.

</div>
</article>

<article class="doc-entry" id="v-clmul-u64-lo-hi">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">clmul-u64-lo-hi</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-clmul-u64-lo-hi" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L1715" title="View source at line 1715">Source</a></span></div>
<div class="doc-body">

64x64-bit carry-less multiplication of the low 64-bit lane of arg 0 and high 64-bit lane of arg 1.
All three arms (`x86_64` PCLMULQDQ, `aarch64` PMULL, and portable LLVM) are LRAT-verified bit-exact equivalent.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-aes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-aes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-aes" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2692" title="View source at line 2692">Source</a></span></div>
<div class="doc-body">

Report non-zero when hardware AES round instructions may execute on the target processor.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-avx2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-avx2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-avx2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2961" title="View source at line 2961">Source</a></span></div>
<div class="doc-body">

Report non-zero when x86_64 AVX2 instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-avx512">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-avx512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-avx512" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2970" title="View source at line 2970">Source</a></span></div>
<div class="doc-body">

Report non-zero when x86_64 AVX-512F instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-clmul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-clmul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-clmul" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2704" title="View source at line 2704">Source</a></span></div>
<div class="doc-body">

Report non-zero when hardware carry-less multiplication instructions may execute on the target processor.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sha2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sha2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sha2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2716" title="View source at line 2716">Source</a></span></div>
<div class="doc-body">

Report non-zero when hardware ARMv8 SHA2 instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sha3">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sha3</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sha3" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2725" title="View source at line 2725">Source</a></span></div>
<div class="doc-body">

Report non-zero when hardware ARMv8.2 SHA3 (`eor3`, `xar`) instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sha512">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sha512</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sha512" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2734" title="View source at line 2734">Source</a></span></div>
<div class="doc-body">

Report non-zero when hardware ARMv8.2 SHA-512 (`sha512h`/`sha512h2`/`sha512su0`/`sha512su1`) instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-shani">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-shani</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-shani" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2997" title="View source at line 2997">Source</a></span></div>
<div class="doc-body">

Report non-zero when x86_64 SHA-NI instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sme">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sme</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sme" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2934" title="View source at line 2934">Source</a></span></div>
<div class="doc-body">

Report non-zero when ARM SME Streaming SVE instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sme-fa64">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sme-fa64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sme-fa64" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2952" title="View source at line 2952">Source</a></span></div>
<div class="doc-body">

Report non-zero when ARM FEAT_SME_FA64 (full A64 ISA in streaming mode) is supported.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sme2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sme2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sme2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2943" title="View source at line 2943">Source</a></span></div>
<div class="doc-body">

Report non-zero when ARM SME2 instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sve">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sve</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sve" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2916" title="View source at line 2916">Source</a></span></div>
<div class="doc-body">

Report non-zero when ARM SVE instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-sve2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-sve2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-sve2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2925" title="View source at line 2925">Source</a></span></div>
<div class="doc-body">

Report non-zero when ARM SVE2 instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-vaes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-vaes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-vaes" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2979" title="View source at line 2979">Source</a></span></div>
<div class="doc-body">

Report non-zero when x86_64 VAES instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-cpu-has-vpclmul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cpu-has-vpclmul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a></code><span class="doc-sig-links"><a href="#v-cpu-has-vpclmul" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2988" title="View source at line 2988">Source</a></span></div>
<div class="doc-body">

Report non-zero when x86_64 VPCLMULQDQ instructions may execute.

</div>
</article>

<article class="doc-entry" id="v-sha256-h-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha256-h-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha256-h-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2174" title="View source at line 2174">Source</a></span></div>
<div class="doc-body">

Hardware SHA-256 4-round update (upper state `abcd`), with bit-exact portable fallback.

</div>
</article>

<article class="doc-entry" id="v-sha256-h2-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha256-h2-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha256-h2-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2332" title="View source at line 2332">Source</a></span></div>
<div class="doc-body">

Hardware SHA-256 4-round update (lower state `efgh`), with bit-exact portable fallback.

</div>
</article>

<article class="doc-entry" id="v-sha256-rnds2-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha256-rnds2-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha256-rnds2-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2598" title="View source at line 2598">Source</a></span></div>
<div class="doc-body">

Hardware x86_64 SHA-NI 2-round SHA-256 update (`sha256rnds2`), with bit-exact portable fallback.

</div>
</article>

<article class="doc-entry" id="v-sha256-su0-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha256-su0-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha256-su0-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2490" title="View source at line 2490">Source</a></span></div>
<div class="doc-body">

Hardware SHA-256 schedule update 0 (`w[0..3] + sigma0(w[1..4])`), with bit-exact portable fallback.

</div>
</article>

<article class="doc-entry" id="v-sha256-su1-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha256-su1-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha256-su1-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2528" title="View source at line 2528">Source</a></span></div>
<div class="doc-body">

Hardware SHA-256 schedule update 1 (`t[0..3] + w[9..12] + sigma1(w[14,15,d0,d1])`), with bit-exact portable fallback.

</div>
</article>

<article class="doc-entry" id="v-sha512-h-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha512-h-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha512-h-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2745" title="View source at line 2745">Source</a></span></div>
<div class="doc-body">

Hardware ARMv8.2 SHA-512 first-half 2-round update (`sha512h`), with bit-exact portable fallback.
Inputs: `qd = (g+W1+K1, h+W0+K0)`, `qn = (f, g)`, `vm = (d, e)`.
Returns `(T1_1, T1_0)`.

</div>
</article>

<article class="doc-entry" id="v-sha512-h2-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha512-h2-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha512-h2-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2794" title="View source at line 2794">Source</a></span></div>
<div class="doc-body">

Hardware ARMv8.2 SHA-512 second-half 2-round update (`sha512h2`), with bit-exact portable fallback.
Inputs: `qd = (T1_1, T1_0)`, `qn = (c, b)`, `vm = (a, _)`.
Returns `(a'', a')`.

</div>
</article>

<article class="doc-entry" id="v-sha512-su0-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha512-su0-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha512-su0-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2843" title="View source at line 2843">Source</a></span></div>
<div class="doc-body">

Hardware ARMv8.2 SHA-512 schedule update part 0 (`sha512su0`), with bit-exact portable fallback.

</div>
</article>

<article class="doc-entry" id="v-sha512-su1-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sha512-su1-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-sha512-su1-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2876" title="View source at line 2876">Source</a></span></div>
<div class="doc-body">

Hardware ARMv8.2 SHA-512 schedule update part 1 (`sha512su1`), with bit-exact portable fallback.

</div>
</article>

<article class="doc-entry" id="v-simd-bitselect">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-bitselect</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-bitselect" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L348" title="View source at line 348">Source</a></span></div>
<div class="doc-body">

Bitwise select across 128 bits: (mask & when-one) | (~mask & when-zero).

</div>
</article>

<article class="doc-entry" id="v-simd-eor3-u128">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-eor3-u128</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-eor3-u128" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2123" title="View source at line 2123">Source</a></span></div>
<div class="doc-body">

3-input 128-bit XOR: lowers to `eor3.16b` on ARMv8.2-SHA3 (`+sha3`) and `vpternlogd` on AVX-512VL (`+avx512f,+avx512vl`).
All three arms are LRAT-verified bit-exact equivalent (`justify verify`).

</div>
</article>

<article class="doc-entry" id="v-simd-i16x8-ashr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-ashr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-i16x8-ashr" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L495" title="View source at line 495">Source</a></span></div>
<div class="doc-body">

Lane-wise arithmetic right shift (masked modulo 16) on 8 signed I16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-i16x8-cmplt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-i16x8-cmplt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L530" title="View source at line 530">Source</a></span></div>
<div class="doc-body">

Lane-wise signed less-than mask on 8 I16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-i16x8-smax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-smax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-i16x8-smax" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L551" title="View source at line 551">Source</a></span></div>
<div class="doc-body">

Lane-wise signed maximum on 8 I16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-i16x8-smin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-i16x8-smin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-i16x8-smin" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L541" title="View source at line 541">Source</a></span></div>
<div class="doc-body">

Lane-wise signed minimum on 8 I16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-i32x4-ashr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-i32x4-ashr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-i32x4-ashr" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L624" title="View source at line 624">Source</a></span></div>
<div class="doc-body">

Lane-wise arithmetic right shift (masked modulo 32) on 4 signed I32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-i32x4-smax">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-i32x4-smax</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-i32x4-smax" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L668" title="View source at line 668">Source</a></span></div>
<div class="doc-body">

Lane-wise signed maximum on 4 I32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-i32x4-smin">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-i32x4-smin</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-i32x4-smin" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L658" title="View source at line 658">Source</a></span></div>
<div class="doc-body">

Lane-wise signed minimum on 4 I32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-add" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L439" title="View source at line 439">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping addition on 8 U16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-cmpeq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-cmpeq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-cmpeq" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L508" title="View source at line 508">Source</a></span></div>
<div class="doc-body">

Lane-wise equality mask on 8 U16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-cmplt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-cmplt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L519" title="View source at line 519">Source</a></span></div>
<div class="doc-body">

Lane-wise unsigned less-than mask on 8 U16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-mul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-mul" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L459" title="View source at line 459">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping multiplication on 8 U16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-shl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-shl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-shl" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L469" title="View source at line 469">Source</a></span></div>
<div class="doc-body">

Lane-wise left shift (masked modulo 16) on 8 U16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-shr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-shr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-shr" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L482" title="View source at line 482">Source</a></span></div>
<div class="doc-body">

Lane-wise logical right shift (masked modulo 16) on 8 U16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-splat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U16">U16</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-splat" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L430" title="View source at line 430">Source</a></span></div>
<div class="doc-body">

Broadcast one U16 into all 8 16-bit lanes of a U128.

</div>
</article>

<article class="doc-entry" id="v-simd-u16x8-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u16x8-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u16x8-sub" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L449" title="View source at line 449">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping subtraction on 8 U16 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-add" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L570" title="View source at line 570">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping addition on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-cmpeq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-cmpeq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-cmpeq" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L678" title="View source at line 678">Source</a></span></div>
<div class="doc-body">

Lane-wise equality mask on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-cmplt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-cmplt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L689" title="View source at line 689">Source</a></span></div>
<div class="doc-body">

Lane-wise unsigned less-than mask on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-mul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-mul" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L590" title="View source at line 590">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping multiplication on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-pack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-pack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-pack" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L700" title="View source at line 700">Source</a></span></div>
<div class="doc-body">

Pack four U32 lanes into a U128 with lane 0 in the least-significant 32 bits.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-rotl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-rotl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-rotl" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L636" title="View source at line 636">Source</a></span></div>
<div class="doc-body">

Lane-wise left rotation on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-rotr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-rotr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-rotr" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L647" title="View source at line 647">Source</a></span></div>
<div class="doc-body">

Lane-wise right rotation on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-shl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-shl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-shl" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L600" title="View source at line 600">Source</a></span></div>
<div class="doc-body">

Lane-wise left shift (masked modulo 32) on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-shr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-shr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-shr" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L612" title="View source at line 612">Source</a></span></div>
<div class="doc-body">

Lane-wise logical right shift (masked modulo 32) on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-splat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-splat" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L561" title="View source at line 561">Source</a></span></div>
<div class="doc-body">

Broadcast one U32 into all 4 32-bit lanes of a U128.

</div>
</article>

<article class="doc-entry" id="v-simd-u32x4-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u32x4-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u32x4-sub" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L580" title="View source at line 580">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping subtraction on 4 U32 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-add" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L728" title="View source at line 728">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping addition on 2 U64 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-pack">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-pack</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-pack" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L798" title="View source at line 798">Source</a></span></div>
<div class="doc-body">

Pack two U64 lanes into a U128 with lane 0 in the least-significant 64 bits.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-rotl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-rotl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-rotl" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L774" title="View source at line 774">Source</a></span></div>
<div class="doc-body">

Lane-wise left rotation on 2 U64 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-rotr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-rotr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-rotr" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L786" title="View source at line 786">Source</a></span></div>
<div class="doc-body">

Lane-wise right rotation on 2 U64 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-shl">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-shl</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-shl" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L748" title="View source at line 748">Source</a></span></div>
<div class="doc-body">

Lane-wise left shift (masked modulo 64) on 2 U64 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-shr">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-shr</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-shr" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L761" title="View source at line 761">Source</a></span></div>
<div class="doc-body">

Lane-wise logical right shift (masked modulo 64) on 2 U64 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-splat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-splat" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L719" title="View source at line 719">Source</a></span></div>
<div class="doc-body">

Broadcast one U64 into both 64-bit lanes of a U128.

</div>
</article>

<article class="doc-entry" id="v-simd-u64x2-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u64x2-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u64x2-sub" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L738" title="View source at line 738">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping subtraction on 2 U64 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u8x16-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u8x16-add" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L367" title="View source at line 367">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping addition on 16 U8 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u8x16-cmpeq">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-cmpeq</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u8x16-cmpeq" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L387" title="View source at line 387">Source</a></span></div>
<div class="doc-body">

Lane-wise equality mask (0xFF per matching lane, 0x00 otherwise) on 16 U8 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u8x16-cmpgt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-cmpgt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u8x16-cmpgt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

Lane-wise unsigned greater-than mask on 16 U8 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u8x16-cmplt">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-cmplt</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u8x16-cmplt" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L398" title="View source at line 398">Source</a></span></div>
<div class="doc-body">

Lane-wise unsigned less-than mask on 16 U8 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-u8x16-movemask">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-movemask</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> { <span class="tok-variable">cinch-result</span>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> | 0 <span class="tok-operator">&lt;=</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&amp;&amp;</span> <span class="tok-variable">cinch-result</span> <span class="tok-operator">&lt;=</span> 65535 }</code><span class="doc-sig-links"><a href="#v-simd-u8x16-movemask" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L420" title="View source at line 420">Source</a></span></div>
<div class="doc-body">

Extract the sign bit of each of the 16 byte lanes into the low 16 bits of a U32.

</div>
</article>

<article class="doc-entry" id="v-simd-u8x16-splat">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-splat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u8x16-splat" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

Broadcast one U8 into all 16 byte lanes of a U128.

</div>
</article>

<article class="doc-entry" id="v-simd-u8x16-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-u8x16-sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-u8x16-sub" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L377" title="View source at line 377">Source</a></span></div>
<div class="doc-body">

Lane-wise wrapping subtraction on 16 U8 lanes.

</div>
</article>

<article class="doc-entry" id="v-simd-xar-u64x2">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">simd-xar-u64x2</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/wide/" title="U128">U128</a></code><span class="doc-sig-links"><a href="#v-simd-xar-u64x2" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L2149" title="View source at line 2149">Source</a></span></div>
<div class="doc-body">

Fused 2x64-bit XOR + rotate-right: lowers to `xar.2d` on ARMv8.2-SHA3 (`+sha3`) when rotate count is constant.

</div>
</article>

<article class="doc-entry" id="v-wide-chacha20-xor-blocks-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wide-chacha20-xor-blocks-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-wide-chacha20-xor-blocks-dma" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L3488" title="View source at line 3488">Source</a></span></div>
<div class="doc-body">

XOR `[buf, buf + len)` in place with RFC 8439 ChaCha20 keystream using 32-byte key at `key-ptr`,
12-byte nonce at `nonce-ptr`, and starting 32-bit block counter `ctr0`.
Automatically dispatches across SME2 (512-bit 16-block + `xar`), SME1, SVE, AVX-512F (16-block),
AVX2 (8-block), and 128-bit NEON/SSE2 portable baseline.

</div>
</article>

<article class="doc-entry" id="v-wide-find-byte-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wide-find-byte-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U8">U8</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-wide-find-byte-dma" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L3274" title="View source at line 3274">Source</a></span></div>
<div class="doc-body">

Find the first byte equal to `needle` in `[addr, addr + len)`, returning `len` if absent.
Automatically dispatches across SME2 (512-bit), SVE, AVX-512BW, AVX2, and 128-bit NEON/SSE2.

</div>
</article>

<article class="doc-entry" id="v-wide-vaes4x-round">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wide-vaes4x-round</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-wide-vaes4x-round" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L3538" title="View source at line 3538">Source</a></span></div>
<div class="doc-body">

Compute 4 parallel 128-bit AES encryption rounds from `state-ptr` and `rk-ptr` into `out-ptr` (64 bytes).

</div>
</article>

<article class="doc-entry" id="v-wide-vpclmul4x">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wide-vpclmul4x</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-wide-vpclmul4x" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L3590" title="View source at line 3590">Source</a></span></div>
<div class="doc-body">

Compute 4 parallel 64x64->128 GF(2) carry-less products over low 64-bit lanes of 4 U128 pairs.

</div>
</article>

<article class="doc-entry" id="v-wide-xor-mask-dma">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">wide-xor-mask-dma</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="I64">I64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U32">U32</a> <span class="tok-operator">-&gt;</span> [<a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/concurrent/mvar/" title="MVar">MVar</a>] <a class="doc-type-link tok-constructor" href="/reference/04-types-and-kinds/" title="Unit">Unit</a></code><span class="doc-sig-links"><a href="#v-wide-xor-mask-dma" title="Permalink">#</a><a href="/packages/stdlib/prim/wide/source/#L3179" title="View source at line 3179">Source</a></span></div>
<div class="doc-body">

XOR `[addr, addr + len)` in place with repeating little-endian 4-byte `mask`.
Automatically dispatches across SME2 (512-bit), SVE, AVX-512F, AVX2, and 128-bit NEON/SSE2.

</div>
</article>
