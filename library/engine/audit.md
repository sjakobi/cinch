# engine/audit

Pure-Cinch LLVM IR hot-loop, cold-path outlining, and native Mach-O/ELF machine-code register-spill auditor.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import engine/audit</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/engine/audit/source/">View source</a><a href="/packages/search/?q=%2Bengine/audit">Search module</a><a href="/reference-sources/engine/audit.cinch" download="audit.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](../data/bool.md), [data/bytes](../data/bytes.md), [data/elf](../data/elf.md), [data/list](../data/list.md), [data/mach-o](../data/mach-o.md), [data/machine](../data/machine.md), [data/nat](../data/nat.md), [data/option](../data/option.md), [data/result](../data/result.md), [data/string](../data/string.md), [effect/test](../effect/test.md), [relation/eq](../relation/eq.md).

<details class="doc-notes"><summary>Module notes</summary>

Pure-Cinch LLVM IR hot-loop, cold-path outlining, and native Mach-O/ELF
machine-code register-spill auditor.

Supersedes external scripting and disassemblers with a single zero-dependency
stdlib module built directly over `Data.Bytes`, `Data.MachO`, `Data.Elf`, and
`Effect.Test`:

  1. `audit-llvm-ir`: scans multi-megabyte `.ll` files in place over raw
     `Bytes` with unboxed `I64` indices (no `unpack` char-list allocation),
     verifying zero heap allocations (`cinch_alloc*`, `cinch_bytes_new`),
     zero atomic RC operations (`cmpxchg`, `atomicrmw`, `cinch_dup_mt`,
     `cinch_drop_mt`), zero indirect closure calls (`cinch_apply`, `__apply`),
     zero `.shared` cold-path outlining stubs/calls on hot targets, and all
     four native hardware/SIMD IR checks (Castagnoli CRC32C, 16-byte LUT
     shuffle, 128-bit LLVM vector IR, and AES/CLMUL capability).
  2. `audit-macho-binary`, `audit-elf-binary`, `audit-native-binary`: parses
     Mach-O or ELF binaries, extracts `__TEXT,__text` or `.text` machine code
     and symbol ranges using O(N log N) merge sort, and decodes native
     ARM64 (AArch64) or x86_64 instructions directly to enforce tight vector
     (`Q`/`D` or `XMM`/`YMM`/`ZMM`) spill, GP spill, direct `BL`/`CALL`, and
     `.shared` cold-path budgets.

</details>

<details class="doc-synopsis"><summary>Synopsis (93 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-BinaryArch">BinaryArch</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryArch</strong></code></li><li><a class="syn-name" href="#t-BinaryAuditError">BinaryAuditError</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryAuditError</strong></code></li><li><a class="syn-name" href="#t-BinaryAuditReport">BinaryAuditReport</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryAuditReport</strong></code></li><li><a class="syn-name" href="#t-BinaryFnAudit">BinaryFnAudit</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryFnAudit</strong></code></li><li><a class="syn-name" href="#t-BinaryFormat">BinaryFormat</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryFormat</strong></code></li><li><a class="syn-name" href="#t-BinarySpillBudget">BinarySpillBudget</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinarySpillBudget</strong></code></li><li><a class="syn-name" href="#t-CodeSpillStats">CodeSpillStats</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CodeSpillStats</strong></code></li><li><a class="syn-name" href="#t-IrAuditReport">IrAuditReport</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrAuditReport</strong></code></li><li><a class="syn-name" href="#t-IrAuditTarget">IrAuditTarget</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrAuditTarget</strong></code></li><li><a class="syn-name" href="#t-IrFnResult">IrFnResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrFnResult</strong></code></li><li><a class="syn-name" href="#t-IrHwChecks">IrHwChecks</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrHwChecks</strong></code></li><li><a class="syn-name" href="#t-IrModuleResult">IrModuleResult</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrModuleResult</strong></code></li><li><a class="syn-name" href="#v-arm64-code">arm64-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">arm64-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a></code></li><li><a class="syn-name" href="#v-audit-x86_64-code">audit-x86_64-code</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">audit-x86_64-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a></code></li><li><a class="syn-name" href="#v-bin-fn-budget">bin-fn-budget</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-fn-budget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-bin-fn-is-shared">bin-fn-is-shared</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-fn-is-shared</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-bin-fn-passed">bin-fn-passed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-fn-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-bin-fn-stats">bin-fn-stats</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-fn-stats</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a></code></li><li><a class="syn-name" href="#v-bin-fn-symbol">bin-fn-symbol</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-fn-symbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-bin-report-arch">bin-report-arch</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-arch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a></code></li><li><a class="syn-name" href="#v-bin-report-audited-fns">bin-report-audited-fns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-audited-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bin-report-fns">bin-report-fns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a></code></li><li><a class="syn-name" href="#v-bin-report-format">bin-report-format</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFormat" title="engine/audit.BinaryFormat">BinaryFormat</a></code></li><li><a class="syn-name" href="#v-bin-report-missing-budgets">bin-report-missing-budgets</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-missing-budgets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-bin-report-passed">bin-report-passed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-bin-report-total-bl-calls">bin-report-total-bl-calls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-total-bl-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bin-report-total-gp-spills">bin-report-total-gp-spills</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-total-gp-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bin-report-total-symbols">bin-report-total-symbols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-total-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-bin-report-total-vec-spills">bin-report-total-vec-spills</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">bin-report-total-vec-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-binary-audit-error-message">binary-audit-error-message</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">binary-audit-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-budget-fn">budget-fn</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">budget-fn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-budget-forbid-shared">budget-forbid-shared</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">budget-forbid-shared</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-budget-max-bl-calls">budget-max-bl-calls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">budget-max-bl-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-budget-max-gp-spills">budget-max-gp-spills</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">budget-max-gp-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-budget-max-vec-spills">budget-max-vec-spills</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">budget-max-vec-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-budget-module">budget-module</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">budget-module</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-elf-binary">elf-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">elf-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a></code></li><li><a class="syn-name" href="#v-engine-default-ir-targets">engine-default-ir-targets</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">engine-default-ir-targets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a></code></li><li><a class="syn-name" href="#v-engine-default-spill-budgets">engine-default-spill-budgets</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">engine-default-spill-budgets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a></code></li><li><a class="syn-name" href="#v-engine-default-spill-budgets-for">engine-default-spill-budgets-for</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">engine-default-spill-budgets-for</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a></code></li><li><a class="syn-name" href="#v-from-audit-report">from-audit-report</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-audit-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Check" title="effect/test.Check">Check</a></code></li><li><a class="syn-name" href="#v-from-binary-report">from-binary-report</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-binary-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Check" title="effect/test.Check">Check</a></code></li><li><a class="syn-name" href="#v-from-ir-report">from-ir-report</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">from-ir-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Check" title="effect/test.Check">Check</a></code></li><li><a class="syn-name" href="#v-ir-fn-allocs">ir-fn-allocs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-allocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-fn-applies">ir-fn-applies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-applies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-fn-atomic-rc">ir-fn-atomic-rc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-atomic-rc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-fn-base">ir-fn-base</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ir-fn-is-shared-def">ir-fn-is-shared-def</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-is-shared-def</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-fn-name">ir-fn-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ir-fn-passed">ir-fn-passed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-fn-shared-calls">ir-fn-shared-calls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-fn-shared-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-hw-crc32c">ir-hw-crc32c</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-hw-crc32c</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-hw-crypto-active">ir-hw-crypto-active</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-hw-crypto-active</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-hw-shuffle-lut">ir-hw-shuffle-lut</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-hw-shuffle-lut</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-hw-vector-ops-ok">ir-hw-vector-ops-ok</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-hw-vector-ops-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-hw-vector-prim-count">ir-hw-vector-prim-count</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-hw-vector-prim-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-mod-allocs">ir-mod-allocs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-allocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-mod-applies">ir-mod-applies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-applies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-mod-atomic-rc">ir-mod-atomic-rc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-atomic-rc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-mod-fns">ir-mod-fns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a></code></li><li><a class="syn-name" href="#v-ir-mod-hot-fns">ir-mod-hot-fns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-hot-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-mod-name">ir-mod-name</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ir-mod-passed">ir-mod-passed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-mod-shared-calls">ir-mod-shared-calls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-shared-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-mod-shared-defs">ir-mod-shared-defs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-shared-defs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-mod-tier">ir-mod-tier</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-mod-tier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ir-report-allocs">ir-report-allocs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-allocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-report-applies">ir-report-applies</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-applies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-report-atomic-rc">ir-report-atomic-rc</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-atomic-rc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-report-audited-hot-fns">ir-report-audited-hot-fns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-audited-hot-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-report-audited-modules">ir-report-audited-modules</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-audited-modules</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-report-hw-checks">ir-report-hw-checks</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-hw-checks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a></code></li><li><a class="syn-name" href="#v-ir-report-modules">ir-report-modules</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-modules</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a></code></li><li><a class="syn-name" href="#v-ir-report-passed">ir-report-passed</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-report-shared-calls">ir-report-shared-calls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-shared-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-report-shared-defs">ir-report-shared-defs</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-shared-defs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-report-total-ir-fns">ir-report-total-ir-fns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-report-total-ir-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-ir-target-fns">ir-target-fns</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-target-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ir-target-forbid-shared">ir-target-forbid-shared</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-target-forbid-shared</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-target-module">ir-target-module</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-target-module</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-ir-target-required">ir-target-required</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-target-required</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-ir-target-tier">ir-target-tier</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">ir-target-tier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-llvm-ir">llvm-ir</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">llvm-ir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a></code></li><li><a class="syn-name" href="#v-llvm-ir-default">llvm-ir-default</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">llvm-ir-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a></code></li><li><a class="syn-name" href="#v-macho-binary">macho-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">macho-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a></code></li><li><a class="syn-name" href="#v-native-binary">native-binary</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">native-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a></code></li><li><a class="syn-name" href="#v-render-binary-report">render-binary-report</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-binary-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-render-ir-report">render-ir-report</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">render-ir-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-spill-bl-calls">spill-bl-calls</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spill-bl-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-spill-code-bytes">spill-code-bytes</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spill-code-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-spill-frame-ops">spill-frame-ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spill-frame-ops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-spill-gp-ops">spill-gp-ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spill-gp-ops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li><li><a class="syn-name" href="#v-spill-vec-ops">spill-vec-ops</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">spill-vec-ops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-BinaryArch">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryArch</strong></code><span class="doc-sig-links"><a href="#t-BinaryArch" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L278" title="View source at line 278">Source</a></span></div>
<div class="doc-body">

CPU instruction set architecture of an audited native binary.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-Arm64"><code><strong class="tok-constructor">Arm64</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a></code><div class="doc-child-prose">64-bit ARM (AArch64).</div></li><li id="k-X8664"><code><strong class="tok-constructor">X8664</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a></code><div class="doc-child-prose">64-bit x86 (x8664 / AMD64).</div></li><li id="k-Other"><code><strong class="tok-constructor">Other</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a></code><div class="doc-child-prose">Any other unsupported CPU architecture.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-BinaryAuditError">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryAuditError</strong></code><span class="doc-sig-links"><a href="#t-BinaryAuditError" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L366" title="View source at line 366">Source</a></span></div>
<div class="doc-body">

Named errors reported when parsing or auditing a native Mach-O/ELF binary.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BinUnknownFormat"><code><strong class="tok-constructor">BinUnknownFormat</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a></code><div class="doc-child-prose">Binary magic does not match Mach-O or ELF.</div></li><li id="k-BinMachOError"><code><strong class="tok-constructor">BinMachOError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/mach-o/#t-Error" title="data/mach-o.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a></code><div class="doc-child-prose">Underlying Mach-O parser failure.</div></li><li id="k-BinElfError"><code><strong class="tok-constructor">BinElfError</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/elf/#t-Error" title="data/elf.Error">Error</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a></code><div class="doc-child-prose">Underlying ELF parser failure.</div></li><li id="k-BinMissingTextSection"><code><strong class="tok-constructor">BinMissingTextSection</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a></code><div class="doc-child-prose">Binary lacks an executable TEXT,text or .text section.</div></li><li id="k-BinUnsupportedArch"><code><strong class="tok-constructor">BinUnsupportedArch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a></code><div class="doc-child-prose">Binary CPU architecture is neither ARM64 nor x8664.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-BinaryAuditReport">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryAuditReport</strong></code><span class="doc-sig-links"><a href="#t-BinaryAuditReport" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L388" title="View source at line 388">Source</a></span></div>
<div class="doc-body">

Complete native binary machine-code spill and cold-path audit report.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BinaryAuditReport"><code><strong class="tok-constructor">BinaryAuditReport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFormat" title="engine/audit.BinaryFormat">BinaryFormat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a></code><div class="doc-child-prose">Construct BinaryAuditReport from format, arch, total text symbols, audited fn count, total vec spills, total GP spills, total BL calls, per-fn audits, missing budget labels, and pass flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-BinaryFnAudit">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryFnAudit</strong></code><span class="doc-sig-links"><a href="#t-BinaryFnAudit" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L341" title="View source at line 341">Source</a></span></div>
<div class="doc-body">

Machine-code audit result for one matched binary symbol.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BinaryFnAudit"><code><strong class="tok-constructor">BinaryFnAudit</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a></code><div class="doc-child-prose">Construct BinaryFnAudit from symbol name, budget label, spill stats, is-shared flag, and pass flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-BinaryFormat">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinaryFormat</strong></code><span class="doc-sig-links"><a href="#t-BinaryFormat" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L271" title="View source at line 271">Source</a></span></div>
<div class="doc-body">

Container format of an audited native binary.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-MachO"><code><strong class="tok-constructor">MachO</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFormat" title="engine/audit.BinaryFormat">BinaryFormat</a></code><div class="doc-child-prose">Mach-O object file or executable.</div></li><li id="k-Elf"><code><strong class="tok-constructor">Elf</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFormat" title="engine/audit.BinaryFormat">BinaryFormat</a></code><div class="doc-child-prose">ELF object file or executable.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-BinarySpillBudget">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">BinarySpillBudget</strong></code><span class="doc-sig-links"><a href="#t-BinarySpillBudget" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L312" title="View source at line 312">Source</a></span></div>
<div class="doc-body">

Register-spill, call, and cold-path budget for a native binary hot function.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-BinarySpillBudget"><code><strong class="tok-constructor">BinarySpillBudget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a></code><div class="doc-child-prose">Construct BinarySpillBudget from module prefix (empty for bare C/asm names), fn base/variant name, max vec spills, max GP spills, max direct calls, and forbid-shared flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-CodeSpillStats">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">CodeSpillStats</strong></code><span class="doc-sig-links"><a href="#t-CodeSpillStats" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L287" title="View source at line 287">Source</a></span></div>
<div class="doc-body">

Machine-code register-spill and call statistics for one function body.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-CodeSpillStats"><code><strong class="tok-constructor">CodeSpillStats</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a></code><div class="doc-child-prose">Construct CodeSpillStats from vector spill ops, GP spill ops, frame-pointer ops, direct BL/CALL count, and byte length.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-IrAuditReport">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrAuditReport</strong></code><span class="doc-sig-links"><a href="#t-IrAuditReport" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L222" title="View source at line 222">Source</a></span></div>
<div class="doc-body">

Complete LLVM IR hot-loop and cold-path audit report.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IrAuditReport"><code><strong class="tok-constructor">IrAuditReport</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a></code><div class="doc-child-prose">Construct IrAuditReport from total IR fns, audited modules, audited hot fns, total allocs, atomics, applies, shared defs, shared calls, hw checks, module results, and overall pass flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-IrAuditTarget">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrAuditTarget</strong></code><span class="doc-sig-links"><a href="#t-IrAuditTarget" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L90" title="View source at line 90">Source</a></span></div>
<div class="doc-body">

Target module specification for the LLVM IR hot-loop auditor.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IrAuditTarget"><code><strong class="tok-constructor">IrAuditTarget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a></code><div class="doc-child-prose">Construct an IrAuditTarget from module name, tier, hot base function names, forbid-shared flag, and required flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-IrFnResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrFnResult</strong></code><span class="doc-sig-links"><a href="#t-IrFnResult" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L115" title="View source at line 115">Source</a></span></div>
<div class="doc-body">

Audit outcome for a single emitted LLVM IR function definition.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IrFnResult"><code><strong class="tok-constructor">IrFnResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a></code><div class="doc-child-prose">Construct an IrFnResult from full symbol name, base name, alloc count, atomic RC count, apply count, is-shared-def, shared-call count, and pass flag.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-IrHwChecks">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrHwChecks</strong></code><span class="doc-sig-links"><a href="#t-IrHwChecks" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L197" title="View source at line 197">Source</a></span></div>
<div class="doc-body">

Results of the four native hardware/SIMD IR emission checks.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IrHwChecks"><code><strong class="tok-constructor">IrHwChecks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a></code><div class="doc-child-prose">Construct IrHwChecks from hw-crc32c, simd-shuffle-lut, vector-prim-count, vector-ops-ok, and crypto-hw-active.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-IrModuleResult">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">IrModuleResult</strong></code><span class="doc-sig-links"><a href="#t-IrModuleResult" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L152" title="View source at line 152">Source</a></span></div>
<div class="doc-body">

Aggregated LLVM IR hot-loop audit result for one module.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-IrModuleResult"><code><strong class="tok-constructor">IrModuleResult</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a></code><div class="doc-child-prose">Construct an IrModuleResult from module name, tier, hot fn count, allocs, atomics, applies, shared defs, shared calls, passed flag, and per-function results.</div></li></ul></div>
</div>
</article>

# Values

<article class="doc-entry" id="v-arm64-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">arm64-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a></code><span class="doc-sig-links"><a href="#v-arm64-code" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1211" title="View source at line 1211">Source</a></span></div>
<div class="doc-body">

Decode a range `[off .. off + len)` of AArch64 machine code and count vector spills, GP spills, frame ops, and BL calls.

</div>
</article>

<article class="doc-entry" id="v-audit-x86_64-code">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">audit-x86_64-code</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a></code><span class="doc-sig-links"><a href="#v-audit-x86_64-code" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1320" title="View source at line 1320">Source</a></span></div>
<div class="doc-body">

Decode a range `[off .. off + len)` of x86_64 machine code and count vector spills, GP spills, frame ops, and direct calls.

</div>
</article>

<article class="doc-entry" id="v-bin-fn-budget">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-fn-budget</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-bin-fn-budget" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L350" title="View source at line 350">Source</a></span></div>
<div class="doc-body">

Label of the budget that matched this symbol.

</div>
</article>

<article class="doc-entry" id="v-bin-fn-is-shared">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-fn-is-shared</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bin-fn-is-shared" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L358" title="View source at line 358">Source</a></span></div>
<div class="doc-body">

True when this symbol is a `.shared` cold-path outlining stub.

</div>
</article>

<article class="doc-entry" id="v-bin-fn-passed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-fn-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bin-fn-passed" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L362" title="View source at line 362">Source</a></span></div>
<div class="doc-body">

True iff this symbol satisfied every constraint in its budget.

</div>
</article>

<article class="doc-entry" id="v-bin-fn-stats">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-fn-stats</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a></code><span class="doc-sig-links"><a href="#v-bin-fn-stats" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L354" title="View source at line 354">Source</a></span></div>
<div class="doc-body">

Decoded spill and call statistics for this symbol's machine code.

</div>
</article>

<article class="doc-entry" id="v-bin-fn-symbol">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-fn-symbol</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-bin-fn-symbol" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L346" title="View source at line 346">Source</a></span></div>
<div class="doc-body">

Demangled/unprefixed symbol name from the binary's symbol table.

</div>
</article>

<article class="doc-entry" id="v-bin-report-arch">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-arch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a></code><span class="doc-sig-links"><a href="#v-bin-report-arch" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L397" title="View source at line 397">Source</a></span></div>
<div class="doc-body">

Binary CPU architecture (ARM64 or x86_64).

</div>
</article>

<article class="doc-entry" id="v-bin-report-audited-fns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-audited-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bin-report-audited-fns" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L405" title="View source at line 405">Source</a></span></div>
<div class="doc-body">

Number of hot binary symbols audited against budgets.

</div>
</article>

<article class="doc-entry" id="v-bin-report-fns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFnAudit" title="engine/audit.BinaryFnAudit">BinaryFnAudit</a></code><span class="doc-sig-links"><a href="#v-bin-report-fns" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L421" title="View source at line 421">Source</a></span></div>
<div class="doc-body">

Per-function machine-code audit records.

</div>
</article>

<article class="doc-entry" id="v-bin-report-format">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-format</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryFormat" title="engine/audit.BinaryFormat">BinaryFormat</a></code><span class="doc-sig-links"><a href="#v-bin-report-format" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L393" title="View source at line 393">Source</a></span></div>
<div class="doc-body">

Binary container format (Mach-O or ELF).

</div>
</article>

<article class="doc-entry" id="v-bin-report-missing-budgets">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-missing-budgets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-bin-report-missing-budgets" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L425" title="View source at line 425">Source</a></span></div>
<div class="doc-body">

Budget targets that matched zero symbols in the binary.

</div>
</article>

<article class="doc-entry" id="v-bin-report-passed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-bin-report-passed" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L429" title="View source at line 429">Source</a></span></div>
<div class="doc-body">

True iff every budget matched at least one symbol and every matched symbol passed.

</div>
</article>

<article class="doc-entry" id="v-bin-report-total-bl-calls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-total-bl-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bin-report-total-bl-calls" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L417" title="View source at line 417">Source</a></span></div>
<div class="doc-body">

Sum of direct BL/CALL instructions across audited binary symbols.

</div>
</article>

<article class="doc-entry" id="v-bin-report-total-gp-spills">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-total-gp-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bin-report-total-gp-spills" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L413" title="View source at line 413">Source</a></span></div>
<div class="doc-body">

Sum of GP spills across audited binary symbols.

</div>
</article>

<article class="doc-entry" id="v-bin-report-total-symbols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-total-symbols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bin-report-total-symbols" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L401" title="View source at line 401">Source</a></span></div>
<div class="doc-body">

Total executable `.text` symbols parsed from the binary.

</div>
</article>

<article class="doc-entry" id="v-bin-report-total-vec-spills">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">bin-report-total-vec-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-bin-report-total-vec-spills" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L409" title="View source at line 409">Source</a></span></div>
<div class="doc-body">

Sum of vector spills across audited binary symbols.

</div>
</article>

<article class="doc-entry" id="v-binary-audit-error-message">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">binary-audit-error-message</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-binary-audit-error-message" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L379" title="View source at line 379">Source</a></span></div>
<div class="doc-body">

Render a human-readable diagnostic for a BinaryAuditError.

</div>
</article>

<article class="doc-entry" id="v-budget-fn">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">budget-fn</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-budget-fn" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L321" title="View source at line 321">Source</a></span></div>
<div class="doc-body">

Target function base name (or explicit `$mv_*` multiversion name).

</div>
</article>

<article class="doc-entry" id="v-budget-forbid-shared">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">budget-forbid-shared</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-budget-forbid-shared" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L337" title="View source at line 337">Source</a></span></div>
<div class="doc-body">

When True, any `.shared` outlined symbol matching this function fails the audit.

</div>
</article>

<article class="doc-entry" id="v-budget-max-bl-calls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">budget-max-bl-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-budget-max-bl-calls" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L333" title="View source at line 333">Source</a></span></div>
<div class="doc-body">

Maximum allowed direct `BL` / `CALL` instructions.

</div>
</article>

<article class="doc-entry" id="v-budget-max-gp-spills">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">budget-max-gp-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-budget-max-gp-spills" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L329" title="View source at line 329">Source</a></span></div>
<div class="doc-body">

Maximum allowed general-purpose stack spills/reloads (excluding FP/LR frame save).

</div>
</article>

<article class="doc-entry" id="v-budget-max-vec-spills">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">budget-max-vec-spills</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-budget-max-vec-spills" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L325" title="View source at line 325">Source</a></span></div>
<div class="doc-body">

Maximum allowed vector register stack spills/reloads.

</div>
</article>

<article class="doc-entry" id="v-budget-module">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">budget-module</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-budget-module" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L317" title="View source at line 317">Source</a></span></div>
<div class="doc-body">

Module prefix (empty string for bare symbols).

</div>
</article>

<article class="doc-entry" id="v-elf-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">elf-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a></code><span class="doc-sig-links"><a href="#v-elf-binary" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1795" title="View source at line 1795">Source</a></span></div>
<div class="doc-body">

Audit an ELF binary or object file against register-spill and cold-path budgets.

</div>
</article>

<article class="doc-entry" id="v-engine-default-ir-targets">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">engine-default-ir-targets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a></code><span class="doc-sig-links"><a href="#v-engine-default-ir-targets" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L602" title="View source at line 602">Source</a></span></div>
<div class="doc-body">

Default hot-loop LLVM IR audit targets covering all 15 engine/protocol/
storage/consensus modules plus `Net.Http.V1.Conn` request serialization and
optional HTTP client hot modules (`Net.Http.Client`, `Net.Http.Client.Policy`).

</div>
</article>

<article class="doc-entry" id="v-engine-default-spill-budgets">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">engine-default-spill-budgets</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a></code><span class="doc-sig-links"><a href="#v-engine-default-spill-budgets" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1864" title="View source at line 1864">Source</a></span></div>
<div class="doc-body">

Default ARM64 verified zero-vector-spill budgets for the compiled `-O3` engine binary.

</div>
</article>

<article class="doc-entry" id="v-engine-default-spill-budgets-for">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">engine-default-spill-budgets-for</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryArch" title="engine/audit.BinaryArch">BinaryArch</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a></code><span class="doc-sig-links"><a href="#v-engine-default-spill-budgets-for" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1844" title="View source at line 1844">Source</a></span></div>
<div class="doc-body">

Default verified zero-vector-spill budgets for the compiled `-O3` engine binary on the given CPU architecture.

</div>
</article>

<article class="doc-entry" id="v-from-audit-report">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-audit-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Check" title="effect/test.Check">Check</a></code><span class="doc-sig-links"><a href="#v-from-audit-report" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1876" title="View source at line 1876">Source</a></span></div>
<div class="doc-body">

Alias for `binary-report-to-checks`.

</div>
</article>

<article class="doc-entry" id="v-from-binary-report">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-binary-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Check" title="effect/test.Check">Check</a></code><span class="doc-sig-links"><a href="#v-from-binary-report" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1868" title="View source at line 1868">Source</a></span></div>
<div class="doc-body">

Convert a `BinaryAuditReport` into `Effect.Test.Check` assertions.

</div>
</article>

<article class="doc-entry" id="v-from-ir-report">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">from-ir-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/effect/test/#t-Check" title="effect/test.Check">Check</a></code><span class="doc-sig-links"><a href="#v-from-ir-report" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1072" title="View source at line 1072">Source</a></span></div>
<div class="doc-body">

Convert an `IrAuditReport` into `Effect.Test.Check` assertions.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-allocs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-allocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-fn-allocs" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L128" title="View source at line 128">Source</a></span></div>
<div class="doc-body">

Number of heap allocation calls in the function body.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-applies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-applies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-fn-applies" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L136" title="View source at line 136">Source</a></span></div>
<div class="doc-body">

Number of indirect closure calls (`cinch_apply`, `__apply`) in the body.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-atomic-rc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-atomic-rc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-fn-atomic-rc" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L132" title="View source at line 132">Source</a></span></div>
<div class="doc-body">

Number of atomic RC operations (`cmpxchg`, `atomicrmw`, `cinch_*_mt`) in the body.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-base">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-base</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ir-fn-base" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L124" title="View source at line 124">Source</a></span></div>
<div class="doc-body">

Base function name with specialization/multiversion suffixes stripped.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-is-shared-def">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-is-shared-def</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-fn-is-shared-def" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L140" title="View source at line 140">Source</a></span></div>
<div class="doc-body">

True when this function definition is a `.shared` cold-path outlining stub.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ir-fn-name" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L120" title="View source at line 120">Source</a></span></div>
<div class="doc-body">

Full LLVM IR function symbol name.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-passed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-fn-passed" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L148" title="View source at line 148">Source</a></span></div>
<div class="doc-body">

True iff all hot-loop invariants passed for this function.

</div>
</article>

<article class="doc-entry" id="v-ir-fn-shared-calls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-fn-shared-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-fn-shared-calls" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L144" title="View source at line 144">Source</a></span></div>
<div class="doc-body">

Number of calls to `.shared` outlining stubs inside the body.

</div>
</article>

<article class="doc-entry" id="v-ir-hw-crc32c">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-hw-crc32c</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-hw-crc32c" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L202" title="View source at line 202">Source</a></span></div>
<div class="doc-body">

True when hardware Castagnoli CRC32C inline asm (`crc32cb/w/x` or `crc32b/l/q`) was emitted.

</div>
</article>

<article class="doc-entry" id="v-ir-hw-crypto-active">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-hw-crypto-active</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-hw-crypto-active" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L218" title="View source at line 218">Source</a></span></div>
<div class="doc-body">

True when hardware AES/CLMUL instructions (`aese`/`aesmc`/`pmull` or `aesenc`/`pclmulqdq`) were emitted.

</div>
</article>

<article class="doc-entry" id="v-ir-hw-shuffle-lut">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-hw-shuffle-lut</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-hw-shuffle-lut" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L206" title="View source at line 206">Source</a></span></div>
<div class="doc-body">

True when hardware 16-byte LUT shuffle (`tbl` or `pshufb`) was emitted.

</div>
</article>

<article class="doc-entry" id="v-ir-hw-vector-ops-ok">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-hw-vector-ops-ok</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-hw-vector-ops-ok" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L214" title="View source at line 214">Source</a></span></div>
<div class="doc-body">

True when at least 6 native 128-bit LLVM vector IR primitives were emitted.

</div>
</article>

<article class="doc-entry" id="v-ir-hw-vector-prim-count">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-hw-vector-prim-count</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-hw-vector-prim-count" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L210" title="View source at line 210">Source</a></span></div>
<div class="doc-body">

Count of emitted SIMD primitives containing native LLVM vector IR.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-allocs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-allocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-mod-allocs" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L169" title="View source at line 169">Source</a></span></div>
<div class="doc-body">

Total heap allocation calls across matched functions in this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-applies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-applies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-mod-applies" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L177" title="View source at line 177">Source</a></span></div>
<div class="doc-body">

Total indirect closure calls across matched functions in this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-atomic-rc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-atomic-rc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-mod-atomic-rc" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L173" title="View source at line 173">Source</a></span></div>
<div class="doc-body">

Total atomic RC operations across matched functions in this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-fns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrFnResult" title="engine/audit.IrFnResult">IrFnResult</a></code><span class="doc-sig-links"><a href="#v-ir-mod-fns" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L193" title="View source at line 193">Source</a></span></div>
<div class="doc-body">

Detailed per-function audit results for this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-hot-fns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-hot-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-mod-hot-fns" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L165" title="View source at line 165">Source</a></span></div>
<div class="doc-body">

Number of audited hot functions matched in this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-name">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-name</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ir-mod-name" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L157" title="View source at line 157">Source</a></span></div>
<div class="doc-body">

Module name.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-passed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-mod-passed" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L189" title="View source at line 189">Source</a></span></div>
<div class="doc-body">

True iff all hot-loop invariants passed for this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-shared-calls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-shared-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-mod-shared-calls" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L185" title="View source at line 185">Source</a></span></div>
<div class="doc-body">

Total calls to `.shared` outlining stubs across matched functions in this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-shared-defs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-shared-defs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-mod-shared-defs" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L181" title="View source at line 181">Source</a></span></div>
<div class="doc-body">

Total `.shared` outlining stub definitions matched in this module.

</div>
</article>

<article class="doc-entry" id="v-ir-mod-tier">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-mod-tier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ir-mod-tier" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L161" title="View source at line 161">Source</a></span></div>
<div class="doc-body">

Module audit tier.

</div>
</article>

<article class="doc-entry" id="v-ir-report-allocs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-allocs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-allocs" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L239" title="View source at line 239">Source</a></span></div>
<div class="doc-body">

Total heap allocation calls across audited hot functions.

</div>
</article>

<article class="doc-entry" id="v-ir-report-applies">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-applies</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-applies" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L247" title="View source at line 247">Source</a></span></div>
<div class="doc-body">

Total indirect closure calls across audited hot functions.

</div>
</article>

<article class="doc-entry" id="v-ir-report-atomic-rc">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-atomic-rc</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-atomic-rc" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L243" title="View source at line 243">Source</a></span></div>
<div class="doc-body">

Total atomic RC operations across audited hot functions.

</div>
</article>

<article class="doc-entry" id="v-ir-report-audited-hot-fns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-audited-hot-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-audited-hot-fns" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L235" title="View source at line 235">Source</a></span></div>
<div class="doc-body">

Total hot functions audited across all modules.

</div>
</article>

<article class="doc-entry" id="v-ir-report-audited-modules">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-audited-modules</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-audited-modules" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L231" title="View source at line 231">Source</a></span></div>
<div class="doc-body">

Number of modules audited.

</div>
</article>

<article class="doc-entry" id="v-ir-report-hw-checks">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-hw-checks</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrHwChecks" title="engine/audit.IrHwChecks">IrHwChecks</a></code><span class="doc-sig-links"><a href="#v-ir-report-hw-checks" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L259" title="View source at line 259">Source</a></span></div>
<div class="doc-body">

Hardware/SIMD IR emission check results.

</div>
</article>

<article class="doc-entry" id="v-ir-report-modules">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-modules</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrModuleResult" title="engine/audit.IrModuleResult">IrModuleResult</a></code><span class="doc-sig-links"><a href="#v-ir-report-modules" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L263" title="View source at line 263">Source</a></span></div>
<div class="doc-body">

Per-module audit summaries.

</div>
</article>

<article class="doc-entry" id="v-ir-report-passed">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-passed</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-report-passed" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L267" title="View source at line 267">Source</a></span></div>
<div class="doc-body">

True iff every audited module and mandatory hardware SIMD check passed.

</div>
</article>

<article class="doc-entry" id="v-ir-report-shared-calls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-shared-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-shared-calls" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L255" title="View source at line 255">Source</a></span></div>
<div class="doc-body">

Total `.shared` stub calls inside audited hot functions.

</div>
</article>

<article class="doc-entry" id="v-ir-report-shared-defs">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-shared-defs</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-shared-defs" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L251" title="View source at line 251">Source</a></span></div>
<div class="doc-body">

Total `.shared` stub definitions matched across audited hot targets.

</div>
</article>

<article class="doc-entry" id="v-ir-report-total-ir-fns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-report-total-ir-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-ir-report-total-ir-fns" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L227" title="View source at line 227">Source</a></span></div>
<div class="doc-body">

Total `define` blocks parsed from the `.ll` input.

</div>
</article>

<article class="doc-entry" id="v-ir-target-fns">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-target-fns</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ir-target-fns" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L103" title="View source at line 103">Source</a></span></div>
<div class="doc-body">

Base hot function names (before specialization/multiversion suffixes).

</div>
</article>

<article class="doc-entry" id="v-ir-target-forbid-shared">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-target-forbid-shared</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-target-forbid-shared" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L107" title="View source at line 107">Source</a></span></div>
<div class="doc-body">

When True, `.shared` cold-path definitions and calls inside hot functions fail the audit.

</div>
</article>

<article class="doc-entry" id="v-ir-target-module">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-target-module</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ir-target-module" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L95" title="View source at line 95">Source</a></span></div>
<div class="doc-body">

Audited module name (e.g. "Engine.Simd.Scan").

</div>
</article>

<article class="doc-entry" id="v-ir-target-required">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-target-required</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-ir-target-required" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L111" title="View source at line 111">Source</a></span></div>
<div class="doc-body">

When True, matching zero functions in the module fails the audit.

</div>
</article>

<article class="doc-entry" id="v-ir-target-tier">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">ir-target-tier</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-ir-target-tier" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L99" title="View source at line 99">Source</a></span></div>
<div class="doc-body">

Audit tier label ("primary" or "extended").

</div>
</article>

<article class="doc-entry" id="v-llvm-ir">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">llvm-ir</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditTarget" title="engine/audit.IrAuditTarget">IrAuditTarget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a></code><span class="doc-sig-links"><a href="#v-llvm-ir" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1057" title="View source at line 1057">Source</a></span></div>
<div class="doc-body">

Audit raw LLVM IR `.ll` bytes against the provided list of hot-loop module targets.

</div>
</article>

<article class="doc-entry" id="v-llvm-ir-default">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">llvm-ir-default</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a></code><span class="doc-sig-links"><a href="#v-llvm-ir-default" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1068" title="View source at line 1068">Source</a></span></div>
<div class="doc-body">

Audit raw LLVM IR `.ll` bytes using `engine-default-ir-targets`.

</div>
</article>

<article class="doc-entry" id="v-macho-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">macho-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a></code><span class="doc-sig-links"><a href="#v-macho-binary" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1671" title="View source at line 1671">Source</a></span></div>
<div class="doc-body">

Audit a Mach-O binary or object file against register-spill and cold-path budgets.

</div>
</article>

<article class="doc-entry" id="v-native-binary">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">native-binary</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bytes/" title="Bytes">Bytes</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinarySpillBudget" title="engine/audit.BinarySpillBudget">BinarySpillBudget</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditError" title="engine/audit.BinaryAuditError">BinaryAuditError</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a></code><span class="doc-sig-links"><a href="#v-native-binary" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1824" title="View source at line 1824">Source</a></span></div>
<div class="doc-body">

Auto-detect Mach-O vs ELF container magic and audit native machine code against budgets.

</div>
</article>

<article class="doc-entry" id="v-render-binary-report">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-binary-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-BinaryAuditReport" title="engine/audit.BinaryAuditReport">BinaryAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-binary-report" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1905" title="View source at line 1905">Source</a></span></div>
<div class="doc-body">

Render a concise human-readable summary of a native binary spill audit report.

</div>
</article>

<article class="doc-entry" id="v-render-ir-report">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">render-ir-report</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-IrAuditReport" title="engine/audit.IrAuditReport">IrAuditReport</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-render-ir-report" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L1102" title="View source at line 1102">Source</a></span></div>
<div class="doc-body">

Render a concise human-readable summary of an LLVM IR audit report.

</div>
</article>

<article class="doc-entry" id="v-spill-bl-calls">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spill-bl-calls</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-spill-bl-calls" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L304" title="View source at line 304">Source</a></span></div>
<div class="doc-body">

Direct function call instructions (`BL` on ARM64, `CALL rel32` on x86_64).

</div>
</article>

<article class="doc-entry" id="v-spill-code-bytes">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spill-code-bytes</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-spill-code-bytes" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L308" title="View source at line 308">Source</a></span></div>
<div class="doc-body">

Number of machine-code bytes decoded for the function.

</div>
</article>

<article class="doc-entry" id="v-spill-frame-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spill-frame-ops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-spill-frame-ops" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L300" title="View source at line 300">Source</a></span></div>
<div class="doc-body">

Frame-pointer prologue/epilogue instructions (`stp/ldp x29, x30, [sp, ...]` or `push/pop rbp`).

</div>
</article>

<article class="doc-entry" id="v-spill-gp-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spill-gp-ops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-spill-gp-ops" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L296" title="View source at line 296">Source</a></span></div>
<div class="doc-body">

General-purpose stack spill/reload instructions (excluding `x29, x30` frame-pointer save/restore).

</div>
</article>

<article class="doc-entry" id="v-spill-vec-ops">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">spill-vec-ops</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/engine/audit/#t-CodeSpillStats" title="engine/audit.CodeSpillStats">CodeSpillStats</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="U64">U64</a></code><span class="doc-sig-links"><a href="#v-spill-vec-ops" title="Permalink">#</a><a href="/packages/stdlib/engine/audit/source/#L292" title="View source at line 292">Source</a></span></div>
<div class="doc-body">

Vector (`Q`/`D` on ARM64; `XMM`/`YMM`/`ZMM` on x86_64) stack spill and reload instructions.

</div>
</article>
