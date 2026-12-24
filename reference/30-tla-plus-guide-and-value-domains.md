# Guide for TLA+ users and checkable value domains

Standalone model checkers catch subtle concurrency bugs, but specifications in a separate language drift out of sync with production code. Cinch avoids that drift by checking `machine` declarations, along with `#[invariant]`, `#[liveness]`, and `#[refines]` properties, directly over the same `data` types and pure transition functions your program runs.

This chapter has two parts:

1. **A guide for TLA+ users** mapping TLA+, TLC, TLAPS, and Apalache concepts to Cinch's `machine` model checker, highlighting what works identically and where TLA+ reaches further.
2. **A complete reference on checkable value domains** detailing which state types, action parameters, return shapes, and reductions the compile-time model checker accepts or rejects.

For a beginner introduction to state machines in Cinch, see [Learn Chapter 23](../learn/23-state-machines-and-model-checking.md). For composing larger models and using CLI, REPL, and editor debugging tools, see [Learn Chapter 24](../learn/24-composing-state-machines.md). For syntax and manifest schemas, see [Chapter 17](17-upgrades-and-temporal-contracts.md).

# Part I: Cinch for TLA+ users

If you already model protocols in TLA+, you can map most TLC concepts directly onto Cinch types and `machine` declarations.

## Rosetta Stone: TLA+ to Cinch

| TLA+ / TLC | Cinch | Notes |
| --- | --- | --- |
| `VARIABLES x, y` | `data State = { x: ..., y: ... }` | Ordinary typed Cinch record shared by both the model and runtime code. |
| `TypeOK` invariant | `State` fields and refinements (`Fin n`, `InRange lo hi Nat`) | Enforced statically by the typechecker rather than re-asserted as an invariant. |
| `Init == ...` | `init = State { ... }` | Single initial state expression evaluated at check time. |
| `Next == A \/ B` | `actions = [a, b]` | Each action is a pure Cinch function returning `State`, `Option State`, or `List State`. |
| Guard `x > 0 /\ x' = x - 1` | `if s.x > 0 then Some (State { ..s, x = s.x - 1 }) else None` | `None` (or `Nil` for `List State`) means disabled. |
| `\E n \in Nodes : Act(n)` | `act: Node -> State -> Option State` | Prefix parameters before `State` enumerate automatically from their finite Cinch types. |
| `\E a \in Nodes, b \in Nodes : Transfer(a, b)` | `transfer: Node -> Node -> State -> Option State` (or `(Node, Node)`) | Multi-parameter actions enumerate the Cartesian product (up to 1,024 tuples per state). |
| Non-deterministic choice `\E v \in {1, 2} : ...` | Return `List State` (`[s1, s2]`) or take `InRange 1 2 Nat` | Returning `List State` models arbitrary finite branching from one action. |
| `INVARIANT P` (`[]P`) | `#[invariant] p s = P s` inside the `machine`, or `#[invariant(M)] p: S -> Bool` beside it | Checked via exhaustive BFS; fails with a shortest path and per-step field diffs. |
| Deadlock checking (TLC default) | `#[deadlock-free] deadlock-free s = True` inside the `machine` | Explicit safety property; fails with a shortest trace to a state with zero enabled actions. |
| `<>Q` | `#[liveness] q s = Q s` inside the `machine`, or `#[liveness(M)] q: S -> Bool` beside it | Checked via Tarjan SCC and Emerson-Lei fair-cycle search. |
| `P ~> Q` | `#[liveness(to = (\s -> Q s))] pq s = P s` | Reports a shortest prefix to a `P`-state plus a fair cycle avoiding `Q`. |
| `[]<>Q` | `#[recurrence] q s = Q s` inside the `machine` | Checks that no fair cycle permanently avoids `Q`. |
| Stability (`[](P => []P)`) | `#[stable] p s = P s` inside the `machine` | Checks that no reachable transition turns `P` from `True` to `False`. |
| `WF_vars(Act)` | `fair = [act]` | Placed on the `machine` (applies to all liveness properties) or per property. |
| `SF_vars(Act)` | `strong_fair = [act]` | Discards cycles where `act` is enabled in at least one state of the cycle without firing. |
| `ASSUME` / state constraint | `assume = \s -> Env s` | Restricts checked reachable states and fair cycles to states where `Env` holds; recorded in manifests. |
| `SYMMETRY Permutations(Nodes)` | `symmetry = [Node]` | Typechecked: rejected if `Ord Node` or `Finite Node` is in scope. |
| `Refinement` (`INSTANCE Spec WITH ...`) | `#[refines(Abstract)] view: Concrete -> Abstract` inside the concrete `machine` | Checks `view cInit == aInit` and stuttering simulation on every concrete edge. |
| Stuttering-livelock ranking function | `#[measure(rankFn)]` beside that `#[refines]` | Checks `rank c2 < rank c1` on every stuttering step (`view c1 == view c2`). |
| TLC `-maxSetSize` / depth limit | `max_states = 4096` (default `4096`) | Flags exploration as `capped` when exceeded rather than claiming exhaustive coverage. |
| TLC state-graph dump (`-dump dot`) | `cinch model dot file.cinch Machine -o out.dot` | Also available interactively via `:dot Machine` in `cinch repl`. |

### Side-by-side example: mutual exclusion with symmetry

In TLA+, a two-node lock model declares a constant set `Nodes`, an untyped `owner` variable, a `TypeOK` invariant, a `SYMMETRY` set in the `.cfg` file, and a `Spec` with `WF_vars(Release)`.

In Cinch, the `Node` enum, `LockState` record, `acquire`/`release` transitions, `machine`, and checked properties all live together as ordinary executable code:

<!-- cinch:run exit=0 -->
```cinch
data Node | N0 | N1

data LockState = {
  owner: Option Node,
  completed: Nat,
}

acquire: Node -> LockState -> Option LockState
acquire n s = case s.owner of
  None ->
    if s.completed < 2
    then Some (LockState { ..s, owner = Some n })
    else None
  Some _ -> None

release: LockState -> Option LockState
release s = case s.owner of
  Some _ -> Some (LockState { ..s, owner = None, completed = s.completed + 1 })
  None -> None

machine Mutex
  state = LockState
  init = LockState { owner = None, completed = 0 }
  actions = [acquire, release]
  fair = [release]
  symmetry = [Node]

  #[invariant]
  bounded-done: LockState -> Bool
  bounded-done s = s.completed <= 2

  #[liveness(to = (\s -> case s.owner of { None -> True; Some _ -> False }))]
  always-released: LockState -> Bool
  always-released s = case s.owner of
    Some _ -> True
    None -> False

main: Int
main = 0
```

The properties sit inside the block, so they name no machine. Written beside the block instead, the same two properties carry the machine name (`#[invariant(Mutex)]`, `#[liveness(Mutex, to = ...)]`); section 5 documents both forms.

## What is the same as TLA+ / TLC

- **Explicit-state BFS over finite graphs:** Like TLC, Cinch explores reachable states breadth-first from `init`, so every `#[invariant]` and `deadlock_free` counterexample is guaranteed to be a **shortest** path from `init`.
- **Tarjan SCC and Emerson-Lei liveness checking:** Liveness properties (`eventually`, `~>`, `[]<>` via `#[recurrence]`) detect accepting cycles under weak fairness (`fair`) and strong fairness (`strong_fair`) and print a concrete **lasso trace** (a prefix from `init` into a repeating fair cycle).
- **Stuttering invariance by construction:** TLA+ forbids a bare prime-only temporal next operator so refinements can introduce internal steps. Cinch enforces the same rule: writing `next` in a public machine property triggers a check-time error (`stuttering-invariant`).
- **Stuttering refinement (`#[refines]`):** Just as TLA+ proves `Concrete => Spec` under a refinement mapping, `#[refines]` checks that initial states match under `view` and that every concrete step either stutters (`view c1 == view c2`) or matches an edge in the target machine.
- **Symmetry reduction:** Both TLC and Cinch canonicalize states modulo permutations of symmetric actor sets to shrink the explored state graph.

## What is different (and what Cinch adds)

1. **Zero model-code drift:** A TLA+ spec lives in `.tla` and `.cfg` files separate from your implementation. In Cinch, the `data` types, refinements, and transition functions checked by `machine` are the exact declarations compiled into your binary.
2. **Types replace `TypeOK` and set-comprehension boilerplate:** Instead of untyped variables paired with `TypeOK`, `InRange 0 3 Nat`, `Fin 4`, `Option Node`, and tuples encode finite domains directly in function signatures.
3. **Typechecked symmetry soundness:** TLC trusts the author not to break symmetry (for example, by ordering model values with `<`). Cinch rejects `symmetry = [Node]` at check time if an `Ord Node` or `Finite Node` instance is in scope.
4. **Automatic static Partial Order Reduction (POR):** Cinch analyzes each action's record field reads and writes statically, identifies commuting action pairs with disjoint footprints, and reports them in manifests and `cinch model inspect`.
5. **Built-in stuttering livelock checking (`measure`):** Adding `measure = rankFn` to `#[refines]` verifies that every silent stuttering step strictly decreases a `Nat` measure, ruling out infinite internal loops without extra auxiliary formulas.
6. **Assume-guarantee environment constraints (`assume`):** Machine properties accept `assume = \s -> Env s` predicates that restrict checking to environment-valid reachable states and record those assumptions in manifests and `cinch model inspect`.
7. **Runtime-backed concurrency fairness (`MVar` vs `STM`):** Cinch links temporal liveness directly to runtime primitives: `effect/concurrent/mvar` uses strict FIFO ticketed locks and waiter queues so `fair_handoff` discharges automatically, while optimistic `effect/stm` refuses unassumed fairness claims.
8. **Built-in CLI, REPL, and editor tooling:** `cinch model inspect`, REPL commands like `:explore` and `:trace`, relational `meta` tables (`meta/machines`), and live editor CodeLens verdicts (`✓ 1,428 states ... [inspect]`) work out of the box even while a property is failing, annotating counterexamples with per-field diffs (`(changed: field: old -> new)`).

## What is missing compared to TLA+ / TLC / TLAPS / Apalache

Cinch's model checker runs inside your compiler's normal check loop rather than replacing external theorem provers. Account for these limits when planning verification:

| Capability in TLA+ ecosystem | Status in Cinch today | Practical workaround |
| --- | --- | --- |
| **Unbounded symbolic checking (Apalache / SMT) or deductive proofs (TLAPS)** | Not implemented. Checking runs bounded explicit-state BFS up to `max_states` (default `4096`). | Check small finite instantiations (`Fin 3`, `symmetry = [Node]`) and pair with Cinch's refinement and dependent types for unbounded invariants. |
| **Arbitrary nested LTL / TLA formulas** (`[](P => <>(Q /\ []R))`, `Until`, prophecy variables) | Not implemented. Properties support the six top-level forms (`#[invariant]`, `#[deadlock-free]`, `#[stable]`, `#[liveness]` (`eventually` and `~>`), `#[recurrence]` (`[]<>`)) plus `assume`. | Factor temporal phases into explicit state fields or decompose with a `#[refines]` specification machine. |
| **Built-in `Set`, `SUBSET` (powerset), `[S -> T]` function spaces, and `CHOOSE`** | Not built into the model checker. | Represent finite sets and maps as small records, tuples, `Option` fields, or canonicalized `List` values. |
| **Per-instance fairness (`\A n \in Nodes : WF_v(Act(n))`)** | `fair = [act]` applies at the action-name level rather than per enumerated argument value. | Split per-actor actions (such as `step-a` and `step-b`) or track round-robin turn state explicitly when actors need independent fairness. |
| **Multi-core disk-backed state stores (millions of states)** | Single-threaded in-memory BFS inside the compiler check pass. | Keep checked models compact with `symmetry`, product decomposition, `assume`, and `#[refines]` layers. |
| **Simulation / random-walk mode (`tlc -simulate`) & PlusCal imperative syntax** | Pure stdlib library (`effect/test/property`, `prop-check-machine`) runs at native LLVM speed with integrated trace shrinking over the exact same pure action functions. | Use `machine` for exhaustive small-scope checking and `effect/test/property` for large-state randomized simulation. |
| **Automatic extraction of `machine` from arbitrary `spawn`/`IO` code** | Not implemented. | Isolate pure protocol transitions as `machine` actions and call those exact functions from concurrent runtime loops. |

---

# Part II: What values and expressions machines can and cannot check

Because the model checker evaluates `init`, actions, `view`, `measure`, and property predicates at compile time and hashes each visited state into a graph, every value in a `machine` sits in one of three positions: **state fields**, **action parameters**, or **action and predicate bodies**.

## 1. State types (`state = StateType`)

Every value reachable inside `StateType` must be **inspectable and structurally hashable data** so the checker can detect revisited states accurately.

| Category | Checkable in `state`? | Examples |
| --- | --- | --- |
| Arbitrary-precision integers | **Yes** | `Nat`, `Int` |
| Fixed-width machine scalars | **Yes** | `I8`, `I16`, `I32`, `I64`, `U8`, `U16`, `U32`, `U64`, `Isize`, `Usize`, `Char` |
| Booleans, unit, text, symbols, bytes | **Yes** | `Bool`, `Unit`, `String`, `Symbol`, `Bytes` |
| Records and tuples | **Yes** (recursively) | `data State = { ... }`, `(Nat, Bool)` |
| Algebraic `data` types | **Yes** (recursively) | Nullary enums, payload constructors, `Option a`, `Result e a`, `List a`, trees |
| Refined value types | **Yes** | `InRange 0 10 Nat`, `Fin 4`, `NonZero Int`, `{ n: Nat \| n < 8 }` |
| Functions and closures (`a -> b`) | **No**, rejected | Storing a callback `Int -> Int` in `State` fails with `not inspectable/hashable data` |
| Lazy thunks and `codata` streams | **No**, rejected | `[e] a`, `Later k a`, and `codata` values cannot be hashed as finite state |
| Mutable references and borrows | **No**, rejected | `Mut r a`, `Ref r a` |
| Concurrency and scope handles | **No**, rejected | `MVar a`, `TVar a`, `Task s x a`, `Scope r s` |
| Foreign opaque pointers | **No**, rejected | `RawPtr t` |

Storing a function or closure inside a `machine` state fails immediately at check time:

<!-- cinch:reject contains="not inspectable/hashable data" -->
```cinch
data BadState = {
  handler: Nat -> Nat,
}

noop: BadState -> BadState
noop s = s

machine BadMachine
  state = BadState
  init = BadState { handler = \x -> x }
  actions = [noop]

main: Int
main = 0
```

## 2. Action parameter domains (`P1 -> ... -> Pk -> State -> ...`)

Every action listed in `actions` takes `StateType` as its **last** parameter and may accept zero or more prefix parameters before it. At each state, the checker enumerates every prefix parameter's finite domain and forms their Cartesian product (up to **1,024 parameter tuples per action per state**, with individual domains capped at **256 values**).

| Parameter type | Enumerable? | Values enumerated |
| --- | --- | --- |
| `Bool` | **Yes** (2 values) | `False`, `True` |
| `Unit` | **Yes** (1 value) | `()` |
| Nullary `data` enum | **Yes** (all constructors) | Every constructor in declaration order (`N0`, `N1`, `N2`) |
| `Fin n` (static literal `n <= 256`) | **Yes** (`n` values) | `0, 1, ..., n - 1` |
| `InRange lo hi Nat` (or bounded scalar refinement with `hi - lo <= 256`) | **Yes** (`hi - lo + 1` values) | `lo, lo + 1, ..., hi` |
| `Option T` where `T` is enumerable (`1 + |T| <= 256`) | **Yes** | `None`, followed by `Some v` for every `v` in `T` |
| Tuple `(A, B)` or `(A, B, ...)` of enumerable types (product `<= 256`) | **Yes** | All combinations `(a, b, ...)` in lexicographic order |
| User record or payload ADT implementing `data/finite/Finite` (`<= 256`) | **Yes** | Evaluates `enumerate (): List P` at check time |
| Multiple prefix params `P1 -> P2 -> ... -> State -> ...` | **Yes** (product `<= 1024`) | Cartesian product of each parameter's domain |
| Bare `Nat`, `Int`, `U64`, `I64`, `Char` | **No**, rejected | Unbounded or too large; refine with `InRange lo hi Nat` or `Fin n` |
| `String`, `Bytes`, `Symbol` | **No**, rejected | Infinite domain; replace with a finite enum or a custom `Finite` wrapper |
| `List a`, `Map k v` | **No**, rejected | Unbounded length; replace with a fixed tuple, `Finite` wrapper, or simulate with `effect/test/property` |
| Payload-carrying or recursive `data` without `Finite` | **No**, rejected | Implement `data/finite/Finite` or pass components as separate parameters |
| `Fin n` with non-constant `n`, or range size `> 256` | **No**, rejected | Keep per-parameter domains small and static |
| Functions (`a -> b`) | **No**, rejected | Higher-order action parameters are not enumerated |

Here is a valid action combining multiple prefix parameters (an enum `Node`, an `Option Node`, and a tuple `(Bool, InRange 1 2 Nat)`), checked cleanly:

<!-- cinch:run exit=0 -->
```cinch
data Node | A | B

data Net = {
  delivered: Nat,
  last-from: Option Node,
  priority: Bool,
}

route: Node -> Option Node -> (Bool, InRange 1 2 Nat) -> Net -> Option Net
route src maybe-dst opts s = case opts of
  (hi, weight) -> case maybe-dst of
    None -> None
    Some dst ->
      if s.delivered + weight <= 3
      then Some (Net { delivered = s.delivered + weight, last-from = Some src, priority = hi })
      else None

machine Router
  state = Net
  init = Net { delivered = 0, last-from = None, priority = False }
  actions = [route]

#[invariant(Router)]
cap-delivered: Net -> Bool
cap-delivered s = s.delivered <= 3

main: Int
main = 0
```

### Extensible domains with `data/finite`

When an action takes a payload-carrying algebraic data type or a user record (such as protocol messages), implement `Finite` from `data/finite` (`enumerate: Unit -> List a`) using `finite/map`, `finite/product`, and `finite/sum`:

<!-- cinch:run exit=0 -->
```cinch
import data/finite

data Client | C0 | C1

data Msg
  | Req Client Nat
  | Ack Client

instance Finite Client
  enumerate _ = [C0, C1]

instance Finite Msg
  enumerate _ =
    finite/sum [
      finite/product (\c -> \w -> Req c w) (enumerate ()) [1, 2],
      finite/map Ack (enumerate ())
    ]

data Broker = {
  load: Nat,
}

dispatch: Msg -> Broker -> Option Broker
dispatch msg s = case msg of
  Req _ w ->
    if s.load + w <= 3
    then Some (Broker { load = s.load + w })
    else None
  Ack _ ->
    let l = s.load in
    if l > 0 then Some (Broker { load = l - 1 }) else None

machine BrokerMachine
  state = Broker
  init = Broker { load = 0 }
  actions = [dispatch]

#[invariant(BrokerMachine)]
bounded-load: Broker -> Bool
bounded-load s = s.load <= 3

main: Int
main = 0
```

Passing an unbounded type such as bare `Nat` as an action parameter fails checking explicitly instead of silently guessing a cutoff:

<!-- cinch:reject contains="has no finite enumerable domain" -->
```cinch
data Counter = {
  n: Nat,
}

add-any: Nat -> Counter -> Option Counter
add-any k s = if s.n + k <= 5 then Some (Counter { n = s.n + k }) else None

machine BadCounter
  state = Counter
  init = Counter { n = 0 }
  actions = [add-any]

main: Int
main = 0
```

## 3. Action return shapes and evaluation rules

Every machine action must be **pure** (empty effect row `[]`) so exploration stays deterministic:

| Action return type | Meaning |
| --- | --- |
| `... -> StateType -> StateType` | Always enabled; produces 1 next state. |
| `... -> StateType -> Option StateType` | Guarded; `Some s'` produces 1 transition, `None` disables the action in this state. |
| `... -> StateType -> List StateType` | Non-deterministic; each element of the list becomes an outgoing transition (`Nil` disables the action). |

Effectful actions (`IO`, `STM`, `MVar`, `Async`, `Foreign`, and so on) are rejected:

<!-- cinch:reject contains="must be pure for model checking" -->
```cinch
data S = {
  n: Nat,
}

log-step: S -> [IO r] S
log-step s = s

machine Impure
  state = S
  init = S { n = 0 }
  actions = [log-step]

main: Int
main = 0
```

Additional evaluation boundaries:

- **Compile-time fuel:** Actions, `init`, `view`, `measure`, and property predicates run in the compiler's pure evaluator with a per-call step budget. Non-terminating recursion inside a single action step fails checking with a fuel error rather than hanging the compiler.
- **Pure execution only:** Only pure Cinch functions, pattern matching, arithmetic, records, lists, and pure standard-library helpers execute during exploration; foreign calls and effect handlers are disallowed.

## 4. State caps, symmetry, and POR boundaries

Finite-state exploration stops cleanly when a model grows too large or violates an optimization assumption:

- **`max_states` (default `4096`):** Exploration stops inserting new states once `max_states` distinct canonical states are reached, flagging the machine as **capped** (`[CAPPED]` in `cinch model inspect` and `:machines`, `"capped": true` in `--json` and manifests). Treat a capped exploration as bounded bug-finding rather than exhaustive verification: tighten state bounds, add `symmetry`, or raise `max_states`.
- **Symmetry reduction (`symmetry = [T1, ...]`):**
  - Works on nullary `data` enums (`data Node | N0 | N1 | N2`) and single-field nominal wrappers (`data JobId | JobId Nat`).
  - **Requires no `Ord T` or `Finite T` instance in scope.** Having either `Ord T` or `Finite T` exposes a deterministic element order, breaks permutation invariance, and fails checking with `unsound symmetry reduction`.
  - Canonicalizes every visited state by first appearance, merging symmetric states during BFS.
- **Static field-footprint POR:**
  - Automatically analyzes each action body to determine which fields of the state record are read and which are written.
  - Proves two actions independent whenever `writes(A)` is disjoint from `reads(B) ∪ writes(B)` and `writes(B)` is disjoint from `reads(A) ∪ writes(A)`.
  - Passing the whole state `s` opaquely to an un-inlined helper conservatively marks that action's footprint as opaque (staying sound by stopping independence claims for that action).

---

## 5. Properties inside a `machine` block, or beside it

Every temporal contract has two spellings of the same thing. Written **inside** the `machine` block, the block supplies the machine and the attribute carries only its own clauses. Written **beside** the block, the attribute names the machine as its first argument:

| Inside the block | Beside the block |
| --- | --- |
| `#[invariant] p: S -> Bool` | `#[invariant(M)] p: S -> Bool` |
| `#[deadlock-free] p: S -> Bool` | `#[deadlock-free(M)] p: S -> Bool` |
| `#[stable] p: S -> Bool` | `#[stable(M)] p: S -> Bool` |
| `#[liveness] p: S -> Bool` (or `to = Q`, `assume = A`, `fair = [...]`) | `#[liveness(M, ...)] p: S -> Bool` |
| `#[recurrence] p: S -> Bool` (or `assume = A`, `fair = [...]`) | `#[recurrence(M, ...)] p: S -> Bool` |
| `#[refines(Abstract)] view: Concrete -> Abstract` (+ `#[measure(rank)]`) | the same attributes, with the concrete machine inferred from the view's domain |

The two spellings are one definition: the in-block form is hoisted beside the machine with the machine filled in, so the same checker runs, the same interface and manifest facts are recorded, and the same counterexamples print. A property written inside a block that names the enclosing machine again is an error naming it, and so is a definition inside a block that carries no temporal attribute at all.

### A property inside its machine

<!-- cinch:run exit=0 -->
```cinch
data Limiter = { in_flight: Nat }

acquire: Limiter -> Option Limiter
acquire s =
  if s.in_flight < 1
  then Some (Limiter { in_flight = s.in_flight + 1 })
  else None

release: Limiter -> Option Limiter
release s =
  let n = s.in_flight
  in if n > 0
     then Some (Limiter { in_flight = n - 1 })
     else None

machine LiveLimiter
  state = Limiter
  init = Limiter { in_flight = 0 }
  actions = [acquire, release]
  fair = [release]

  #[invariant]
  bounded: Limiter -> Bool
  bounded s = s.in_flight <= 1

  #[deadlock-free]
  never-stuck: Limiter -> Bool
  never-stuck _ = True

  #[recurrence]
  idle-recurs: Limiter -> Bool
  idle-recurs s = s.in_flight == 0

main: Int
main = 0
```

`bounded`, `never-stuck`, and `idle-recurs` are ordinary typed functions over `Limiter`, so they typecheck, hover, and go to definition like any other value. `cinch model inspect` lists them under the machine's contracts:

```text
machine b3.LiveLimiter (state :: b3.Limiter)
  contracts:
    - [PASS] Invariant bounded (always (bounded))
    - [PASS] DeadlockFree never-stuck (deadlock_free (never-stuck))
    - [PASS] Recurrence idle-recurs (recur (idle-recurs))
```

### The same property beside its machine

<!-- cinch:run exit=0 -->
```cinch
data Limiter = { in_flight: Nat }

acquire: Limiter -> Option Limiter
acquire s =
  if s.in_flight < 1
  then Some (Limiter { in_flight = s.in_flight + 1 })
  else None

release: Limiter -> Option Limiter
release s =
  let n = s.in_flight
  in if n > 0
     then Some (Limiter { in_flight = n - 1 })
     else None

machine LiveLimiter
  state = Limiter
  init = Limiter { in_flight = 0 }
  actions = [acquire, release]
  fair = [release]

#[invariant(LiveLimiter)]
bounded: Limiter -> Bool
bounded s = s.in_flight <= 1

#[deadlock-free(LiveLimiter)]
never-stuck: Limiter -> Bool
never-stuck _ = True

#[recurrence(LiveLimiter)]
idle-recurs: Limiter -> Bool
idle-recurs s = s.in_flight == 0

main: Int
main = 0
```

Both programs produce the same three contracts, the same `meta/machine-contracts` rows, and the same `iface_hash` for the definitions (which is why the two spellings are interchangeable rather than two features).

### Refinement inside the concrete machine

`#[refines]` is the one attribute whose argument is not the machine it attaches to: it names the **abstract** machine, and the concrete system is the one the view is written in.

<!-- cinch:run exit=0 -->
```cinch
data OrderSpecState = { paid: Bool }

spec-pay: OrderSpecState -> Option OrderSpecState
spec-pay s = if not s.paid then Some (OrderSpecState { paid = True }) else None

data CheckoutState = { phase: Nat }

authorize: CheckoutState -> Option CheckoutState
authorize s = if s.phase == 0 then Some (CheckoutState { phase = 1 }) else None

capture: CheckoutState -> Option CheckoutState
capture s = if s.phase == 1 then Some (CheckoutState { phase = 2 }) else None

settle: CheckoutState -> Option CheckoutState
settle s = if s.phase == 2 then Some (CheckoutState { phase = 3 }) else None

project: CheckoutState -> OrderSpecState
project s = OrderSpecState { paid = s.phase == 3 }

steps-left: CheckoutState -> Nat
steps-left s =
  if s.phase == 0 then 3
  else (if s.phase == 1 then 2
  else (if s.phase == 2 then 1 else 0))

machine OrderSpec
  state = OrderSpecState
  init = OrderSpecState { paid = False }
  actions = [spec-pay]

machine CheckoutImpl
  state = CheckoutState
  init = CheckoutState { phase = 0 }
  actions = [authorize, capture, settle]

  #[refines(OrderSpec)]
  #[measure(steps-left)]
  checkout-ref: CheckoutState -> OrderSpecState
  checkout-ref s = project s

main: Int
main = 0
```

The two `authorize`/`capture` steps stutter on `OrderSpec` (`paid` is still `False`) while `steps-left` falls `3 -> 2 -> 1`; `settle` matches `spec-pay`. `#[measure]` is the stuttering rank, and it attaches only beside a `#[refines]`.

---

For hands-on patterns that keep state spaces small while verifying multi-component systems (product records, assume-guarantee properties, refinement towers, horizontal multi-view refinement, and CLI/REPL/editor debugging), continue to [Learn Chapter 24: Composing state machines and debugging models](../learn/24-composing-state-machines.md).
