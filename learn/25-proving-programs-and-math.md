# 25. Proving programs and mathematics

> **No prior proof-assistant background needed.** Everything in this chapter uses plain ASCII, with no special Unicode keyboard shortcuts or prior Lean, Coq, or Verus experience required.

Unit tests check that your function works on one input (such as `x = 5`). A **proof** checks that a property holds for *every* valid input before your program runs, with zero runtime cost because every proof erases before code generation.

This chapter takes you from one-line arithmetic proofs to verifying mutable state invariants and porting mathematics from Lean 4 or Verus.

Prerequisites: [dependent types, finite indices, and proofs](14-dependent-types-and-proofs.md) for `Prop`, `Eq`, and `%0` erasure. For the full type-theoretic rules, see [dependent types, proofs, and erasure](../reference/08-dependent-types-and-proofs.md).

---

## 1. Logical vocabulary (pure ASCII + optional Unicode)

Every proof can be written in pure ASCII, and Cinch also accepts standard Unicode math aliases when pasting from Lean 4 or Mathlib:

| Concept | Pure ASCII (primary) | Optional Unicode | Read aloud as |
| --- | --- | --- | --- |
| Equality | `a == b` (or `Eq a b`) | `a == b` | "`a` equals `b`" |
| Inequality | `a /= b`, `a <= b`, `a < b`, `a >= b`, `a > b` | `≠`, `≤`, `<`, `≥`, `>` | "not equal", "at most", ... |
| Power (exponent) | `x^2`, `(a + b)^3` | `x^2` | "`x` squared", "`(a + b)` cubed" |
| Divisibility | `d %\| n` | `d ∣ n` | "`d` divides `n`" |
| Multiplication | `a * b` | `a × b` | "`a` times `b`" |
| Logical AND | `p && q` | `p ∧ q` | "`p` and `q`" |
| Logical OR | `p \|\| q` | `p ∨ q` | "`p` or `q`" |
| Logical NOT | `Not p` | `¬p` | "not `p`" |
| Function / arrow | `A -> B` | `A → B` | "`A` to `B`" |
| Implication | `p ==> q` | `p ⇒ q` | "if `p`, then `q`" |
| Equivalence (iff) | `p <-> q` | `p ↔ q` | "`p` if and only if `q`" |
| Universal quantifier | `forall (x: T). p` | `∀ (x: T). p` | "for every `x` of type `T`, `p` holds" |
| Existential quantifier | `exists (x: T). p` | `∃ (x: T). p` | "there exists some `x` of type `T` such that `p` holds" |
| Reverse rewrite | `<- h` | `← h` | "rewrite right-to-left using `h`" |

---

## 2. Your first proofs: `norm_num`, `omega`, and `ring`

Declare a theorem with `proof`. Its signature states the claim, and its body supplies a proof with `by <tactic>`:

<!-- cinch:run exit=0 -->
```cinch
-- 1. Concrete arithmetic facts: `norm_num` evaluates ground expressions.
proof pythagorean-triple: 3^2 + 4^2 == 5^2
pythagorean-triple = by norm_num

-- 2. Linear integer/natural arithmetic: `omega` solves linear bounds and equalities.
proof triangle-step: (x: Nat) -> (y: Nat) -> (h: x <= y) -> x + 1 <= y + 2
triangle-step x y h = by omega

-- 3. Polynomial algebra: `ring` normalizes expressions built from +, -, *, ^.
proof binomial-square: (a: Int) -> (b: Int) ->
  (a + b)^2 == a^2 + 2 * a * b + b^2
binomial-square a b = by ring

main: Int
main = 0
```

### Which arithmetic tactic should I reach for first?

| Goal shape | Tactic | Example |
| --- | --- | --- |
| Concrete numbers (`3*3 + 4*4 == 5*5`) | `by norm_num` | Ground arithmetic and booleans |
| Linear inequalities / `Nat` bounds | `by omega` | `x <= y ==> 2 * x + 1 <= 2 * y + 2` |
| Polynomial identity (`+`, `-`, `*`) | `by ring` | `(a - b) * (a + b) == a * a - b * b` |
| Sign / non-negativity / sum of squares | `by positivity` | `0 < x * x + y * y + 1` |
| Linear arithmetic + polynomial cleanup | `by linarith` | Combines `ring_nf` with linear solving |
| Nonlinear inequalities with hypotheses | `by nlinarith` | `0 <= a && 0 <= b ==> 0 <= a * b` |

If a claim is false (such as `Eq ((a + b)^2) (a^2 + b^2)`), the compiler rejects it because no tactic can certify a false statement.

---

## 3. Readable step-by-step proofs: `calc`, `have`, and `assert ... by`

When a proof needs multiple steps, lay it out clearly one step at a time.

### Equational and inequality chains with `calc`

A `calc` block chains steps where each line justifies one hop and `_` repeats the previous right-hand side:

<!-- cinch:run exit=0 -->
```cinch
-- Torricelli's kinematics identity: v^2 - v0^2 = 2 * a * dx (scaled by 2)
proof torricelli: (v0: Int) -> (a: Int) -> (t: Int) ->
  (v0 + a * t)^2 - v0^2 == a * (2 * v0 * t + a * t^2)
torricelli v0 a t = calc
  (v0 + a * t)^2 - v0^2 == v0^2 + 2 * v0 * a * t + a^2 * t^2 - v0^2 by ring
  _ == 2 * v0 * a * t + a^2 * t^2 by ring
  _ == a * (2 * v0 * t + a * t^2) by ring

main: Int
main = 0
```

`calc` works with `==`, `<=`, `<`, `>=`, and `>`, combining transitive relations automatically (so `a <= b` followed by `b < c` proves `a < c`).

### Local helper facts with `have ... by`

Use `have name: Prop by tactic` on its own line to introduce an intermediate fact in scope for the rest of the proof:

<!-- cinch:run exit=0 -->
```cinch
-- 2D Cauchy-Schwarz inequality: (a*c + b*d)^2 <= (a^2 + b^2)*(c^2 + d^2)
proof cauchy-schwarz-dim2: (a: Int) -> (b: Int) -> (c: Int) -> (d: Int) ->
  (a * c + b * d)^2 <= (a^2 + b^2) * (c^2 + d^2)
cauchy-schwarz-dim2 a b c d =
  have lagrange: (a^2 + b^2) * (c^2 + d^2) - (a * c + b * d)^2 == (a * d - b * c)^2 by ring
  have sq-nonneg: 0 <= (a * d - b * c)^2 by positivity
  by nlinarith

main: Int
main = 0
```

### Verus-style inline `assert ... by` inside executable code

Inside runtime functions, `assert Prop by tactic` checks a fact at compile time, puts it into scope for subsequent refinement checks, and erases completely before code generation:

<!-- cinch:run exit=0 -->
```cinch
-- Verified lease helper: prove the remaining lease budget is strictly positive.
type PosNat = { rem: Nat | 0 < rem }

safe-remaining-budget: (now: Nat) -> (expires-at: Nat) -> (margin: Nat) ->
  Option PosNat
safe-remaining-budget now expires-at margin =
  if now + margin < expires-at then
    assert 0 < expires-at - now by omega
    Some (expires-at - now)
  else
    None

main: Int
main = 0
```

No semicolons or `in` keywords are needed; write the next statement directly underneath.

---

## 4. Structured logic tactics (`by` blocks)

When a goal involves `==>`, `<->`, `&&`, `||`, `forall`, `exists`, or `Not`, place each step on its own indented line after `by`:

| Step | What it does |
| --- | --- |
| `intro` / `intro h` | Moves the left side of `p ==> q` or binder of `forall (x: T). p` into assumptions |
| `intros` | Introduces all leading `==>` and `forall` binders at once |
| `split` / `constructor` | Splits `p && q` into two subgoals or `p <-> q` into `p ==> q` and `q ==> p` |
| `left` / `right` | Chooses the left or right branch of `p || q` |
| `use e` / `witness e` | Supplies witness `e` for `exists (x: T). p` |
| `cases h` | Unpacks `p || q`, `p && q`, `p <-> q`, or `exists (x: T). p` |
| `unfold Name` | Expands a `prop Name` definition in the goal and hypotheses |
| `rw [h]` / `rw [<- h]` | Rewrites using equality `h` left-to-right or right-to-left |
| `simp` / `simp [l1, <- l2]` | Simplifies using algebra rules and `#[simp]` lemmas |
| `assumption` | Closes the goal if it matches an active hypothesis |
| `contradiction` | Closes any goal from contradictory hypotheses (`p` and `Not p`, or `False`) |
| `exfalso` | Changes the goal to `False` |
| `by_contra` | Proof by contradiction: assumes `Not goal` and changes goal to `False` |

### Example: proving a logical equivalence (`<->`)

<!-- cinch:run exit=0 -->
```cinch
proof and-comm-iff: (a: Int) -> (b: Int) ->
  (a <= b && 0 <= a) <-> (0 <= a && a <= b)
and-comm-iff a b = by
  split
  intro h
  cases h
  split
  assumption
  assumption
  intro h
  cases h
  split
  assumption
  assumption

main: Int
main = 0
```

---

## 5. Defining your own predicates: `prop` and `data ... : Prop`

### Named predicates with `prop`

Use `prop` for reusable mathematical definitions (and built-in `%|` for divisibility):

<!-- cinch:run exit=0 -->
```cinch
prop IsEven (n: Int) = exists (k: Int). n == 2 * k

proof six-is-even: IsEven 6
six-is-even = by
  unfold IsEven
  use 3
  norm_num

proof three-divides-twelve: 3 %| 12
three-divides-twelve = by
  use 4
  norm_num

main: Int
main = 0
```

### Inductive propositions with `data ... : Prop`

When a property is defined inductively by inference rules, annotate a `data` declaration with `: Prop`. Its constructors are erased proof terms:

<!-- cinch:run exit=0 -->
```cinch
data EvenInd (n: Nat): Prop
  | EvenZero: EvenInd 0
  | EvenStep: (k: Nat) -> EvenInd k -> EvenInd (k + 2)

proof four-is-even-ind: EvenInd 4
four-is-even-ind = EvenStep 2 (EvenStep 0 EvenZero)

main: Int
main = 0
```

---

## 6. High-powered automation: `#[simplify]` / `#[simp]`, `grind`, and `bv_decide`

- **`#[simplify]` (or `#[simp]`) lemmas**: Mark a verified `proof` with `#[simplify]` to register it for `by simplify` (`by simp`), refinement obligations, and `#[rewrite]` optimization rules. Lemmas may include `Prop` preconditions discharged automatically by `omega` or recursive `simplify`.
- **Targeted simplification**:
  - `by simplify [lem1, <- lem2]` adds extra lemmas to the ambient set.
  - `by simplify only [lem1, lem2]` uses only the listed lemmas.
  - `by simplify all` (`by simp_all` / `by simplify at *`) simplifies all hypotheses and the goal together.
  - `by simplify at h` simplifies hypothesis `h`.

<!-- cinch:check -->
```cinch
clamp-pos: Int -> Int
clamp-pos 1 = 1
clamp-pos _ = 0

#[simplify]
proof clamp-pos-one: clamp-pos 1 == 1
clamp-pos-one = by simplify

#[simplify]
proof clamp-pos-gt-zero: (x: Int) -> (x > 0) -> (x < 2) -> clamp-pos x == x
clamp-pos-gt-zero x h1 h2 =
  have eq: x == 1 by omega;
  by simplify

proof all-demo: (x: Int) -> (y: Int) -> (x == 2) -> (y == x + 3) -> y == 5
all-demo x y h1 h2 = by simplify all

main: Int
main = 0
```

- **`by grind`**: Combines congruence closure, linear arithmetic, automatic `forall`/`==>` peeling, and E-matching over universal hypotheses:

<!-- cinch:run exit=0 -->
```cinch
proof grind-forall-inst: (f: Nat -> Nat) ->
  (h: forall (x: Nat). Eq (f x) (x + 1)) ->
  Eq (f 5) 6
grind-forall-inst f h = by grind

main: Int
main = 0
```

- **`by bv_decide`**: Verifies fixed-width machine-integer (`U8`/`U32`/`U64`/`I32`/`I64`) bitwise and wrapping identities via SAT/LRAT proof certificates.

---

## 7. Gradual verification and trust boundaries: `by todo` and `axiom`

Real projects evolve incrementally. Cinch provides two explicit, auditable escape hatches restricted strictly to erased `Prop` positions (neither can fabricate a runtime value):

1. **`by todo "reason"`** defers an unfinished proof while prototyping. It emits a warning, records the obligation in `.manifest.json`, and is rejected under `--deny-todo` or `--jpl`.
2. **`axiom name: Prop`** postulates an erased foundational axiom and records it in the build's trust manifest for auditing:

<!-- cinch:check -->
```cinch
axiom classical-em: (p: Prop) -> p || Not p

main: Int
main = 0
```

---

## 8. Interactive proof inspection (`cinch verify proof-state`)

Inspect live proof goals and active hypotheses at any line from the CLI:

```sh
# Human-readable goal view for every proof site in a file
cinch verify proof-state examples/proofs/math-algebra.cinch

# Filter to a specific line number or emit structured JSON
cinch verify proof-state examples/proofs/math-algebra.cinch --line 49 && \
  cinch verify proof-state examples/proofs/math-algebra.cinch --json
```

When using `cinch lsp`, hovering inside any `by ...` block displays the same live goals, local hypotheses, and fired rewrites directly from `meta/elab-info`.

---

## 9. Rosetta stone: porting from Lean 4 and Verus to Cinch

Use this direct mapping when porting libraries from Lean 4 or Verus:

| Lean 4 | Verus (Rust) | Cinch (Pure ASCII) |
| --- | --- | --- |
| `theorem f (a b : Int) : P := by ...` | `proof fn f(a: int, b: int) ensures P { ... }` | `proof f: (a: Int) -> (b: Int) -> P` / `f a b = by ...` |
| `∀ x : T, P` | `forall\|x: T\| P` | `forall (x: T). P` |
| `∃ x : T, P` | `exists\|x: T\| P` | `exists (x: T). P` |
| `P → Q` | `P ==> Q` | `P ==> Q` |
| `P ↔ Q` | `P <==> Q` | `P <-> Q` |
| `P ∧ Q` / `P ∨ Q` / `¬P` | `P && Q` / `P \|\| Q` / `!P` | `P && Q` / `P \|\| Q` / `Not P` |
| `def IsEven (n : Int) : Prop := ...` | `spec fn is_even(n: int) -> bool` | `prop IsEven (n: Int) = ...` |
| `inductive Even : Nat → Prop` | *(encoded via spec predicates)* | `data Even (n: Nat): Prop \| ...` |
| `axiom em : ∀ p, p ∨ ¬p` | `#[verifier::external_body]` | `axiom em: (p: Prop) -> p \|\| Not p` |
| `have h : P := by t` | `assert(P) by { ... };` | `have h: P by t` / `assert P by t` |
| `calc a = b := by t1; _ = c := by t2` | `calc! { (==) a; == { ... } b; == { ... } c; }` | `calc` (indented steps, no semicolons) |
| `by ring` / `by positivity` / `by norm_num` | `by (nonlinear_arith)` / `by (compute)` | `by ring` / `by positivity` / `by norm_num` |
| `by omega` / `by linarith` / `by nlinarith` | `by (linear_arith)` / `by (nonlinear_arith)` | `by omega` / `by linarith` / `by nlinarith` |
| `by grind` / `by bv_decide` | `by (bit_vector)` | `by grind` / `by bv_decide` |
| `by simp [h]` / `by rw [← h]` | `reveal(...)` / `broadcast use ...` | `by simp [h]` / `by rw [<- h]` |
| `sorry` | `assume(false)` | `by todo "reason"` |
| `@[simp]` | `broadcast proof fn` | `#[simp]` |

### Worked porting walkthrough (Lean 4 -> Cinch)

Lean 4:

```lean
theorem brahmagupta_fibonacci (a b c d : Int) :
    (a^2 + b^2) * (c^2 + d^2) = (a*c - b*d)^2 + (a*d + b*c)^2 := by
  ring
```

Cinch:

<!-- cinch:run exit=0 -->
```cinch
proof brahmagupta-fibonacci: (a: Int) -> (b: Int) -> (c: Int) -> (d: Int) ->
  (a^2 + b^2) * (c^2 + d^2) == (a * c - b * d)^2 + (a * d + b * c)^2
brahmagupta-fibonacci a b c d = by ring

main: Int
main = 0
```

See the complete runnable showcase files in the repository:
- [`examples/proofs/math-algebra.cinch`](../examples/proofs/math-algebra.cinch): polynomial identities, AM-GM, Cauchy-Schwarz, `prop Dvd`, `data ... : Prop`, `axiom`.
- [`examples/proofs/physics-mechanics.cinch`](../examples/proofs/physics-mechanics.cinch): Torricelli kinematics, kinetic/spring energy non-negativity, Koenig's two-body theorem.
- [`examples/proofs/systems-verified-lease.cinch`](../examples/proofs/systems-verified-lease.cinch): verified lease kernel with `assert ... by`, `have ... by`, and refinements.
- [`examples/proofs/verified-mutable-buffer.cinch`](../examples/proofs/verified-mutable-buffer.cinch): proofs across `refSet` mutations, disjoint region framing, and `#[simp]` refinements.

---

## 9a. Carrying proofs through mutations

Mutable cells (`Mut r Nat`) integrate directly with the proof engine:

- **Post-write facts:** `refSet m v` establishes `copyOut m == v` in the post-write epoch and invalidates stale facts about `m`'s region `r`.
- **Read-modify-write:** bind `old = copyOut m` before `refSet m (old + 1)` so facts about `old` combine with `copyOut m == old + 1`.
- **Disjoint region framing:** writing `m2: Mut r2 Nat` preserves every active fact about `m1: Mut r1 Nat`.
- **Soundness:** a later write to the same region invalidates prior facts, and self-referential writes like `refSet m (copyOut m + 1)` never fabricate `copyOut m == copyOut m + 1`.

<!-- cinch:run exit=0 -->
```cinch
advance-cursor: (cursor: Mut r Nat) -> Option (Fin 16)
advance-cursor cursor =
  let old = copyOut cursor
  in if old < 15 then do
       refSet cursor (old + 1)
       Some (Fin (copyOut cursor) (by omega))
     else None

main: Int
main = 0
```

---

## 9b. Bug vs. proof: counterexamples & the gradual ladder

When an arithmetic or logic tactic fails, Cinch evaluates the goal over small concrete inputs:
- If a small assignment breaks the claim, the compiler prints **`counterexample: x = 1, y = 1 falsifies the goal`** so you fix the bug immediately.
- If no small counterexample exists, it reports **`no small counterexample found in N samples`** and suggests stronger tactics (`by ring`, `by nlinarith`, `by positivity`, `by simp`).

While prototyping, you can also use `by fuzz` and `by bounded` to test properties over small domains at compile time (rejected under `--deny-todo` or `#![profile("jpl")]`). Marking a proven lemma `#[simplify]` (`#[simp]`) shares it automatically with both `by simplify` and refinement-type obligations (`{ x: Nat | ... }`), alongside built-in arithmetic, non-negativity, logic, and quantifier rules.

---

## 10. Exercises

1. **Algebra (`ring`)**: Prove the difference-of-cubes identity for all `a, b: Int`:
   `a^3 - b^3 == (a - b) * (a^2 + a * b + b^2)`.
2. **Inequality (`positivity`)**: Prove `0 < (x - y)^2 + 1` for all `x, y: Int`.
3. **Divisibility (`%|` + `use`)**: Prove `5 %| 35`.
4. **Executable assertion (`assert ... by`)**: Write `clamp-above: (x: Nat) -> (y: Nat) -> (h: x <= y) -> Nat` that asserts `0 <= y - x by omega` and returns `y - x`.

<details>
<summary>Answers</summary>

<!-- cinch:run exit=0 -->
```cinch
proof diff-of-cubes: (a: Int) -> (b: Int) ->
  a^3 - b^3 == (a - b) * (a^2 + a * b + b^2)
diff-of-cubes a b = by ring

proof shifted-diff-sq: (x: Int) -> (y: Int) -> 0 < (x - y)^2 + 1
shifted-diff-sq x y = by positivity

proof thirty-five-mult-five: 5 %| 35
thirty-five-mult-five = by
  use 7
  norm_num

clamp-above: (x: Nat) -> (y: Nat) -> (h: x <= y) -> Nat
clamp-above x y h =
  assert 0 <= y - x by omega
  y - x

main: Int
main = 0
```

</details>

Where to go next: [dependent types, proofs, and erasure](../reference/08-dependent-types-and-proofs.md) and the [documentation home](../documentation.md).
