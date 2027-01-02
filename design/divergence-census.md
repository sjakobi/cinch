# What do the divergence markers tell us?

Baseline `58f90787e4fdf9fcd7c2087679366dd0111ae07b`, before further
[effect refinement](effect-refinements.md) changes. The
[per-file ledger](divergence-census.tsv) records the source digest, probe,
outcome and the classification of every marker. No declarations were
changed in the checkout to obtain these counts.

## What to tackle first

1. **Check the stale markers.** The checker itself rejected 63
   markers in unchanged dependencies during library probes. Start with
   `text/adler32.segments` and `accumulate`. The unmodified module
   produced two `E-REDUNDANT-DIVERGES` diagnostics as an import of
   `effect/adler32`. The stand-alone module passed with both markers
   erased. Recheck the defining package and its consumers with both
   frontends before changing any public contract. See all the `!`
   entries in the ledger.
2. **Preserve conditional facts across helper calls.** There is a
   small, controlled miss in `text/cookie.skip-digits` below. Start
   with a checked implication on a Boolean result and the exact immutable
   arguments. Invalidate the fact after a change of arguments. Test
   non-strict recursion and a sentinel that qualifies as a digit.
3. **Separate intrinsic recursion from an inherited obligation.**
   Apply a call-specific callback summary to the invocation itself.
   Continue to check the surrounding recursive component. For finite
   producers, carry a relation between the incoming and returned states
   for *every* continuing constructor. Test an empty input, an ignored
   callback, a diverging callback and a terminating callback that returns
   the same state.
4. **Investigate large recursive components by failing cycle.**
   Five components account for 193 compiler markers. For each, save
   the failing cycle and classify which step loses a strict descent,
   whether a projection, an imported summary or a genuinely recursive
   evaluator. Keep the closure and summary size bounded. Use a changed
   or repeated child as a negative control and compare proof time and
   peak memory with the same compiler inputs.

## Counting units

| Evidence | Compiler | Standard library |
|---|---:|---:|
| Files with a marker | 249 | 274 |
| Source markers | 2,058 | 1,605 |
| Markers named in an unproved component | 1,779 | 1,057 |
| Distinct reported components containing a marker | 879 | 927 |
| Of those, components containing multiple markers | 316 | 77 |
| Markers in reported singletons | 520 | 789 |
| Markers in reported mutual groups | 1,259 | 268 |
| Other markers with a path of resolved references to a reported group | 251 | 10 |
| Other markers with a path requiring a lexical guess | 4 | 82 |
| Markers whose file probe was blocked before usable evidence | 0 | 313 |

Rows overlap. Count one obligation per diagnosed strongly connected
component (SCC) when estimating solver work. Count sites when estimating
the cost of changing declarations. A diagnostic means the compiler
could not establish termination in that context. The same outcome is
possible for an infinite run and a terminating implementation with a
missing proof.

The [previous audit](termination-research.md#audit-at-99045c896)
counted `compiler/cinch`. That subtree has 2,057 markers here.
`compiler/programs/Run.Pipeline.cinch` contributes the remaining one.
Across both trees there are 3,688 literal occurrences, including 25 in
comments or quoted text. An independent line-based count and signature
check agreed on all 3,663 sites in this snapshot. All sit on separate
lines here. The scanner also handles inline attributes and other
attributes between a marker and its signature.

### Compiler

Of 249 files, 235 gave only termination diagnostics and 14 were
accepted with all their markers erased. A module with a failure can also
contain markers outside the failed components. Across all files, 279
markers were outside reported components. Of these, 251 had resolved
reference paths and four had paths requiring lexical guesses. In the
remaining 24, 11 shared a file with other failed groups and 13 were
in accepted files. The extra library probes increased the number of
compiler markers with a resolved path from 238 to 251. This dependence
on the available roots matters when comparing runs.

**All 35 markers in the 14 accepted files received explicit denials**
under `deny(undeclared-diverges)`. These include 22 with a resolved
path and all 13 without one. For example, the checker reported
`ast-intern` among the dependencies of `ast-flatten-expr`,
`core-intern` for `flatten-term` and `core-effects` for `exits`.
The first two were invisible to the path search. Acceptance under the
default policy alone would have given misleading removal advice.

The 359 mutual components include some very large groups. The compiler
[handles opt-outs at group scope](../compiler/cinch/infer/termination.cinch).
Erasing a single annotation while leaving another in the same group
could therefore hide the obligation. A marker can also affect exported
contracts, opacity or a stricter caller policy. Review each public
contract before consolidating markers.

| Compiler module | Marked names in one group | All names in that group |
|---|---:|---:|
| `infer/promoted` | 78 | 78 |
| `meta/eval` | 47 | 48 |
| `temporal-mc/eval` | 25 | 25 |
| `core/reduce` | 24 | 331 |
| `infer/fip` | 19 | 19 |

### Library

The initial checks blocked on 1,257 sites. Projecting the checked
imports into temporary interface packages recovered evidence for
151 of 239 sites in 39 modules already present in the base
provider. The source overlays retried 162 modules with
994 markers and recovered evidence for 793 sites.
This includes mixed files with at least one target termination
diagnostic. A recovered site can still be outside a named group.

| Final file outcome | Files | Sites |
|---|---:|---:|
| Only termination diagnostics | 158 | 854 |
| Termination plus other diagnostics | 62 | 423 |
| Accepted with all markers erased | 6 | 15 |
| Blocked by another failure | 48 | 313 |

Every missing-import probe was retried with source dependencies.
Other type checks account for 267 blocked sites,
foreign declarations for 12, object constraints for 11, other resolution
failures for 10, export constraints for 9 and redundant markers in
dependencies for 4. A blocked probe has no direct verdict on the target.
An unchanged dependency can still receive a diagnostic in another probe.

The 338 pairs of marker and importing module identify 63 distinct
redundant markers across 26 library files. The target probe passed for
four sites, failed on a different component for 47, and was blocked for
12. The last 12 consist of six in `engine/simd/crc32c`, three in
`engine/simd/mask` and three in `text/checksum`. No marker with an
explicit redundancy diagnostic was named in an unproved component under
erasure.

Checking `text/html/document` with its dependencies reports
`text/html/tokenizer.script-boundary`. Its recursive call subtracts
one only after the guard establishes `end > start`, excluding signed
underflow. Checking `text/snappy` flags `text/crc32.update-slice8`
and `clmul-loop16`. These are confirmed diagnostics in this setup.
The sweep deliberately left all library sources untouched, so it
does not establish the result of a package-wide cleanup.

### The 41 largest source bundles

The ledger at `d66355e26` left 292 sites in 41 files blocked on
missing imports. Rechecking all 41 without the size cutoff produced
target termination diagnostics in 28 files covering 184 sites. Of these,
139 were named in 136 unproved components. The remaining 482 original
file probes were reused unchanged. The new dependency diagnostics
identified 14 more redundant markers.

The default check accepted `crypto/hpke` with all four markers erased.
The `effect/crypto` probe reported two of them, `i2osp-from` and
`seq-limit-from`, as redundant in its unchanged dependency.

The other 12 files accounted for 104 markers. Seven targets (68 sites)
stopped at a failed `bv_decide` proof in `net/http/client/policy` at
line 1586. The nine `text/mail` sites encountered an unsupported
refinement projection in `data/time/duration` at line 327. Effect-row
errors in `effect/http-test`, `effect/smtp`, `effect/tls` and
`net/http/server` blocked 27 sites. These errors describe temporary
probes against the baseline compiler and checked base. They do not
establish which errors would occur in a normal package build.

### Overlapping source signals

| Search cue | Compiler | Standard library |
|---|---:|---:|
| Nested function arrow in argument position | 114 | 82 |
| Above plus self-reference | 84 | 66 |
| Function-argument cue plus arithmetic | 27 | 26 |
| Function-argument cue and membership in a reported component | 94 | 46 |
| Fuel, budget, depth, limit or remaining | 309 | 162 |
| Arithmetic or comparison | 474 | 1,076 |
| Both arithmetic and fuel cues | 120 | 135 |

The function cue looks for a parenthesized arrow preceding a top-level
argument arrow. It can miss aliases, dictionary methods and closures
passed in data. It can also count an argument never applied. The remaining
body cues are lexical searches on approximate definition spans. The tool
emits the full pairwise overlaps for these and other cues, including
worklists, matching, step constructors, waits and tasks. A syntactic
occurrence cannot establish the cause of divergence. In particular,
summing the rows would count some sites repeatedly.

## Controls worth keeping

### A missing fact at a small loop

In [text/cookie](../packages/stdlib/text/cookie.cinch), `at b i`
returns zero out of bounds (lines 145–146). `digit-at b i` requires
a value at least 48 (508–509). Its true result therefore implies
`i < len b`. The recursive call on `i + 1` decreases the distance to
that bound.

In a temporary copy with only the marker at line 532 erased, the
following checks differed only in the recursive branch at line 534.

| Guard | Next index | Stage 3 |
|---|---|---|
| `digit-at b i` | `i + 1` | Unproved, no decreasing parameter |
| `i < len b && digit-at b i` | `i + 1` | Accepted |
| `i < len b && digit-at b i` | `i` | Unproved, no decreasing parameter |

For each row, prepend `-- source: text/cookie.cinch` on a line of its
own, write the copy as `Main.cinch` in a scratch directory, then run
`"$stage/cinch" --check-types --interfaces "$stage/base.cpk" Main.cinch unit.ll`.
This establishes a missed example. Generalizing it requires proving the
helper's postcondition and preserving its premises at the call site.

### Cases that need a real contract

* In [stream/fold](../packages/stdlib/stream/fold.cinch), both `steps`
  and `pull` failed the erasure probe. A total `next` can always
  return `Skip s` with the same state. The consumer never runs.
  `list-step` instead returns the tail on `Yield`. Similarly,
  [data/list.unfold](../packages/stdlib/data/list.cinch) accepts a total
  callback that returns `Some (x, seed)` forever. Any proof needs a
  progressing producer, an independent bound or an exit argument.
* [data/big-decimal.int-pow10](../packages/stdlib/data/big-decimal.cinch)
  tests equality with zero and recurses on a signed `Int` minus one.
  A negative argument moves away from zero. The nonnegative precondition
  is documented. Prove it at callers or encode the domain before asking
  the checker to remove that marker.
* [write-stderr-loop](../compiler/programs/Run.Pipeline.cinch)
  exits on a failed or zero-length write. For the other arm, a proof
  needs a positive byte count bounded by the requested length, a valid
  initial offset and safe arithmetic on the wrapping index. A successful
  call's progress and whether the I/O can block are separate questions.
  These probes make no claims about cancellation, fairness or scheduling.

## How to read and reproduce the evidence

The TSV has one row per file. Each marker is `line:name=role` in
source order. Ignore suffixes when counting roles.

* `single` and `mutualN` match exact names in Stage 3 termination
  diagnostics. N is local to the file. The full JSON lines include
  all named members, including unmarked ones. A `local` report would
  identify an unproved local recursion by its enclosing definition.
* `reference>next` gives the first hop on a shortest path of resolved
  function-body references to a diagnosed group. `lexical>next`
  requires at least one same-module name guess. Full paths are in the
  JSON lines. A reference can pass a function as data. It need not
  evaluate that function. Neither kind of path proves causation.
* `outside-component` means a file got termination diagnostics elsewhere
  and no path was found. `accepted-unexplained` means the file passed
  and the analysis has no path or strict denial. These labels concern
  the erasure probe. A `+` suffix records an explicit strict denial,
  including `inherited+` where the graph missed the relation.
* `candidate-self`, `candidate-mutual` and `candidate-local` are hints
  on blocked, mixed or unprobed definitions. They use self-reference first,
  then a cycle of other local names, then a local `let rec`. Any
  remaining site is `unresolved`. Local name guesses can include
  shadowed and unreachable references.
* `!module` gives one independent witness. In that module's overlay
  probe, Stage 3 explicitly rejected this marker on an **unchanged**
  dependency as redundant. The JSON lines list all witnessing modules.
  `mixed` indicates multiple kinds of diagnostics in the file probe.
  Only termination messages attributed to its target can give a
  direct group. `blocker` is a diagnostic category for the whole
  probe, never a proof about a declaration.

### Run

Use Python 3.10+ and Rust. A source-only inventory needs just Python.
For compiler evidence, build the snapshot with the repository's
[bootstrap](../tooling/bootstrap.sh) instructions and retain the Stage 3
directory including `modules.json`, `modules/*/{layer.cpk,delta.json}`,
`base.cpk`, `serve-base-objects.json` and its provider files, and
`interface-consumer/interfaces.cpk`. Run the audit from the checkout
containing this tool. Point `stage` at that baseline build.

```sh
python3 -B tooling/divergence-census-test.py
python3 -B tooling/divergence-census.py
scratch=$(mktemp -d)
mkdir "$scratch/src"
git archive 58f90787e compiler/cinch compiler/programs compiler/selfhost packages/stdlib |
  tar -x -C "$scratch/src"
stage=/absolute/path/to/build/bootstrap/stage3
ulimit -s 65536
python3 -B tooling/divergence-census.py --root "$scratch/src" --stage "$stage" \
  --probe "$scratch/checks.jsonl" --overlays 162 \
  --snapshot "$scratch/sites.tsv" --rows "$scratch/sites.jsonl" \
  > "$scratch/summary.json"
diff -u design/divergence-census.tsv "$scratch/sites.tsv"
```

To reclassify without invoking the compiler, replace `--probe` with
`--replay` and omit `--overlays`. Use the same build. Replay checks
target hashes and overlay hashes. It cannot certify the provenance of
the compiler used to produce an external log. For a smaller run,
`--tree compiler` or `--tree packages/stdlib` restricts the probes.
A partial run can lose reference paths to the omitted tree.

For planning, on a shared four-CPU Linux worker the initial 248
compiler module requests took roughly 562 seconds combined and the
274 library requests 290 seconds. These are elapsed times including
contention, rounded per request. They exclude the entry program,
retries, strict controls and report generation. The 39 trimmed checks
used another 85 seconds of user CPU time and the 14 strict controls
used 67 seconds. The first 121 source retries took roughly 933 seconds
of user CPU time across three batches, including one interrupted
request which was retried. The 41 largest bundles totaled 61.8 million
input characters with repeated imports. They took about 26 minutes
with two and then three workers, each checking a single target at a
time. The largest bundle contained 5,435,540 characters. The
reproduction command runs serially. Capture writes a fresh log and
refuses to overwrite an existing one.

Live spot checks reproduced the logs for `cinch/core/arena` (including
its strict control), `data/mutable/heap` (trimmed), `effect/adler32`
(overlay), `text/adler32` (worker), and two larger overlays,
`text/mail` and `crypto/ml-kem`.

### Procedure and limits

1. Mask comments (including nested block comments) and quoted literals.
   Associate each marker with the following signature. Fail on an
   unrecognized declaration. Blank all markers in the **one target**
   per probe, retaining line and column positions.
2. Run a serial `--serve-object` worker with the checked base. For a
   compiler module, supply its imported layer closure. For the pipeline
   entry program, use `--check-types` with the merged interface package.
   For accepted compiler modules, rerun with each marker replaced by
   `#[deny(undeclared-diverges)]` and record explicit denials.
3. When a library object already supplies the target, run
   `--check-types` against a temporary CPK containing only its
   transitive checked imports. For missing imports, optionally retry
   with the missing source closure. Use `-- source: name.cinch`
   headers, dependencies first, and leave all dependency markers intact.
   Order retries by characters per marker, tie-breaking by file
   traversal order. `--overlays N` controls the number of retries.
   The command above covers every missing-import target in this
   snapshot. A partial run favors smaller inputs. The tool constructs
   each source bundle on demand to bound memory used by repeated
   imports.
4. Use the bootstrap reader for native declaration tables. Validate
   compiler layer digests and compare a module's source hash before
   using its `DFun` and global `EVar` records. A matched table supplied
   bodies for 2,037 compiler markers and 219 library markers. Missing
   tables, missing bodies and source mismatches (including `data/list`)
   fall back to local source names. The scanner is deliberately narrower
   than a compiler resolver. Methods, implicit calls and foreign
   implementations can lack edges.
5. The capture is offline. It adds no pass to compilation and changes
   no language rules. Solver timings cannot be inferred from this run.
   The worker also does resolution, interface processing and, for
   accepted modules, object emission. Probe failures outside termination
   include environment, type, foreign-call and object constraints.
