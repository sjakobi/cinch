# Negative testing, property testing, and mutation testing

This document specifies Cinch's unified architecture for **compile-time negative testing**, **automatic vacuity checking**, **choice-stream property testing**, and **compiler-driven mutation testing with domain plugins** across both the Rust seed (`seed/`) and the self-hosted compiler (`compiler/`).

---

## 1. Design principle: one unified stack

Rather than bolting on disconnected tools for unit tests, property tests, algebraic laws, and mutation testing, Cinch composes a single small set of type-checked abstractions:

| Layer | Mechanism | Shared with |
| --- | --- | --- |
| **Compile-time negative tests** | `#[compile_fail(category, "msg")]` | Mirrors runtime `#[should_fail("msg")]` in `Cinch.TestRunner` |
| **Automatic vacuity checks** | Built into `by bv_decide` | Zero user boilerplate |
| **Generation, shrinking & laws** | `Data.Finite`, `Effect.Test.Property` (`Gen`, `Sample`, `MutateValue`), `signature ... law` | Drives property tests, `prop-check-machine`, algebraic law checks, and ADT value mutation |
| **Code mutation & plugins** | `cinch mutate`, `#[check_mutations]`, `#[skip_mutations]`, pure-Cinch `#[mutator]` plugins | Generates checked typed-Core candidates, validates their source projections, and filters only genuinely proved equivalents |

Writing a `Finite` / `Sample` / `MutateValue` instance or an algebraic `law` for a user-defined ADT once simultaneously powers randomized property testing with integrated shrinking, exhaustive exploration with `effect/test/explore`, law verification, and domain-specific mutation testing.

---

## 2. Compile-time negative testing: `#[compile_fail(...)]`

Cinch already supports runtime negative tests via `#[should_fail]` and `#[should_fail("msg")]`. Compile-time negative tests follow the exact same ergonomics:

```cinch
#[compile_fail(proof, "disproved")]
proof stale-epoch-allowed :: (p :: U8) -> Eq (kernel/ok (kernel/txn-step p 1 0 txn-evt-commit)) 1
proof stale-epoch-allowed p = by bv_decide

#[compile_fail(refinement)]
bad-backoff :: Nat -> refined (r > 0) Nat
bad-backoff _ = 0

#[compile_fail(type)]
bad-add :: Int -> String -> Int
bad-add x s = x + s
```

### Surface forms
- `#[compile_fail]` — expects any compile-time failure on the annotated declaration.
- `#[compile_fail("substring")]` — expects a compile-time failure whose diagnostic contains `"substring"`.
- `#[compile_fail(category)]` — expects a failure in the named category.
- `#[compile_fail(category, "substring")]` — expects both the category and the message substring to match.

### Closed error categories
Categories are validated language-level identifiers (never internal compiler phase/struct names):

| Category | Matches |
| --- | --- |
| `type` | Type mismatch, unification failure, arity error, unresolved/ill-typed expression, missing instance |
| `effect` | Unhandled effect, effect-row mismatch, forbidden capability |
| `ownership` | Linearity (`%1`), affine (`%aff`), borrow/region escape, use-after-move |
| `refinement` | Unsatisfied refinement predicate, bounds/index proof failure |
| `proof` | Failed or disproved `proof` / `by bv_decide` / tactic / vacuous proof hypothesis |
| `law` | Violated `signature` `law` obligation |
| `no_alloc` | Violation of `#[no-alloc]` / `#[alloc ...]` budgets |
| `jpl` | Violation of `#[profile "jpl"]` / safety assertions (`#[recursion ...]`, `#[max-lines ...]`, `#[max-complexity ...]`, `#[no-raw-ptr]`, etc.) |

### Checking semantics
1. **Placement:** Allowed on top-level functions (with or without signature), `proof` and `instance` declarations.
2. **Isolated checking:** Each `#[compile_fail]` declaration is checked in isolation against the module's valid declarations.
3. **Pass condition:** Checking produces at least one error matching the requested category (if given) and message substring (if given). When satisfied, the expected diagnostic is suppressed and the declaration is erased from exported interfaces and code generation.
4. **Fail condition:** If the declaration compiles cleanly, or fails only in a different category or without the expected substring, compilation fails with a clear diagnostic explaining the mismatch. Matching on category prevents false-positive negative tests that only failed because of an unrelated syntax or name typo.

---

## 3. Automatic vacuity checking

A formal property that holds only because its preconditions are impossible is worse than no proof at all. `by bv_decide` checks for vacuity automatically:

Whenever a `by bv_decide` goal has hypotheses (`P -> Q`) and its conclusion `Q` is not literally `False` (i.e. it is not an intentional refutation/absurdity proof):
- After proving `P -> Q`, the solver verifies that `P` is satisfiable (equivalently, that `Not P` is **disproved** with a witness).
- If `P` is unsatisfiable (`Not P` is valid), the proof is rejected with a `proof`-category diagnostic (`vacuous proof hypothesis: preconditions are unsatisfiable`).

---

## 4. Property testing (`Effect.Test.Property`), `Sample`, `MutateValue`, and algebraic laws

The choice-stream property testing library is `Effect.Test.Property`:

- **Core engine:** `Gen a` over discrete choice streams (`ChoiceSource`), `PropSeed`, `PropConfig`, `PropFailure`, `prop-check`, `prop-check-with`, `StepAction s`, `MachineFailure s`, `prop-check-machine`, `prop-check-machine-with` — preserving integrated choice-stream shrinking with zero manual shrinkers.
- **Type-directed generation (`Sample`):**
  ```cinch
  signature Sample a where
    sample :: Gen a
  ```
  Supplied for standard scalars, `Option`, `List`, pairs, and bridged from `Data.Finite` via `gen-finite`. (Kept distinct from legacy `Effect.Test.Quick.Arbitrary` which uses stateless PCG without integrated shrinking.)
- **Type-directed value perturbation (`MutateValue`):**
  ```cinch
  signature MutateValue a where
    perturb :: a -> List a
  ```
  Produces domain-specific boundary, off-by-one, sign-flipped, or sibling-constructor variants for any type `a` (with `perturb-finite` deriving all sibling inhabitants from `Data.Finite`). Shared by both mutation-guided property testing and compiler code mutation.
- **Algebraic laws (`Algebra.Commutative`, `Algebra.Semigroup`, `Algebra.Monoid`, `Effect.Test.Property`):**
  - `signature Commutative a` declares `law comm :: using (s :: Semigroup a) => (x :: a) -> (y :: a) -> Eq (x <> y) (y <> x)`.
  - `signature Idempotent a` declares `law idempotent :: using (s :: Semigroup a) => (x :: a) -> Eq (x <> x) x`.
  - Ready-made property helpers (`prop-check-assoc`, `prop-check-comm`, `prop-check-idempotent`, `prop-check-roundtrip`) test user-defined ADTs with integrated shrinking in one line.

---

## 5. Compiler-driven mutation testing & language-level `#[mutator]` plugins

Mutation testing in Cinch is automatic: developers do not maintain throwaway mutated copies of functions. Candidates originate in checked Core, with inferred types, defining global identities, lexical local identities, and source locations. Native Cinch plugins transform this typed representation. The compiler validates each returned candidate and its source projection before re-elaboration, verification, or schemata emission; the source projection is not the mutation engine.

### 5.1 Attributes (language-level identifiers, never string names)

- **`#[check_mutations]`** — opts a critical function (such as a single-source-of-truth protocol kernel) into compile-time static mutation verification.
- **`#[check_mutations(mutators = [ident1, ident2, ...])]`** — specifies explicit mutator identifiers resolved through Cinch's normal module scope (typos are compile errors; mutators compose cleanly across packages).
- **`#[skip_mutations]`** — opts a function out of automatic mutation (analogous to `#[mutants::skip]`, e.g., for logging, debug formatting, or FFI glue).
- **`#[mutator]`** — marks a pure Cinch function as a domain-specific mutator plugin, identified directly by its own function name (no `name = "..."` string!).

```cinch
module Algebra.Mutators where
  import Data.List
  import Effect.Test.Mutate
  import Effect.Test.Mutate as Laws
  export swap-unless-proved

  #[mutator]
  swap-unless-proved :: mutate/Ctx -> CoreExpr -> List Mutant
  swap-unless-proved ctx expression = case expression of
    CCall ty fn [a, b] ->
      if ctx-has-law ctx Laws.commutative-law expression then []
      else [mutant "swap checked operands" (CCall ty fn [b, a])]
    _ -> []
```

```cinch
module Counter where
  import Data.Machine
  import Algebra.Mutators as Domain

  #[check_mutations(mutators = [Domain.swap-unless-proved])]
  bump :: U8 -> U8
  bump n = wrapping-add-u8 n 1
```

`CoreExpr` exposes checked locals, globals, integer and Boolean values,
applications, and conditionals. Every exposed expression carries its checked
result type. `CoreType` preserves nominal type identities and arguments,
function domains/effect rows/results, tuples, and type variables. Other checked
types and expressions retain validated opaque handles; inventing a handle or
capturing a local from another scope is an error, not a new unchecked term.

`CoreSymbol` is abstract. A plugin cannot manufacture an operator or constructor
by spelling its source name. `core-value expression` quotes the expression's
checked Core without evaluating it. For example, `core-value wrapping-add-u8`
retains that function's defining identity, even when imported through an alias.
A different module's identically spelled function is a different symbol.
The operand must be closed, and the intrinsic must be directly applied.
Non-closed operands and unsupported runtime-dependent reflection are explicit
errors; quoting does not capture plugin-local runtime values.

`mutate/values decode encode` bridges a domain's existing `MutateValue a`
instance to a plugin. `decode :: CoreExpr -> Option a` recognizes that domain's
checked expressions; `encode :: a -> CoreExpr` constructs checked candidates.
For a finite enumeration, the encoder can return `core-value Red` or
`core-value Blue`, preserving the actual constructor and nominal carrier.
The same `perturb` implementation drives `prop-check-perturbed` and retains
choice-stream shrinking. `perturb-finite` supplies sibling values and
`gen-finite` supplies generation; there is no second mutation-only generator.

### 5.2 Built-in mutation operators and domain adapters

The default selector resolves the ordinary exported `default-mutators` native
Cinch function. It composes operand swapping, reassociation, repeated
application, type-compatible comparison alternatives, and Boolean branch
mutations. Explicit plugins use the same evaluator and checked candidate path.
`mutate/Ctx` supplies resolved comparison alternatives rather than asking plugins
to guess primitive names or manufacture string-based references.

Algebraic references are ordinary `LawId` values: `commutative-law`,
`semigroup-assoc-law`, and `idempotent-law`. They denote the defining
`Commutative.comm`, `Semigroup.assoc`, and `Idempotent.idempotent` obligations,
and can be imported or aliased normally. `ctx-has-law ctx law expression`
requires evidence for that expression's actual checked carrier and selected
operator. A law for another nominal type, another dictionary method, or a
same-spelled class does not apply.

Only a genuine universal proof or complete enumeration of the actual finite
carrier and the entire law input product can supply `VerifiedLaw` evidence.
The checked equation must establish the transformation being filtered;
proving a reflexive equation named `comm` is not a proof of commutativity.
Depth-limited constructor samples, successful generated trials, a declared
marker instance, unsupported reasoning, and exhausted budgets are not proofs.
In particular, bounded samples of an unbounded ADT never certify equivalence.
Those types still receive generative law tests and shrinking when `Sample`
is available, but their mutants remain visible without universal evidence.

### 5.3 Equivalent-mutant filtering via `bv_decide`
Before reporting a surviving static mutant on a pure bit-vector-decidable function, Cinch independently asks the real `bv_decide` checker whether `∀ args. original(args) == mutant(args)` is valid. Only a discharged equality classifies that candidate as **`equivalent`**. A proof-search timeout, unsupported fragment, ill-typed candidate, or plugin evaluator failure is never converted into an equivalence proof or a killed mutant. Plugin evaluation and complete finite enumeration use deterministic compile-time budgets and preserve the originating source location in diagnostics.

### 5.4 CLI & Execution modes

```bash
cinch mutate --verify <file.cinch> [--fn <name>] [--mutators <M.f,...>] [--json]
cinch mutate --tests  <file.cinch> [--fn <name>] [--mutators <M.f,...>] [--json]
cinch mutate          <file.cinch> [--fn <name>] [--mutators <M.f,...>] [--json]
```

- **`--verify` (static formal mutation):** Re-elaborates each generated candidate and re-runs proofs and refinement checks. Unsupported checker paths and ill-typed candidates are errors, never evidence of a killed mutant.
- **`--tests` (runtime mutant schemata):** Compiles one binary containing the mutation sites gated behind `CINCH_MUTANT_ID`, then executes its baseline and mutants. Each process is bounded by a five-second deadline (`CINCH_MUTANT_TIMEOUT_SECONDS` overrides it with a positive second count). A timeout is reported separately and makes the gate fail; a process-launch error is not a killed mutant.
- **Default (`cinch mutate`):** Runs static verification first, then executes the remaining non-equivalent mutants.

---

## 6. Parity contract

Every syntax form, attribute, category, vacuity check, Core mutation operator, `#[mutator]` plugin API, and `cinch mutate` CLI subcommand must be implemented in **both** `seed/` and `compiler/`, reach a verified Stage 2/Stage 3 bootstrap fixed point (`tooling/bootstrap.sh check`), and pass identical integration test suites on both the Rust seed and Stage 3 (`cinch-stage-targets --stage 3`).
