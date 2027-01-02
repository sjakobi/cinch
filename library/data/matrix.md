# data/matrix

Matrix construction, shape checks, indexing, transformation, and arithmetic operations.

<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> <code>import data/matrix</code></div><div class="doc-mod-bar-links"><a href="/packages/stdlib/data/matrix/source/">View source</a><a href="/packages/search/?q=%2Bdata/matrix">Search module</a><a href="/reference-sources/data/matrix.cinch" download="matrix.cinch">Download .cinch</a><a href="/packages/stdlib/">All stdlib modules</a></div></div>

**Dependencies:** [data/bool](bool.md), [data/list](list.md), [data/machine](machine.md), [data/option](option.md), [data/result](result.md), [data/string](string.md).

<details class="doc-notes"><summary>Module notes</summary>

Data.Matrix: dense `F64` matrices, dimensions checked at every
operation.

The Ruby `Matrix` family (design/stdlib-parity-ruby.md, the P38
numeric port: "Matrix as a concrete type with explicit operations,
the P2 discipline: types and operations, no numeric tower") as a
dense row-major `F64` matrix over `Data.List`: a value is rows of
`F64` cells, `rows`/`cols` are the dimensions, and every
shape-sensitive operation checks the dimensions and reports a NAMED
error rather than producing a wrong-shaped result. The shape
invariant (every row exactly `cols` long) is enforced at
construction (`matrix`), so it holds for every value the type
carries; the constructor stays module-private so nothing can build a
ragged one (decision D143's surface rule).

The laws the surface must satisfy (the Ruby behaviours pinned in the
parity note, asserted consumer-side in
seed/tests/lib_matrix.rs): `identity n * m == m` for an
n-column m, `(a * b).transpose == b.transpose * a.transpose`,
`determinant (identity n) == 1`, and a singular matrix has
determinant 0 within a documented tolerance.

Module scheme (design/base-library.md): `Data.*` is the concrete
types, and this module is the type's home; `Text.*` owns conversion
to `String`, so `to-string` is a plain function here (there is no
`Show F64`: `Data.Machine` gives `F64` no Eq/Ord and no text
instance, decision D6/D106's dash-style names used throughout).

THE DETERMINANT ALGORITHM: cofactor expansion along the first row
(`det A = sum over j of (-1)^j * A[0][j] * det(minor(A, 0, j))`).
It is correct and short but FACTORIAL: O(n!) multiplications, each
minor rebuild costing O(n^2). It is deliberately adequate for the
small matrices this slice is verified on; an LU/QR family would
replace it and is refused below.

Named refusals (boundaries this module deliberately does not cross):
  sparse matrices: the representation is dense (a full `List` of
    `List F64`); a sparse family is a different type, not a mode of
    this one;
  decompositions (LU, QR, Cholesky) and `inverse`: none are shipped;
    the determinant uses cofactor expansion and no operation needs a
    factorization;
  integer or rational matrices: the cell type is `F64` only (an
    `Int`/`Rational` matrix is a different carrier, the parity
    note's `Rational` family, not a parameter of this one);
  `Matrix#/` and `Matrix#**`: not ported (division needs the refused
    inverse; the general power needs exponentiation by squaring over
    a decomposition).

</details>

<details class="doc-synopsis" open><summary>Synopsis (17 declarations)</summary>
<ul class="doc-synopsis-list"><li><a class="syn-name" href="#t-Error">Error</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code></li><li><a class="syn-name" href="#t-Matrix">Matrix</a><code class="syn-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Matrix</strong></code></li><li><a class="syn-name" href="#v-add">add</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code></li><li><a class="syn-name" href="#v-at">at</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-cols">cols</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">cols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-determinant">determinant</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">determinant</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code></li><li><a class="syn-name" href="#v-equals">equals</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equals</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-equals-within">equals-within</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">equals-within</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code></li><li><a class="syn-name" href="#v-identity">identity</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">identity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code></li><li><a class="syn-name" href="#v-matrix">matrix</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">matrix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code></li><li><a class="syn-name" href="#v-mul">mul</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code></li><li><a class="syn-name" href="#v-mul-vector">mul-vector</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">mul-vector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code></li><li><a class="syn-name" href="#v-rows">rows</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">rows</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code></li><li><a class="syn-name" href="#v-scale">scale</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">scale</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code></li><li><a class="syn-name" href="#v-sub">sub</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code></li><li><a class="syn-name" href="#v-to-string">to-string</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code></li><li><a class="syn-name" href="#v-transpose">transpose</a><code class="syn-sig"><strong class="doc-decl-name tok-variable">transpose</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code></li></ul>
</details>

# Types

<article class="doc-entry" id="t-Error">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Error</strong></code><span class="doc-sig-links"><a href="#t-Error" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L70" title="View source at line 70">Source</a></span></div>
<div class="doc-body">

The named errors; every shape violation is one of these, never a
wrong-shaped result.

<div class="doc-children"><h4>Constructors</h4><ul><li id="k-RaggedRows"><code><strong class="tok-constructor">RaggedRows</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a></code><div class="doc-child-prose">(row index, expected width, found width): a row of a ragged matrix call, found at construction.</div></li><li id="k-DimensionMismatch"><code><strong class="tok-constructor">DimensionMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a></code><div class="doc-child-prose">(rows a, cols a, rows b, cols b): two matrices whose shapes do not fit the operation (add/sub need equal shapes, mul needs cols a == rows b).</div></li><li id="k-VectorMismatch"><code><strong class="tok-constructor">VectorMismatch</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a></code><div class="doc-child-prose">(cols a, vector length): mul-vector needs cols a equal to the vector length.</div></li><li id="k-IndexOutOfRange"><code><strong class="tok-constructor">IndexOutOfRange</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a></code><div class="doc-child-prose">(row, col, rows, cols): an at index outside the matrix.</div></li><li id="k-NotSquare"><code><strong class="tok-constructor">NotSquare</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a></code><div class="doc-child-prose">(rows, cols): determinant of a non-square matrix.</div></li></ul></div>
</div>
</article>

<article class="doc-entry" id="t-Matrix">
<div class="doc-sig-bar"><code class="doc-sig"><span class="tok-keyword">data</span> <strong class="doc-decl-name tok-constructor">Matrix</strong></code><span class="doc-sig-links"><a href="#t-Matrix" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L65" title="View source at line 65">Source</a></span></div>
<div class="doc-body">

The dense matrix: the dimensions and the row-major rows. The
constructor is module-private (the ragged invariant lives at
`matrix`, so no other value can exist ragged).

</div>
</article>

# Values

<article class="doc-entry" id="v-add">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">add</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code><span class="doc-sig-links"><a href="#v-add" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L200" title="View source at line 200">Source</a></span></div>
</article>

<article class="doc-entry" id="v-at">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">at</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-at" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L176" title="View source at line 176">Source</a></span></div>
<div class="doc-body">

The cell, or a named `IndexOutOfRange`. Both indices are
zero-based; the guard makes `row-of`/`element-of` total so their
fallback is never observed.

</div>
</article>

<article class="doc-entry" id="v-cols">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">cols</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-cols" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L90" title="View source at line 90">Source</a></span></div>
</article>

<article class="doc-entry" id="v-determinant">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">determinant</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a></code><span class="doc-sig-links"><a href="#v-determinant" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L266" title="View source at line 266">Source</a></span></div>
<div class="doc-body">

Cofactor expansion along the first row (see the header: O(n!) time,
each minor rebuild O(n^2)). A non-square matrix is refused before
any expansion.

</div>
</article>

<article class="doc-entry" id="v-equals">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equals</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-equals" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L309" title="View source at line 309">Source</a></span></div>
</article>

<article class="doc-entry" id="v-equals-within">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">equals-within</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/bool/" title="Bool">Bool</a></code><span class="doc-sig-links"><a href="#v-equals-within" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L336" title="View source at line 336">Source</a></span></div>
</article>

<article class="doc-entry" id="v-identity">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">identity</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code><span class="doc-sig-links"><a href="#v-identity" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L252" title="View source at line 252">Source</a></span></div>
</article>

<article class="doc-entry" id="v-matrix">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">matrix</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>) <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code><span class="doc-sig-links"><a href="#v-matrix" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L159" title="View source at line 159">Source</a></span></div>
<div class="doc-body">

Construct a matrix from its rows: the first row fixes the width
and every later row must match it. Ragged input is refused here,
before any value exists, so `at`/`rows`/`cols` never see a ragged
matrix. An empty row list is the 0x0 matrix.

</div>
</article>

<article class="doc-entry" id="v-mul">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mul</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code><span class="doc-sig-links"><a href="#v-mul" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L233" title="View source at line 233">Source</a></span></div>
</article>

<article class="doc-entry" id="v-mul-vector">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">mul-vector</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> (<a class="doc-type-link tok-constructor" href="/packages/stdlib/data/list/#t-List" title="data/core.List">List</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a>)</code><span class="doc-sig-links"><a href="#v-mul-vector" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L244" title="View source at line 244">Source</a></span></div>
</article>

<article class="doc-entry" id="v-rows">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">rows</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/nat/" title="Nat">Nat</a></code><span class="doc-sig-links"><a href="#v-rows" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L86" title="View source at line 86">Source</a></span></div>
</article>

<article class="doc-entry" id="v-scale">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">scale</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/machine/" title="F64">F64</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code><span class="doc-sig-links"><a href="#v-scale" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L212" title="View source at line 212">Source</a></span></div>
</article>

<article class="doc-entry" id="v-sub">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">sub</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/result/#t-Result" title="data/core.Result">Result</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Error" title="data/matrix.Error">Error</a> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code><span class="doc-sig-links"><a href="#v-sub" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L206" title="View source at line 206">Source</a></span></div>
</article>

<article class="doc-entry" id="v-to-string">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">to-string</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/string/#t-String" title="data/string.String">String</a></code><span class="doc-sig-links"><a href="#v-to-string" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L390" title="View source at line 390">Source</a></span></div>
</article>

<article class="doc-entry" id="v-transpose">
<div class="doc-sig-bar"><code class="doc-sig"><strong class="doc-decl-name tok-variable">transpose</strong>: <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a> <span class="tok-operator">-&gt;</span> <a class="doc-type-link tok-constructor" href="/packages/stdlib/data/matrix/#t-Matrix" title="data/matrix.Matrix">Matrix</a></code><span class="doc-sig-links"><a href="#v-transpose" title="Permalink">#</a><a href="/packages/stdlib/data/matrix/source/#L249" title="View source at line 249">Source</a></span></div>
</article>
