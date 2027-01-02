//! Termination and task-boundary regressions, checked against a minimal
//! fixture base rather than the real prelude so they run independently of
//! the stdlib migration.
//!
//! Each case pins one rule the seed must enforce on its own:
//!
//!   spawn `%1`      a linear thunk passed to `spawn` is consumed once (the
//!                   shape probe must not record a use), while a genuine
//!                   second use of the same linear value is still refused;
//!   total tasks     a structurally total recursive task is admitted by
//!                   `spawn` without a cancellation checkpoint, and a
//!                   `#[diverges]` one is refused (surface syntax v2
//!                   section 7.7: total tasks are admitted);
//!   measure synthesis  a bounded loop over a guard
//!                   (`case i < bytes-len b of`) needs no annotation, and
//!                   an unbounded one is refused;
//!   guard hypotheses   `case i < n of` supplies the branch fact an
//!                   explicit `#[decreases(n - i)]` needs;
//!   short-circuit guards  a true `&&` and a false `||` state each side on
//!                   its own, and a partly unreadable chain is never
//!                   negated;
//!   callee postconditions  a checked result refinement that names its own
//!                   binder is a fact about the value a `let` binds, stated
//!                   over the arguments the call passed (a trusted foreign
//!                   contract is not), and the declared result type gives
//!                   that value its sort;
//!   vocabulary      a call reads as arithmetic, a comparison or a length
//!                   only when its head resolves to the base library's
//!                   definition, so a module's own `not` or `lt-any` is an
//!                   ordinary function.
//!
//! A case that must be refused names the diagnostic it is about. The needle
//! is matched against the checker's message alone: scratch paths carry no
//! case tag, the position and `(in <file>)` suffix are dropped, and a syntax
//! error is never a refusal, so a case cannot pass on its own name, on a
//! snippet that does not parse, or on an unrelated error that happens to
//! share a word with the rule.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

/// A minimal `cinch-base` package: the operators and types these tests
/// name, with no dependency on the real prelude's migration state.
fn fixture_base() -> &'static Path {
    static DIR: LazyLock<PathBuf> = LazyLock::new(|| {
        let p = std::env::temp_dir().join(format!("cinch_termination_fixture_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("create fixture base dir");
        std::fs::write(
            p.join("package.toml"),
            r#"schema = 2
name = "cinch/stdlib"
version = "0.1.0"

[[modules]]
name = "prelude"
path = "prelude.cinch"
facade = true
"#,
        )
        .expect("write fixture manifest");
        std::fs::write(
            p.join("prelude.cinch"),
            common::cinch_corpus::source("termination_regressions", "dir"),
        )
        .expect("write fixture prelude");
        p
    });
    DIR.as_path()
}

/// A fresh scratch directory. Its name carries the process and a counter and
/// never the case tag: a diagnostic prints the path of the file it is about,
/// so a tag in the path would let a needle match the directory instead of
/// the message.
fn scratch() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cinch_tr_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

/// The base library a case is checked against.
#[derive(Clone, Copy)]
enum Base<'a> {
    /// The minimal fixture prelude.
    Fixture,
    /// The real standard library.
    Real,
    /// A base package a test assembled itself.
    Custom(&'a Path),
}

/// What `cinch check` said about one program.
enum Outcome {
    /// The program checks; the text is whatever the compiler printed anyway
    /// (warnings).
    Admitted(String),
    /// The program did not parse, so no checker rule was reached.
    Unparsed(String),
    /// The checker refused the program with this message. The message is
    /// the diagnostic alone: no position and no file path.
    Refused(String),
}

impl Outcome {
    /// Read a failed run's output. A syntax error is printed as
    /// `cinch: <file>: <line>:<col>: <message>`; a checker refusal as
    /// `cinch: <line>:<col>: <message> (in <file>)`, or with no position.
    fn of_failure(text: &str) -> Outcome {
        let text = text.trim();
        // Warnings may precede the error line.
        let body = match text.strip_prefix("cinch: ") {
            Some(body) => body,
            None => text.find("\ncinch: ").map_or(text, |at| &text[at + 8..]),
        };
        let position = |s: &str| -> Option<usize> {
            let (line, rest) = s.split_once(':')?;
            let (column, _) = rest.split_once(": ")?;
            let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
            (digits(line) && digits(column)).then(|| line.len() + column.len() + 3)
        };
        if let Some((file, rest)) = body.split_once(": ") {
            if file.ends_with(".cinch") && position(rest).is_some() {
                return Outcome::Unparsed(body.to_string());
            }
        }
        let message = position(body).map_or(body, |skip| &body[skip..]);
        let message = match message.rfind(" (in ") {
            Some(at) if message.ends_with(".cinch)") => &message[..at],
            _ => message,
        };
        Outcome::Refused(without_inference_ids(message))
    }

    /// The compiler's words, for a failure report.
    fn text(&self) -> &str {
        match self {
            Outcome::Admitted(text) | Outcome::Unparsed(text) | Outcome::Refused(text) => text,
        }
    }
}

/// `message` with the numbers the checker gives its inference variables
/// removed (`r#567` reads `r`, `?r738` reads `?r`): they count allocations,
/// so they shift with any change to the base library and are not part of
/// what the diagnostic says.
fn without_inference_ids(message: &str) -> String {
    let mut out = String::with_capacity(message.len());
    let mut chars = message.chars().peekable();
    let mut flexible = false;
    while let Some(c) = chars.next() {
        let numbered = c == '#' || (flexible && c.is_ascii_alphabetic());
        if c != '#' {
            out.push(c);
        }
        if numbered && chars.peek().is_some_and(char::is_ascii_digit) {
            while chars.peek().is_some_and(char::is_ascii_digit) {
                chars.next();
            }
        } else if c == '#' {
            out.push(c);
        }
        flexible = c == '?' || (flexible && c.is_ascii_alphabetic());
    }
    out
}

/// Run `cinch check` on a project of `files` (name, text) whose entry is the
/// last one, in its own scratch directory.
fn check_files(base: Base, files: &[(&str, &str)]) -> Outcome {
    let dir = scratch();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).expect("write case source");
    }
    let entry = dir.join(files.last().expect("a case has an entry file").0);
    let mut command = Command::new(env!("CARGO_BIN_EXE_cinch"));
    command.current_dir(&dir).arg("check").arg(&entry);
    match base {
        Base::Real => {}
        Base::Fixture => {
            command.env("CINCH_BASE", fixture_base()).env("CINCH_STDLIB", fixture_base());
        }
        Base::Custom(path) => {
            command.env("CINCH_BASE", path).env("CINCH_STDLIB", path);
        }
    }
    let output = command.output().expect("run cinch");
    let _ = std::fs::remove_dir_all(&dir);
    let mut text = String::from_utf8_lossy(&output.stderr).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    // The entry is passed by absolute path; name it relative to the project.
    let text = text.replace(&format!("{}/", dir.display()), "");
    if output.status.success() {
        Outcome::Admitted(text)
    } else {
        Outcome::of_failure(&text)
    }
}

/// A base package of the fixture prelude plus a `data/list` module, in a
/// scratch directory the caller removes.
fn fixture_base_with_list(list: &str) -> PathBuf {
    let base = scratch();
    std::fs::create_dir_all(base.join("data")).expect("create custom base dir");
    std::fs::copy(fixture_base().join("prelude.cinch"), base.join("prelude.cinch")).expect("copy prelude");
    std::fs::write(
        base.join("package.toml"),
        "schema = 2\nname = \"cinch/stdlib\"\nversion = \"0.1.0\"\n\n[[modules]]\nname = \"prelude\"\npath = \"prelude.cinch\"\nfacade = true\n\n[[modules]]\nname = \"data/list\"\npath = \"data/list.cinch\"\n",
    )
    .expect("write manifest with data/list");
    std::fs::write(base.join("data/list.cinch"), list).expect("write data/list");
    base
}

/// Why a case that must be refused is off, or `None` when the checker
/// refused it with a message containing `needle`. A syntax error never
/// counts: the program has to reach the rule it is about.
fn refusal_fault(outcome: &Outcome, needle: &str) -> Option<String> {
    match outcome {
        Outcome::Refused(message) if message.contains(needle) => None,
        Outcome::Refused(message) => Some(format!("refused for another reason; wanted {needle:?}, got: {message}")),
        Outcome::Unparsed(text) => Some(format!("did not parse, so the rule was never reached; wanted {needle:?}, got: {text}")),
        Outcome::Admitted(_) => Some(format!("was admitted; wanted a refusal containing {needle:?}")),
    }
}

/// Check one source against the fixture base: `Err` carries the checker's
/// message (or the syntax error) without any path.
fn check(source: &str) -> Result<(), String> {
    match check_files(Base::Fixture, &[("Main.cinch", source)]) {
        Outcome::Admitted(_) => Ok(()),
        failed => Err(failed.text().to_string()),
    }
}

fn accepts(tag: &str, source: &str) {
    if let Err(error) = check(source) {
        panic!("{tag}: expected the module to check, got: {error}");
    }
}

fn rejects(tag: &str, source: &str, needle: &str) {
    let outcome = check_files(Base::Fixture, &[("Main.cinch", source)]);
    if let Some(fault) = refusal_fault(&outcome, needle) {
        panic!("{tag}: {fault}");
    }
}

/// The cases of one test, judged together so a single run names every case
/// that is off rather than the first.
struct Cases<'a> {
    base: Base<'a>,
    faults: Vec<String>,
}

impl<'a> Cases<'a> {
    fn on(base: Base<'a>) -> Self {
        Cases { base, faults: Vec::new() }
    }

    /// The checker must refuse `source` with a message containing `needle`.
    fn rejects(&mut self, tag: &str, source: &str, needle: &str) {
        self.rejects_files(tag, &[("Main.cinch", source)], needle);
    }

    fn rejects_files(&mut self, tag: &str, files: &[(&str, &str)], needle: &str) {
        if let Some(fault) = refusal_fault(&check_files(self.base, files), needle) {
            self.faults.push(format!("{tag}: {fault}"));
        }
    }

    /// `source` must check.
    fn accepts(&mut self, tag: &str, source: &str) {
        let outcome = check_files(self.base, &[("Main.cinch", source)]);
        if !matches!(outcome, Outcome::Admitted(_)) {
            self.faults.push(format!("{tag}: must be admitted, got: {}", outcome.text()));
        }
    }

    fn finish(self) {
        assert!(self.faults.is_empty(), "{} case(s) off:\n{}", self.faults.len(), self.faults.join("\n"));
    }
}

// ---------------------------------------------------------------- spawn `%1`

#[test]
fn a_linear_thunk_passed_to_spawn_is_used_once() {
    // `spawn` takes a delayed task; passing the already-suspended
    // `%1` value must consume it exactly once, with no synthetic second
    // read from the argument-shape probe.
    let mut cases = Cases::on(Base::Real);
    cases.accepts(
        "spawn-linear-thunk",
        common::cinch_corpus::source("termination_regressions", "a_linear_thunk_passed_to_spawn_is_used_once"),
    );
    cases.finish();
}

#[test]
fn a_genuine_double_use_of_a_linear_thunk_is_rejected() {
    // Two uses of one `%1` value is a real linearity error and must stay
    // refused; the probe fix must not have weakened this.
    let mut cases = Cases::on(Base::Real);
    cases.rejects(
        "spawn-linear-double-use",
        common::cinch_corpus::source("termination_regressions", "a_genuine_double_use_of_a_linear_thunk_is_rejected"),
        "multiplicity",
    );
    cases.finish();
}

// ------------------------------------------------------------- total tasks

#[test]
fn a_structurally_total_task_is_admitted_without_a_checkpoint() {
    // A task whose recursion descends structurally is total, so the
    // cancellation rule does not apply to it (section 7.7).
    let mut cases = Cases::on(Base::Real);
    cases.accepts(
        "total-task-spawn",
        common::cinch_corpus::source("termination_regressions", "a_structurally_total_task_is_admitted_without_a_checkpoint"),
    );
    cases.finish();
}

#[test]
fn a_diverging_task_needs_a_cancellation_checkpoint() {
    let mut cases = Cases::on(Base::Real);
    cases.rejects(
        "diverging-task-spawn",
        common::cinch_corpus::source("termination_regressions", "a_diverging_task_needs_a_cancellation_checkpoint"),
        "Cancel r",
    );
    cases.finish();
}

// --------------------------------------------------- measure synthesis

#[test]
fn a_guarded_loop_is_total_without_annotation() {
    // `case i < bytes-len b of True -> f b (i + 1)` states its own bound,
    // so the checker synthesizes `bytes-len b - i` and proves it.
    let source = common::cinch_corpus::source(
        "termination_regressions", "a_guarded_loop_is_total_without_annotation",
    );
    common::source_frontend::check_sources(source, "Main.cinch").expect("guarded-loop");
}

#[test]
fn an_unguarded_loop_is_refused() {
    rejects(
        "unguarded-loop",
        common::cinch_corpus::source("termination_regressions", "an_unguarded_loop_is_refused"),
        "not proved terminating",
    );
}

// ----------------------------------------------------- guard hypotheses

#[test]
fn a_case_guard_supplies_the_measure_hypothesis() {
    // `case i < n of True ->` is the branch fact `i < n`, which is what
    // the explicit measure `n - i` needs to stay non-negative.
    accepts(
        "case-guard-measure",
        common::cinch_corpus::source("termination_regressions", "a_case_guard_supplies_the_measure_hypothesis"),
    );
}

#[test]
fn tuple_scrutinee_descent_passes_sct() {
    accepts(
        "tuple-scrutinee-sct",
        common::cinch_corpus::source("termination_regressions", "tuple_scrutinee_descent_passes_sct"),
    );
}

// ------------------------------------------- typed measures and countdown steps

#[test]
fn a_nat_measure_needs_no_non_negative_proof() {
    // `Nat` is non-negative by type, so `#[decreases(n)]` is well founded
    // without a separate `n >= 0` obligation. The fixture prelude has no
    // `Nat` literal instance, so this runs against the real prelude, where
    // the surface `-` on `Nat` is the exact difference (the checker demands
    // `b <= a` at the use) and `n - 1` is a real descent.
    let source = common::cinch_corpus::source("termination_regressions", "a_nat_measure_needs_no_non_negative_proof");
    match crate::common::source_frontend::check_sources(source, "nat-measure-nonneg.cinch") {
        Ok(()) => {}
        Err(e) => panic!("nat-measure-nonneg: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_signed_measure_keeps_the_non_negative_obligation() {
    // `Int` is unbounded below, so a measure over an unconstrained `Int` has
    // no floor and is not well founded. The checker must still demand the
    // `>= 0` proof rather than reading the sort as evidence. The fixture has
    // no `Int` subtraction, so the step is a self-call that does not
    // decrease; the point is that the measure is refused at all.
    rejects(
        "int-measure-nonneg",
        common::cinch_corpus::source("termination_regressions", "a_signed_measure_keeps_the_non_negative_obligation"),
        "not provably non-negative",
    );
}

#[test]
fn a_guarded_saturating_countdown_proves() {
    // The stdlib countdown: `saturating-sub-u64 n 1` reads as `n - 1`
    // because the branch `eq-u64 n 0` is false, so `1 <= n` holds and the
    // clamp never engages.
    accepts(
        "saturating-guarded",
        common::cinch_corpus::source("termination_regressions", "a_guarded_saturating_countdown_proves"),
    );
}

#[test]
fn a_gt_guarded_saturating_countdown_proves() {
    accepts(
        "saturating-gt-guarded",
        common::cinch_corpus::source("termination_regressions", "a_gt_guarded_saturating_countdown_proves"),
    );
}

#[test]
fn a_guarded_wrapping_countdown_proves() {
    // `wrapping-sub-u64` is the exact difference under `1 <= n`, which the
    // `eq-u64 n 0` else-branch supplies.
    accepts(
        "wrapping-guarded",
        common::cinch_corpus::source("termination_regressions", "a_guarded_wrapping_countdown_proves"),
    );
}

#[test]
fn an_unguarded_saturating_loop_is_refused() {
    // `saturating-sub-u64 n 0` never moves, so this loops forever. The
    // exactness side condition `0 <= n` is not the point; the strict
    // decrease `n - 0 < n` is false. Either way it must not prove.
    rejects(
        "saturating-unguarded-zero",
        common::cinch_corpus::source("termination_regressions", "an_unguarded_saturating_loop_is_refused"),
        "did not strictly decrease",
    );
}

#[test]
fn an_unguarded_saturating_step_is_refused() {
    // No branch fact gives `1 <= n`, so the clamp may engage at `n = 0` and
    // the step is not the difference. Reading it as arithmetic without the
    // guard would be unsound.
    rejects(
        "saturating-unguarded",
        common::cinch_corpus::source("termination_regressions", "an_unguarded_saturating_step_is_refused"),
        "exactness",
    );
}

#[test]
fn an_unguarded_wrapping_step_is_refused() {
    // `wrapping-sub-u64 0 1` is the maximum word, so `n - 1 < n` is false
    // at the wrap. Without the guard the step is not a descent.
    rejects(
        "wrapping-unguarded",
        common::cinch_corpus::source("termination_regressions", "an_unguarded_wrapping_step_is_refused"),
        "exactness",
    );
}

#[test]
fn a_mutated_guard_is_refused() {
    // `le-u64 n 1` leaves `n = 1` in the recursive branch, where the clamp
    // engages: `saturating-sub-u64 1 2` is `0` and the loop sticks. The
    // guard `2 <= n` does not follow, so the proof must fail.
    rejects(
        "saturating-mutated-guard",
        common::cinch_corpus::source("termination_regressions", "a_mutated_guard_is_refused"),
        "exactness",
    );
}

#[test]
fn a_let_alias_of_a_nat_step_proves() {
    // The step may be bound first (`let m = n - 1 in f m`), in either local
    // declaration shape. The alias carries the sort and the equation, so
    // the measure proof sees the step itself.
    let source = common::cinch_corpus::source("termination_regressions", "a_let_alias_of_a_nat_step_proves");
    match crate::common::source_frontend::check_sources(source, "let-alias-step.cinch") {
        Ok(()) => {}
        Err(e) => panic!("let-alias-step: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_case_fallthrough_supplies_the_guard() {
    // `case n of 0 -> ...; k -> ...` is first-match, so the `k` arm knows
    // `n /= 0`, which is the guard `n - 1` needs. Without the fallthrough
    // fact the arm's step has no floor.
    let source = common::cinch_corpus::source("termination_regressions", "a_case_fallthrough_supplies_the_guard");
    match crate::common::source_frontend::check_sources(source, "case-fallthrough.cinch") {
        Ok(()) => {}
        Err(e) => panic!("case-fallthrough-guard: expected the module to check, got: {e}"),
    }
}

// ------------------------------------- both guard orientations, bare counters

#[test]
fn an_exit_guarded_ascending_loop_is_total_without_annotation() {
    // The stdlib's most common bound spelling puts the recursion under the
    // *negated* guard: `if lo > hi then Nil else recur (lo + 1)`. The negated
    // fact is `lo <= hi`, so the measure that stays non-negative and descends
    // is `hi + 1 - lo`. Both orientations of the gap are candidates now, and
    // the verifier keeps the one the branch facts justify.
    let source = common::cinch_corpus::source("termination_regressions", "an_exit_guarded_ascending_loop_is_total_without_annotation");
    match crate::common::source_frontend::check_sources(source, "exit-guarded-up.cinch") {
        Ok(()) => {}
        Err(e) => panic!("exit-guarded-up: expected the module to check, got: {e}"),
    }
}

#[test]
fn an_entry_guarded_ascending_loop_is_total_without_annotation() {
    // The same loop with the bound written the other way round; here the
    // recursion sits under the guard itself and `hi + 1 - lo` again holds.
    let source = common::cinch_corpus::source("termination_regressions", "an_entry_guarded_ascending_loop_is_total_without_annotation");
    match crate::common::source_frontend::check_sources(source, "entry-guarded-up.cinch") {
        Ok(()) => {}
        Err(e) => panic!("entry-guarded-up: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_counter_against_a_literal_is_its_own_measure() {
    // `if n < 1 then 0 else f (n - 1)` bounds a *counter*, not a gap: the
    // counter is the measure and the literal is its floor. Reading only the
    // gap (`1 - n`) gives nothing.
    let source = common::cinch_corpus::source("termination_regressions", "a_counter_against_a_literal_is_its_own_measure");
    match crate::common::source_frontend::check_sources(source, "counter-literal.cinch") {
        Ok(()) => {}
        Err(e) => panic!("counter-literal: expected the module to check, got: {e}"),
    }
}

#[test]
fn an_unguarded_nat_loop_is_still_refused() {
    // The wider candidate set must not admit a loop with no bound at all.
    let source = common::cinch_corpus::source("termination_regressions", "an_unguarded_nat_loop_is_still_refused");
    match crate::common::source_frontend::check_sources(source, "unguarded-nat.cinch") {
        Ok(()) => panic!("unguarded-nat: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("not proved terminating"),
            "unguarded-nat: error {e:?} does not name the termination failure"
        ),
    }
}

#[test]
fn a_gap_measure_needs_its_orientation() {
    // `lo - hi` is the wrong gap for the ascending loop: the branch runs
    // while `lo <= hi`, where `lo - hi` is not non-negative, so the measure
    // has no floor at the recursing call. Its mirror image, `hi - lo`, is the
    // right one and proves.
    let refused = common::cinch_corpus::source("termination_regressions", "a_gap_measure_needs_its_orientation");
    match crate::common::source_frontend::check_sources(refused, "mutated-gap.cinch") {
        Ok(()) => panic!("mutated-gap: expected the measure to be refused"),
        Err(e) => assert!(
            e.contains("not provably non-negative")
                || e.contains("could not prove `#[decreases(lo - hi)]` decreases on every recursive call in `up`"),
            "mutated-gap: error {e:?} does not name the non-negativity obligation"
        ),
    }
    let accepted = common::cinch_corpus::source("termination_regressions", "a_gap_measure_needs_its_orientation_2");
    match crate::common::source_frontend::check_sources(accepted, "right-gap.cinch") {
        Ok(()) => {}
        Err(e) => panic!("right-gap: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_strided_signed_loop_proves() {
    // The measure needs a floor only at the call that recurses. A signed
    // index stepping by 16 while `off < 1024` descends `1024 - off` past zero
    // on its last step, and the loop exits there, so the overshoot is not a
    // counterexample.
    let source = common::cinch_corpus::source("termination_regressions", "a_strided_signed_loop_proves");
    match crate::common::source_frontend::check_sources(source, "strided-signed.cinch") {
        Ok(()) => {}
        Err(e) => panic!("strided-signed: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_negated_counter_measure_is_refused() {
    // `0 - n` is `-n`. Reading it as non-negative because `n` is a `Nat`
    // would accept a measure that appears to descend while the loop runs
    // away, so a subtraction must earn non-negativity from the branch facts.
    let source = common::cinch_corpus::source("termination_regressions", "a_negated_counter_measure_is_refused");
    match crate::common::source_frontend::check_sources(source, "negated-counter.cinch") {
        Ok(()) => panic!("negated-counter: expected the measure to be refused"),
        Err(e) => assert!(
            e.contains("not provably non-negative")
                || e.contains("could not prove `#[decreases(0 - n)]` decreases on every recursive call in `spin`"),
            "negated-counter: error {e:?} does not name the non-negativity obligation"
        ),
    }
}

// ------------------------------------------------- helper-spelled countdown steps

#[test]
fn a_step_spelled_through_a_helper_is_read_as_arithmetic() {
    // `inc w = wrapping-add-u64 w 1` is how the stdlib spells its step, so
    // the measure reader inlines the helper's single all-variable clause and
    // sees `i + 1` rather than an opaque call.
    accepts(
        "helper-inc-step",
        common::cinch_corpus::source("termination_regressions", "a_step_spelled_through_a_helper_is_read_as_arithmetic"),
    );
}

#[test]
fn a_clamping_helper_step_needs_its_guard() {
    // `minus a b = if b <= a then a - b else 0` reads as `a - b` only where
    // the guard holds; under `gt-u64 n 0` it does, so the countdown proves.
    accepts(
        "helper-clamp-guarded",
        common::cinch_corpus::source("termination_regressions", "a_clamping_helper_step_needs_its_guard"),
    );
}

#[test]
fn an_unguarded_clamping_helper_step_is_refused() {
    // Without a branch fact giving `1 <= n` the clamp may engage and the
    // loop sticks, so the helper's guard obligation fails.
    rejects(
        "helper-clamp-unguarded",
        common::cinch_corpus::source("termination_regressions", "an_unguarded_clamping_helper_step_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_multi_clause_helper_is_not_unfolded() {
    // Only a single all-variable clause is a definitional identity. A helper
    // with two clauses is left opaque, so a loop stepping through it has no
    // readable descent.
    rejects(
        "helper-multi-clause",
        common::cinch_corpus::source("termination_regressions", "a_multi_clause_helper_is_not_unfolded"),
        "not proved terminating",
    );
}

// ---------------------------------------------------- halving and division steps

#[test]
fn a_guarded_halving_loop_is_total_without_annotation() {
    // `wrapping-shr-u64 k 1` is `k / 2`, and `k / 2 < k` holds for every
    // positive `k`, which the guard supplies. The measure is the counter
    // itself, and the quotient is non-negative because `k` is.
    accepts(
        "halving-guarded",
        common::cinch_corpus::source("termination_regressions", "a_guarded_halving_loop_is_total_without_annotation"),
    );
}

#[test]
fn an_unguarded_halving_loop_is_refused() {
    // At `k = 0` the quotient is `0` again, so the loop sticks. The explicit
    // measure makes the refusal come from `division_descends`, whose
    // requirement is `1 <= k`: without a guard there is no positivity fact
    // and the step is not a descent.
    rejects(
        "halving-unguarded",
        common::cinch_corpus::source("termination_regressions", "an_unguarded_halving_loop_is_refused"),
        "div k 2",
    );
}

#[test]
fn a_zero_shift_step_is_refused() {
    // `k >> 0` is `k`, so the guard does not make the step a descent.
    rejects(
        "halving-zero-shift",
        common::cinch_corpus::source("termination_regressions", "a_zero_shift_step_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_division_by_one_step_is_refused() {
    // `nat-div n 1` is `n`; a divisor of one is not a descent.
    let source = common::cinch_corpus::source("termination_regressions", "a_division_by_one_step_is_refused");
    match crate::common::source_frontend::check_sources(source, "div-by-one.cinch") {
        Ok(()) => panic!("div-by-one: expected the measure to be refused"),
        Err(e) => assert!(
            e.contains("recursive argument for measure `n` at `same` call is not a decidable arithmetic expression")
                || e.contains("could not prove `#[decreases(n)]` decreases on every recursive call in `same`"),
            "div-by-one: error {e:?} does not refuse the `nat/div n 1` step"
        ),
    }
}

#[test]
fn a_local_alias_of_a_helper_step_is_read_through() {
    // `let j = dec i in f j` binds the helper's arithmetic, not an opaque
    // call, so the measure sees the step the alias stands for.
    accepts(
        "let-alias-helper-step",
        common::cinch_corpus::source("termination_regressions", "a_local_alias_of_a_helper_step_is_read_through"),
    );
}

#[test]
fn an_equality_guarded_counter_is_its_own_measure() {
    // `if eq-u64 i 0 then acc else f (i - 1)` is the stdlib's other countdown
    // spelling; the equality test against a literal names the counter just as
    // an ordering does.
    accepts(
        "eq-guarded-counter",
        common::cinch_corpus::source("termination_regressions", "an_equality_guarded_counter_is_its_own_measure"),
    );
}

#[test]
fn an_equality_guarded_counter_whose_step_does_not_descend_is_refused() {
    // The equality test alone is not a bound: `i + 1` never reaches `0`.
    rejects(
        "eq-guarded-runaway",
        common::cinch_corpus::source("termination_regressions", "an_equality_guarded_counter_whose_step_does_not_descend_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn an_alias_carries_the_exactness_of_its_step() {
    // `let j = wrapping-sub-u64 i 1` is `i - 1` only under `1 <= i`; the
    // binding records that obligation and the use site discharges it from the
    // `eq-u64 i 0` else-branch, so the alias is a real descent.
    accepts(
        "alias-step-sides",
        common::cinch_corpus::source("termination_regressions", "an_alias_carries_the_exactness_of_its_step"),
    );
}

#[test]
fn an_alias_without_its_guard_is_refused() {
    // The same alias with no branch fact giving `1 <= i` is not a descent.
    rejects(
        "alias-step-unguarded",
        common::cinch_corpus::source("termination_regressions", "an_alias_without_its_guard_is_refused"),
        "exactness",
    );
}

// ------------------------------------------------- soundness counterexamples

#[test]
fn a_helper_step_does_not_capture_its_actuals() {
    // `minus a b` substitutes its formals sequentially, so `minus b 1` would
    // rewrite the `b` that names the *caller's* second argument twice and
    // read `1 - 1`. `f 1 2` then steps to `f 0 2`, back to `f 1 2`, forever.
    rejects(
        "helper-formal-capture",
        common::cinch_corpus::source("termination_regressions", "a_helper_step_does_not_capture_its_actuals"),
        "not proved terminating",
    );
}

#[test]
fn a_helper_step_does_not_capture_swapped_actuals() {
    // The same capture with the actuals swapped: `minus b a` reads as
    // `1 - 1` after sequential substitution, so `f 1 2` oscillates.
    rejects(
        "helper-formal-capture-swapped",
        common::cinch_corpus::source("termination_regressions", "a_helper_step_does_not_capture_swapped_actuals"),
        "not proved terminating",
    );
}

#[test]
fn a_shadowed_helper_name_is_not_inlined() {
    // The `inc` in scope at the call is the function *parameter*, not the
    // top-level `inc`, so `walk 0 5 (\\x -> x)` never advances. Inlining the
    // top-level definition would read the step as `i + 1` and accept it.
    rejects(
        "helper-shadowed-parameter",
        common::cinch_corpus::source("termination_regressions", "a_shadowed_helper_name_is_not_inlined"),
        "not proved terminating",
    );
}

#[test]
fn a_let_bound_helper_name_is_not_inlined() {
    // A `let` binding shadows the top-level `inc` too; the bound function is
    // the identity, so the loop never advances.
    rejects(
        "helper-shadowed-let",
        common::cinch_corpus::source("termination_regressions", "a_let_bound_helper_name_is_not_inlined"),
        "not proved terminating",
    );
}

#[test]
fn an_alias_side_condition_is_renamed_with_its_alias() {
    // The rebound `b` is `a - b` under `b <= a`, and the recursive call passes
    // the rebound `b` as the first argument. Without renaming the alias's
    // exactness condition the proof reads the old `b` and accepts a loop that
    // wraps at `f 1 5 5`.
    rejects(
        "alias-side-rename",
        common::cinch_corpus::source("termination_regressions", "an_alias_side_condition_is_renamed_with_its_alias"),
        "not proved terminating",
    );
}

#[test]
fn a_wrapping_stride_past_the_range_is_refused() {
    // `stride (2^64 - 8) (2^64 - 1)` takes one step to the maximum word plus
    // eight, which wraps to `0`, so `off < limit` stays true and the loop runs
    // forever. A wrapping step needs its next value bounded, which a strict
    // guard alone does not supply once the step is wider than one.
    rejects(
        "wrapping-stride",
        common::cinch_corpus::source("termination_regressions", "a_wrapping_stride_past_the_range_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn an_inclusive_guard_does_not_justify_a_wrapping_increment() {
    // `up 0 (2^64 - 1)` steps `lo` to the maximum word, where `lo > hi` is
    // false, so it increments again and wraps to `0`: the loop is infinite.
    // The strict guard `lo < hi` would bound the step; the inclusive one does
    // not, and the proof must tell them apart.
    rejects(
        "wrapping-inclusive-guard",
        common::cinch_corpus::source("termination_regressions", "an_inclusive_guard_does_not_justify_a_wrapping_increment"),
        "not proved terminating",
    );
}

// ------------------------------------ soundness review: eight refused shapes

#[test]
fn a_u128_parameter_gets_no_width_fact_it_cannot_satisfy() {
    // `u128::MAX as i128` is `-1`, so the width fact read that way said
    // `n <= -1`, contradicting the carrier's own `n >= 0` and making every
    // proof over a `U128` parameter vacuous. `spin` never moves, so it must
    // be refused.
    rejects(
        "u128-vacuous-width",
        common::cinch_corpus::source("termination_regressions", "a_u128_parameter_gets_no_width_fact_it_cannot_satisfy"),
        "did not strictly decrease",
    );
}

#[test]
fn a_signed_wrapping_add_owes_its_lower_bound() {
    // `wrapping-add-i64` is the exact sum only inside `[min, max]`. The guard
    // gives only `a > -100`, so `f (-100) (-1)` underflows to the maximum
    // word, where `a > -100` still holds and the loop runs forever.
    rejects(
        "signed-add-underflow",
        common::cinch_corpus::source("termination_regressions", "a_signed_wrapping_add_owes_its_lower_bound"),
        "exactness",
    );
}

#[test]
fn a_signed_wrapping_sub_owes_its_lower_bound() {
    // The same hole for subtraction: `wrapping-sub-i64` reads as `a - b`
    // under `b <= a` alone, but the true difference can leave the range
    // below `min`, where the wrapped value is above both operands and the
    // step is no descent.
    rejects(
        "signed-sub-overflow",
        common::cinch_corpus::source("termination_regressions", "a_signed_wrapping_sub_owes_its_lower_bound"),
        "exactness",
    );
}

#[test]
fn a_helper_guard_may_not_mention_a_non_formal() {
    // `plus`'s guard reads the top-level `cap`, not one of its formals, so
    // inlining the call stated the side condition at the *caller's* `cap`
    // while the body was read under the top-level one. At `cap = 0` the
    // helper returns `0` and `f 0 5 7` never advances.
    rejects(
        "helper-guard-free-variable",
        common::cinch_corpus::source("termination_regressions", "a_helper_guard_may_not_mention_a_non_formal"),
        "not a decidable arithmetic expression",
    );
}

#[test]
fn a_pattern_bound_function_is_not_the_top_level_one() {
    // `walk`'s third parameter destructures to `Pair inc u`, so `inc` is a
    // *local* function value, not the top-level `inc`. Inlining the
    // top-level definition read the step as `i + 1`; the value passed in may
    // be any function, and `walk 0 5 (Pair id ())` never advances.
    rejects(
        "pattern-bound-function-not-inlined",
        common::cinch_corpus::source("termination_regressions", "a_pattern_bound_function_is_not_the_top_level_one"),
        "not proved terminating",
    );
}

#[test]
fn a_chained_helper_head_may_not_be_a_helper_formal() {
    // `inc w step = step w` applies its *second parameter*. The chained call
    // head `step` therefore names the argument, not the top-level `step`
    // (which increments); reading the top-level one made `walk` look like it
    // ascends when `id` is passed and it never moves.
    rejects(
        "helper-chained-head-is-formal",
        common::cinch_corpus::source("termination_regressions", "a_chained_helper_head_may_not_be_a_helper_formal"),
        "not proved terminating",
    );
}

#[test]
fn an_alias_equation_is_not_asserted_before_its_sides() {
    // `let j = wrapping-sub-u64 i 3` is `i - 3` only under `3 <= i`. The
    // binding recorded both the equation `j == i - 3` and that obligation,
    // and the equation then discharged its own side, so `f 1` wrapped to the
    // maximum word and the loop ran forever.
    rejects(
        "alias-equation-discharges-own-side",
        common::cinch_corpus::source("termination_regressions", "an_alias_equation_is_not_asserted_before_its_sides"),
        "exactness",
    );
}

#[test]
fn a_guard_reading_a_wrapping_step_is_not_exact() {
    // `lt-u64 (wrapping-add-u64 i 16) n` reads the wrapping step in the
    // *guard*, where no side condition is charged, so it looked exact.
    // `f (2^64 - 8) (2^64 - 1)` steps to `8`, which is still below `n`.
    rejects(
        "guard-wrapping-step",
        common::cinch_corpus::source("termination_regressions", "a_guard_reading_a_wrapping_step_is_not_exact"),
        "exactness",
    );
}

#[test]
fn an_unknown_wrapping_width_is_not_read_as_exact() {
    // `wrapping-add-u24` names no width this reader knows, so its sum has no
    // range fact and the step is unreadable. Trusting the `wrapping-add-`
    // prefix alone read it as `i + 1` and accepted a loop whose helper
    // ignores its arguments.
    rejects(
        "unknown-wrap-width",
        common::cinch_corpus::source("termination_regressions", "an_unknown_wrapping_width_is_not_read_as_exact"),
        "not a decidable arithmetic expression",
    );
}

// ---------------------------------- soundness review, round two: name shadowing

#[test]
fn a_parameter_named_for_a_division_step_is_not_read_as_one() {
    // `div-u64` is `halve`'s second *parameter*, so `div-u64 k 2` is whatever
    // function the caller passed. Reading the spelling as the division step
    // proved `k / 2 < k`, but `halve 5 (\x y -> x)` sticks at `k = 5`.
    rejects(
        "shadowed-division-step",
        common::cinch_corpus::source("termination_regressions", "a_parameter_named_for_a_division_step_is_not_read_as_one"),
        "not proved terminating",
    );
}

#[test]
fn a_parameter_named_for_an_arithmetic_step_is_not_read_as_one() {
    // `add` is a parameter, so `add i 1` is the caller's function, not `+`.
    // The identity leaves `i` where it is.
    rejects(
        "shadowed-add-step",
        common::cinch_corpus::source("termination_regressions", "a_parameter_named_for_an_arithmetic_step_is_not_read_as_one"),
        "not proved terminating",
    );
}

#[test]
fn a_parameter_named_for_a_wrapping_step_is_not_read_as_one() {
    // The same shadowing with the full intrinsic spelling.
    rejects(
        "shadowed-wrapping-add-step",
        common::cinch_corpus::source("termination_regressions", "a_parameter_named_for_a_wrapping_step_is_not_read_as_one"),
        "not proved terminating",
    );
}

#[test]
fn a_parameter_named_for_a_comparison_states_no_guard_fact() {
    // `lt-u64` is a parameter, so `lt-u64 i 100` is the caller's predicate and
    // states nothing about `i`. Reading the spelling as the comparison invented
    // the guard `i < 100` that the `i + 1` step needs.
    rejects(
        "shadowed-comparison-guard",
        common::cinch_corpus::source("termination_regressions", "a_parameter_named_for_a_comparison_states_no_guard_fact"),
        "not proved terminating",
    );
}

#[test]
fn a_signed_truncating_step_on_an_unknown_width_is_unreadable() {
    // `isize` has no range this reader can state (the word width depends on the
    // target), so `wrapping-sub-isize`'s overflow side cannot be charged and the
    // difference is not known to stay in range. Reading it as `a - b` anyway
    // would claim a step for a form that can overflow.
    rejects(
        "unknown-width-signed-sub",
        common::cinch_corpus::source("termination_regressions", "a_signed_truncating_step_on_an_unknown_width_is_unreadable"),
        "not a decidable arithmetic expression",
    );
}


// ------------------------- round three: locally bound names and group scoping

#[test]
fn a_parameter_named_for_a_refined_callee_keeps_its_own_meaning() {
    // `half` is `down`'s second *parameter*, so `half i` is the caller's
    // function and the top-level `half`'s postcondition `r < n` says nothing
    // about it. `down 5 (\x -> x)` never moves; only the unshadowed spelling
    // may rely on the refinement. The control below keeps this from passing
    // for the wrong reason.
    let shadowed = common::cinch_corpus::source("termination_regressions", "a_parameter_named_for_a_refined_callee_keeps_its_own_meaning");
    match crate::common::source_frontend::check_sources(shadowed, "shadowed-refined-callee.cinch") {
        Ok(()) => panic!("shadowed-refined-callee: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("termination proof failed for `down`: measure `i` did not decrease")
                || e.contains("could not prove `#[decreases(i)]` decreases on every recursive call in `down`"),
            "shadowed-refined-callee: error {e:?} does not name the failed measure"
        ),
    }
    let unshadowed = common::cinch_corpus::source("termination_regressions", "a_parameter_named_for_a_refined_callee_keeps_its_own_meaning_2");
    match crate::common::source_frontend::check_sources(unshadowed, "unshadowed-refined-callee.cinch") {
        Ok(()) => {}
        Err(e) => panic!("unshadowed-refined-callee: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_memo_bound_function_is_not_the_top_level_one() {
    // A `~` memo binding is in scope for its whole group, so `inc` here is the
    // memo cell, not the top-level incrementing helper. Reading the top-level
    // definition made `walk` look like it ascends.
    rejects(
        "memo-bound-function",
        common::cinch_corpus::source("termination_regressions", "a_memo_bound_function_is_not_the_top_level_one"),
        "not proved terminating",
    );
}

// ------------------------------------------------- short-circuit guards

#[test]
fn a_true_conjunction_states_each_conjunct() {
    // `&&` reaches the verifier desugared to `if A then B else False`. A true
    // conjunction states both sides on their own, so the bound `i < n` holds
    // beside a conjunct the arithmetic cannot read, and the loop needs no
    // annotation.
    let source = common::cinch_corpus::source("termination_regressions", "a_true_conjunction_states_each_conjunct");
    match crate::common::source_frontend::check_sources(source, "true-conjunction.cinch") {
        Ok(()) => {}
        Err(e) => panic!("true-conjunction: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_false_disjunction_states_each_negation() {
    // `A || B` is `if A then True else B`. A false disjunction is `not A` and
    // `not B`, each on its own, so the exit guard's first disjunct bounds the
    // measure whatever the second one reads.
    let source = common::cinch_corpus::source("termination_regressions", "a_false_disjunction_states_each_negation");
    match crate::common::source_frontend::check_sources(source, "false-disjunction.cinch") {
        Ok(()) => {}
        Err(e) => panic!("false-disjunction: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_partly_unreadable_conjunction_is_not_negated() {
    // The else branch of `A && B && C` knows only `not (A && B && C)`. Reading
    // the chain as its first two conjuncts and negating them claimed `n >= 1`
    // here, which admitted `f 0`, a loop: `minus 0 1` is `0`.
    let source = common::cinch_corpus::source("termination_regressions", "a_partly_unreadable_conjunction_is_not_negated");
    match crate::common::source_frontend::check_sources(source, "partial-conjunction.cinch") {
        Ok(()) => panic!("partial-conjunction: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("not proved terminating"),
            "partial-conjunction: error {e:?} does not name the termination failure"
        ),
    }
}

#[test]
fn a_true_disjunction_states_no_single_disjunct() {
    // A true `A || B` is only the disjunction, and with `B` unreadable nothing
    // is known: this loop runs forever once `i` reaches `n`.
    let source = common::cinch_corpus::source("termination_regressions", "a_true_disjunction_states_no_single_disjunct");
    match crate::common::source_frontend::check_sources(source, "true-disjunction.cinch") {
        Ok(()) => panic!("true-disjunction: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("termination proof failed")
                || e.contains("could not prove `#[decreases(n - i)]` decreases on every recursive call in `walk`"),
            "true-disjunction: error {e:?} does not name the termination failure"
        ),
    }
}

// ------------------------------------------------- callee postconditions

#[test]
fn a_dependent_result_refinement_is_a_fact_at_the_call() {
    // `skip`'s result is at least its argument, which its declaration states
    // and its body proves. The refinement names a parameter, so its arrow is
    // dependent; the caller reads it with the actual arguments substituted,
    // and `j < n` with `i <= j` bounds the measure.
    let source = common::cinch_corpus::source("termination_regressions", "a_dependent_result_refinement_is_a_fact_at_the_call");
    match crate::common::source_frontend::check_sources(source, "dependent-result-refinement.cinch") {
        Ok(()) => {}
        Err(e) => panic!("dependent-result-refinement: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_rebound_argument_is_the_outer_value_in_a_result_refinement() {
    // `let i = up i` passes the outer `i`. Reading the argument as the new
    // binding states `i < i`, a contradiction that proves any measure, and
    // `walk 1` climbs forever.
    let source = common::cinch_corpus::source("termination_regressions", "a_rebound_argument_is_the_outer_value_in_a_result_refinement");
    match crate::common::source_frontend::check_sources(source, "rebound-refinement-argument.cinch") {
        Ok(()) => panic!("rebound-refinement-argument: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("termination proof failed")
                || e.contains("could not prove `#[decreases(i)]` decreases on every recursive call in `walk`"),
            "rebound-refinement-argument: error {e:?} does not name the termination failure"
        ),
    }
}

#[test]
fn a_let_bound_call_has_its_declared_result_sort() {
    // `width` returns a `Nat`, so the value `w` binds is non-negative and
    // `w /= 0` is `w >= 1`: the step `i + w` advances. The call is not
    // arithmetic the reader can state, so only its declared type says so.
    let source = common::cinch_corpus::source("termination_regressions", "a_let_bound_call_has_its_declared_result_sort");
    match crate::common::source_frontend::check_sources(source, "call-result-sort.cinch") {
        Ok(()) => {}
        Err(e) => panic!("call-result-sort: expected the module to check, got: {e}"),
    }
}

#[test]
fn an_i64_byte_count_bounds_a_wrapping_index() {
    // `bytes-len-i64 b` is the byte count as an `I64`. Read as the length,
    // with the range its carrier gives it, it bounds the measure and keeps
    // the wrapping step `i + 1` below the maximum word.
    let source = common::cinch_corpus::source("termination_regressions", "an_i64_byte_count_bounds_a_wrapping_index");
    match crate::common::source_frontend::check_sources(source, "i64-byte-count.cinch") {
        Ok(()) => {}
        Err(e) => panic!("i64-byte-count: expected the module to check, got: {e}"),
    }
}

// --------------------------- round four: the vocabulary is read by identity

#[test]
fn a_module_s_own_byte_count_carries_no_machine_bound() {
    // This `bytes-len-i64` is the module's own function, not the base
    // library's byte count. Reading it by its spelling stated
    // `bytes-len x <= 2^63 - 1` beside the guard `2^63 - 1 < bytes-len x`,
    // a contradiction that proved any recursion, and `walk 0 3` loops.
    rejects(
        "own-bytes-len-i64",
        common::cinch_corpus::source("termination_regressions", "a_module_s_own_byte_count_carries_no_machine_bound"),
        "termination proof failed",
    );
}

#[test]
fn a_module_s_own_length_name_is_not_the_length_measure() {
    // This local function returns a signed value. For x = -1 the guard
    // holds forever. Treating it as a builtin length would hide the call.
    rejects(
        "own-bytes-length",
        common::cinch_corpus::source("termination_regressions", "a_module_s_own_length_name_is_not_the_length_measure"),
        "termination proof failed",
    );
}

#[test]
fn a_module_s_own_not_is_not_negation() {
    // A top-level `not` shadows the prelude's, and this one is the identity.
    // Read as negation, the else branch knew `i < n`, but `walk 3 5` takes
    // that branch with `i >= n` and climbs forever.
    rejects(
        "own-not",
        common::cinch_corpus::source("termination_regressions", "a_module_s_own_not_is_not_negation"),
        "termination proof failed",
    );
}

#[test]
fn a_module_s_own_comparison_name_states_no_guard_fact() {
    // Every base comparison is spelled `lt-<carrier>`, but this `lt-any` is
    // the module's own predicate and always holds. Read as `<`, it supplied
    // the bound `i < n` the step needs.
    rejects(
        "own-lt-prefix",
        common::cinch_corpus::source("termination_regressions", "a_module_s_own_comparison_name_states_no_guard_fact"),
        "termination proof failed",
    );
}

#[test]
fn a_module_s_own_conversion_name_is_not_the_identity() {
    // This `nat-to-int` ignores its argument. Read as the value-preserving
    // conversion, the measure `5 - nat-to-int i` was `5 - i` and the guard
    // bounded it, but the guard is `0 < 5` at every `i`.
    rejects(
        "own-conversion",
        common::cinch_corpus::source("termination_regressions", "a_module_s_own_conversion_name_is_not_the_identity"),
        "must be an integer arithmetic expression",
    );
}

#[test]
fn a_name_ending_in_sub_is_not_subtraction() {
    // The old reader took every `*-sub` name for the exact difference. Two
    // clauses keep this helper from being unfolded, and it returns its first
    // argument, so `walk 1` never moves.
    rejects(
        "suffix-sub",
        common::cinch_corpus::source("termination_regressions", "a_name_ending_in_sub_is_not_subtraction"),
        "not a decidable arithmetic expression",
    );
}

// ------------------------------------------- non-negativity of a measure

#[test]
fn a_mixed_sort_sum_keeps_its_non_negative_obligation() {
    // `i + j` adds a `Nat` and an `Int`, and a measure is not type-checked,
    // so its first operand's sort says nothing about the sum: at `j = -1 - i`
    // it is negative. The floor `i + j >= 0` is owed at every recursive call
    // and nothing here proves it. Taking the sort from `i` skipped it and
    // accepted `walk 0 0`, which counts `j` down forever.
    let source = common::cinch_corpus::source("termination_regressions", "a_mixed_sort_sum_keeps_its_non_negative_obligation");
    match crate::common::source_frontend::check_sources(source, "mixed-sort-sum.cinch") {
        Ok(()) => panic!("mixed-sort-sum: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("not provably non-negative")
                || e.contains("could not prove `#[decreases(i + j)]` decreases on every recursive call in `walk`"),
            "mixed-sort-sum: error {e:?} does not name the missing floor"
        ),
    }
}

// ------------------------------------------------- the sort of an alias

#[test]
fn a_difference_is_never_a_nat() {
    // `nat-to-int i - 5` is an `Int` difference, negative for `i < 5`. The
    // reader drops the conversion and reads `i - 5`; taking the sort of its
    // first operand made `m` a `Nat`, which contradicted the guard `m < 0`
    // and proved `walk 0` terminating, though it never moves.
    let source = common::cinch_corpus::source("termination_regressions", "a_difference_is_never_a_nat");
    match crate::common::source_frontend::check_sources(source, "difference-sort.cinch") {
        Ok(()) => panic!("difference-sort: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("termination proof failed")
                || e.contains("could not prove `#[decreases(i)]` decreases on every recursive call in `walk`"),
            "difference-sort: error {e:?} does not name the termination failure"
        ),
    }
}

#[test]
fn a_declared_result_type_outranks_the_arithmetic_sort() {
    // The sum of two `Nat`s is a `Nat`, but `wrapping-add-i64` returns an
    // `I64`, and past the maximum word the sum wraps negative: `walk (2^63 -
    // 1) 1` binds `k = -2^63` and loops. The arithmetic reading is the value
    // only under its range side, so the declared result type gives `k` its
    // sort.
    let source = common::cinch_corpus::source("termination_regressions", "a_declared_result_type_outranks_the_arithmetic_sort");
    match crate::common::source_frontend::check_sources(source, "declared-result-sort.cinch") {
        Ok(()) => panic!("declared-result-sort: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("termination proof failed")
                || e.contains("could not prove `#[decreases(n)]` decreases on every recursive call in `walk`"),
            "declared-result-sort: error {e:?} does not name the termination failure"
        ),
    }
}

#[test]
fn a_signed_count_difference_is_not_a_nat() {
    // `bytes-len-i64 b - i` is negative once `i` passes the length, and
    // `skip (bytes-new 4) 10` then sticks at `i = 10`. Read as a `Nat`, the
    // alias contradicted the guard `k < 0` and this loop needed no
    // annotation to pass.
    let source = common::cinch_corpus::source("termination_regressions", "a_signed_count_difference_is_not_a_nat");
    match crate::common::source_frontend::check_sources(source, "signed-count-difference.cinch") {
        Ok(()) => panic!("signed-count-difference: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("not proved terminating"),
            "signed-count-difference: error {e:?} does not name the termination failure"
        ),
    }
}

// ----------------------------------- callee postconditions, round two

#[test]
fn a_result_refinement_that_never_names_its_binder_states_nothing() {
    // `{ r: Nat | i < 5 }` says nothing about `r`. The callee's check used to
    // read it as a bound on its result (`0 < 5` holds of `f i = 0`), so
    // `i < 5` was never checked, and reading it at the call as a fact about
    // the argument let `walk 0` climb forever under the measure `5 - i`. The
    // declaration is now refused outright, before any body is checked.
    let source = common::cinch_corpus::source("termination_regressions", "a_result_refinement_that_never_names_its_binder_states_nothing");
    match crate::common::source_frontend::check_sources(source, "binder-free-refinement.cinch") {
        Ok(()) => panic!("binder-free-refinement: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("must mention the refined binder"),
            "binder-free-refinement: error {e:?} does not name the declaration rule"
        ),
    }
}

#[test]
fn a_result_refinement_binder_may_not_be_a_parameter() {
    // The second parameter's refinement keeps the arrows dependent, so the
    // result predicate `n < 5` names the parameter `n`, and `pred_binder`'s
    // fallback made that same `n` the refined value. Substituting the
    // argument for both stated `i < 5` at the call, a bound the callee never
    // proved. The declaration is now refused outright.
    let source = common::cinch_corpus::source("termination_regressions", "a_result_refinement_binder_may_not_be_a_parameter");
    match crate::common::source_frontend::check_sources(source, "parameter-binder-refinement.cinch") {
        Ok(()) => panic!("parameter-binder-refinement: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("must mention the refined binder"),
            "parameter-binder-refinement: error {e:?} does not name the declaration rule"
        ),
    }
}

#[test]
fn a_trusted_foreign_contract_proves_no_termination() {
    // `labs` is a C function whose refined result is only an assumption the
    // build manifest records (`#[trust-contract]`); nothing checked `i < r`.
    // The real `labs 5` is `5`, so `walk 10 5` never moves. A totality claim
    // must not rest on such a contract, so the measure has no step.
    let source = common::cinch_corpus::source("termination_regressions", "a_trusted_foreign_contract_proves_no_termination");
    match crate::common::source_frontend::check_sources(source, "trusted-foreign-contract.cinch") {
        Ok(()) => panic!("trusted-foreign-contract: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("termination proof failed")
                || e.contains("could not prove `#[decreases(n - i)]` decreases on every recursive call in `walk`"),
            "trusted-foreign-contract: error {e:?} does not name the termination failure"
        ),
    }
}

// ------------------------------------------------- case arms with guards

#[test]
fn a_guarded_literal_arm_excludes_nothing() {
    // When `stop n` is false the `0` arm does not match, and `n = 0` falls
    // through to `k`. Excluding the literal anyway gave that arm `k /= 0`,
    // which discharged the clamp's `1 <= k`, but `minus 0 1` is `0` and
    // `f 0` never returns.
    rejects(
        "guarded-literal-arm",
        common::cinch_corpus::source("termination_regressions", "a_guarded_literal_arm_excludes_nothing"),
        "termination proof failed",
    );
}

// ------------------------------------- the size-change fallback's vocabulary

#[test]
fn a_module_s_own_nat_sub_is_no_size_change() {
    // With no annotation the size-change fallback reads the recursion. This
    // `nat-sub` is the module's own and returns its first argument; read by
    // its spelling as the base subtraction, `nat-sub n 1` was a strict
    // descent and `walk 1` passed, though it never moves.
    rejects(
        "own-nat-sub-sct",
        common::cinch_corpus::source("termination_regressions", "a_module_s_own_nat_sub_is_no_size_change"),
        "not proved terminating",
    );
}

#[test]
fn a_module_s_own_nat_div_is_no_size_change() {
    // The same for division: under the guard `0 < n` the base `nat-div n 2`
    // halves `n`, but this one returns `n` unchanged.
    rejects(
        "own-nat-div-sct",
        common::cinch_corpus::source("termination_regressions", "a_module_s_own_nat_div_is_no_size_change"),
        "not proved terminating",
    );
}

// ------------------------------------------- the instance a method runs

#[test]
fn a_user_instance_s_plus_is_not_arithmetic() {
    // The base defines `Add` only at `Nat` and `Int`, so this module may
    // give `U64` one, and its `+` ignores the step. The name `+` resolves to
    // the base method, but the call dispatches through this instance, so
    // `i + 1` is no step and `walk 10 0` never moves.
    let source = common::cinch_corpus::source("termination_regressions", "a_user_instance_s_plus_is_not_arithmetic");
    match crate::common::source_frontend::check_sources(source, "user-add-instance.cinch") {
        Ok(()) => panic!("user-add-instance: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("termination proof failed")
                || e.contains("could not prove `#[decreases(n - i)]` decreases on every recursive call in `walk`"),
            "user-add-instance: error {e:?} does not name the termination failure"
        ),
    }
}

#[test]
fn a_user_instance_s_minus_is_no_size_change() {
    // The same through the size-change fallback: with no annotation, `n - 1`
    // read as the base subtraction was a strict descent, but this `Sub U64`
    // instance returns `n`.
    let source = common::cinch_corpus::source("termination_regressions", "a_user_instance_s_minus_is_no_size_change");
    match crate::common::source_frontend::check_sources(source, "user-sub-instance.cinch") {
        Ok(()) => panic!("user-sub-instance: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("not proved terminating"),
            "user-sub-instance: error {e:?} does not name the termination failure"
        ),
    }
}

#[test]
fn a_with_supplied_wrapping_instance_reads_as_its_intrinsic() {
    // The base's `WrappingSubI64: Sub I64` is defined as `(-) x y =
    // wrapping-sub-i64 x y`, so a `with (sub = WrappingSubI64)` supply makes
    // the operator mean that intrinsic: the call reads as `wrapping-sub-i64`,
    // exact under the guard `1 <= n` the branch supplies, and the loop is a
    // real countdown. This is the accepted half of the dictionary-selected
    // reading; the refused half is a module's own instance
    // (`a_user_instance_s_plus_is_not_arithmetic`).
    let source = common::cinch_corpus::source("termination_regressions", "a_with_supplied_wrapping_instance_reads_as_its_intrinsic");
    match crate::common::source_frontend::check_sources(source, "with-supplied-wrapping.cinch") {
        Ok(()) => {}
        Err(e) => panic!("with-supplied-wrapping: expected the module to check, got: {e}"),
    }
}

#[test]
fn a_with_supplied_wrapping_instance_still_needs_its_side_condition() {
    // The same supply, but the step runs under a guard that does not bound
    // it: `lt-i64 n 100` gives no `1 <= n`, so the wrapping subtraction's
    // exactness side is unproved and the decrement has no reading. A
    // dictionary-supplied instance grants the intrinsic's meaning, never a
    // reading free of the intrinsic's side conditions.
    let source = common::cinch_corpus::source("termination_regressions", "a_with_supplied_wrapping_instance_still_needs_its_side_condition");
    match crate::common::source_frontend::check_sources(source, "with-supplied-wrapping-refused.cinch") {
        Ok(()) => panic!("with-supplied-wrapping-refused: expected the module to be refused"),
        Err(e) => assert!(
            e.contains("truncating step whose exactness")
                || e.contains("could not prove `#[decreases(n)]` decreases on every recursive call in `walk`"),
            "with-supplied-wrapping-refused: expected the unproved decrement to fail the measure, got {e:?}"
        ),
    }
}

#[test]
fn a_rebound_measure_variable_drops_its_stale_alias_equations() {
    // `let m = n + 1` records `m == n + 1`, and the inner `let n = m - 10`
    // rebinds `n`. The alias equations name the same variable the hypothesis
    // does, so the rebinding must rewrite them too: left stale, the step
    // resolution substituted through the cycle (`m -> n + 1 -> m - 9 -> ...`)
    // and "proved" `m - 36 < n` from the correct `m == n + 1`, accepting
    // `walk 20 -> walk 21 -> ...` forever.
    rejects(
        "shadow-stale-alias-equation",
        common::cinch_corpus::source("termination_regressions", "a_rebound_measure_variable_drops_its_stale_alias_equations"),
        "termination proof failed",
    );
}

#[test]
fn a_rebound_measure_variable_keeps_a_real_descent() {
    // The same rebinding shape, but the step really descends: the inner
    // `let k = m - 1` is a genuine countdown, so the loop is total. This is
    // the positive half of the stale-alias rule, and it must not be lost to
    // the fix.
    accepts(
        "shadow-real-descent",
        common::cinch_corpus::source("termination_regressions", "a_rebound_measure_variable_keeps_a_real_descent"),
    );
}

// ---------------------------------------- top-level lambda values

#[test]
fn a_top_level_lambda_value_reads_the_lambdas_parameters() {
    // `va = \n -> ...` records no pattern arity, so a call into it from a
    // mutual group carried more arguments than the definition's own arity and
    // the size-change check gave up with an arity complaint. The value is that
    // lambda: its parameters are the definition's, so the group is read as the
    // real call cycle it is and refused for the actual reason.
    rejects(
        "top-lambda-mutual-descent",
        common::cinch_corpus::source("termination_regressions", "a_top_level_lambda_value_reads_the_lambdas_parameters"),
        "mutually recursive definitions",
    );
}

#[test]
fn a_top_level_lambda_value_that_descends_nowhere_is_refused() {
    // The single-definition spelling of the same arity rule: the lambda's
    // parameter is the definition's, so the self-loop is read and refused.
    rejects(
        "top-lambda-single-loop",
        common::cinch_corpus::source("termination_regressions", "a_top_level_lambda_value_that_descends_nowhere_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_top_level_lambda_value_that_does_not_descend_is_refused() {
    // Reading the lambda's parameters must not turn the arity fix into a
    // proof: this loop applies its own parameter unchanged at the same size.
    rejects(
        "top-lambda-self-loop",
        common::cinch_corpus::source("termination_regressions", "a_top_level_lambda_value_that_does_not_descend_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_partial_application_of_a_top_level_lambda_value_is_refused() {
    // The lambda takes one parameter; a call that supplies fewer arguments
    // than that arity is a partial application, not a full call, and it
    // descends nowhere.
    // `va n` under a two-parameter lambda supplies one argument to a
    // one-parameter call, so the refusal here is the type, not the arity.
    rejects(
        "top-lambda-partial-application",
        common::cinch_corpus::source("termination_regressions", "a_partial_application_of_a_top_level_lambda_value_is_refused"),
        "type mismatch: expected (Nat -> Int), got Int",
    );
}

// --------------------------------------- eager value cycles

#[test]
fn an_eager_self_referencing_value_is_named_as_an_eager_cycle() {
    // A nullary value that reads itself outside any lambda loops while it
    // initializes. The refusal names the eager reference cycle rather than
    // reporting a termination failure of a `spec`/`proof` definition.
    rejects(
        "eager-value-self",
        common::cinch_corpus::source("termination_regressions", "an_eager_self_referencing_value_is_named_as_an_eager_cycle"),
        "is part of an eager reference cycle",
    );
}

#[test]
fn a_runtime_spin_does_not_claim_to_be_a_spec_definition() {
    // A runtime definition that fails its termination check is refused as a
    // runtime definition. The message must not call it a `spec`/`proof`
    // definition, which it is not.
    rejects(
        "runtime-spin-wording",
        common::cinch_corpus::source("termination_regressions", "a_runtime_spin_does_not_claim_to_be_a_spec_definition"),
        "is not proved terminating",
    );
}

#[test]
fn a_runtime_spin_is_never_described_as_a_spec() {
    // The same refusal must not mention the logical fragment's wording.
    let source = common::cinch_corpus::source("termination_regressions", "a_runtime_spin_is_never_described_as_a_spec");
    match check(source) {
        Ok(()) => panic!("runtime-spin-wording-absent: expected the module to be refused"),
        Err(error) => assert!(
            !error.contains("`spec`/`proof` definition"),
            "runtime-spin-wording-absent: error {error:?} calls a runtime definition a `spec`/`proof` definition"
        ),
    }
}

#[test]
fn a_spec_still_says_it_is_a_spec_definition() {
    // The logical wording stays where it belongs.
    rejects(
        "spec-wording",
        common::cinch_corpus::source("termination_regressions", "a_spec_still_says_it_is_a_spec_definition"),
        "is a `spec`/`proof` definition and must terminate",
    );
}

// ---------------------------------- non-call recursive references

#[test]
fn a_recursive_value_passed_as_an_argument_is_a_cycle() {
    // `fa` and `fb` are mutually recursive, and `fb` reaches `fa` only by
    // being passed to `apply`. A reference that is not the head of a call
    // still reaches the definition, so the cycle must be refused.
    rejects(
        "non-call-peer-reference",
        common::cinch_corpus::source("termination_regressions", "a_recursive_value_passed_as_an_argument_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_recursive_value_aliased_by_a_let_is_a_cycle() {
    // `let g = vb` holds the reference; applying `g` runs `vb`, which calls
    // back. The alias must not hide the cycle.
    rejects(
        "let-alias-peer-reference",
        common::cinch_corpus::source("termination_regressions", "a_recursive_value_aliased_by_a_let_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_recursive_value_stored_in_a_tuple_field_is_a_cycle() {
    // A tuple field holds the reference; a cycle that turns on the field is
    // still a cycle.
    rejects(
        "tuple-field-peer-reference",
        common::cinch_corpus::source("termination_regressions", "a_recursive_value_stored_in_a_tuple_field_is_a_cycle"),
        "not proved terminating",
    );
}

// ------------------------------ structural combinators by identity

#[test]
fn a_user_classes_map_is_not_a_structural_combinator() {
    // Any class may declare `map`. This one's `map` applies the function to a
    // value it already had, without descending, so the recursion below never
    // gets smaller and must be refused.
    rejects(
        "user-class-map-not-structural",
        common::cinch_corpus::source("termination_regressions", "a_user_classes_map_is_not_a_structural_combinator"),
        "is a `spec`/`proof` definition and must terminate",
    );
}

#[test]
fn a_user_classes_map_that_descends_nothing_is_refused_for_a_runtime_definition_too() {
    // The same shape without `spec`: a runtime definition must also be
    // refused, and named as a runtime definition.
    rejects(
        "user-class-map-runtime",
        common::cinch_corpus::source("termination_regressions", "a_user_classes_map_that_descends_nothing_is_refused_for_a_runtime_definition_too"),
        "not proved terminating",
    );
}

// ------------------------------------------ local letrec groups

#[test]
fn a_local_letrec_self_loop_is_refused() {
    // A local `letrec` member's recursion is a real loop. It used to be
    // invisible to the reader, which only walked the definition's body.
    rejects(
        "local-letrec-self-loop",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_self_loop_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_local_letrec_self_loop_inside_a_spec_is_refused() {
    // The logical path checks the definition's own body; a loop hidden in a
    // local `letrec` group would still inhabit a `Prop`, so the group is
    // checked there too.
    rejects(
        "local-letrec-spec-loop",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_self_loop_inside_a_spec_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_local_letrec_member_descending_structurally_is_admitted() {
    // The positive half: a group member that really descends stays admitted.
    accepts(
        "local-letrec-structural",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_member_descending_structurally_is_admitted"),
    );
}

#[test]
fn a_local_letrec_member_reaching_the_enclosing_definition_is_refused() {
    // A group member that calls the enclosing definition at the same size is
    // a cycle through the group. The enclosing definition supplies its own
    // lambda's parameter as the argument, so the call passes a full telescope
    // and descends nowhere.
    rejects(
        "local-letrec-into-enclosing",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_member_reaching_the_enclosing_definition_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_local_letrec_member_that_only_passes_the_value_is_still_checked() {
    // A group member that holds a reference to the enclosing definition and
    // never calls it is admitted: the group check reads calls, and a stored
    // reference is not one.
    accepts(
        "local-letrec-stored-reference",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_member_that_only_passes_the_value_is_still_checked"),
    );
}

// ---------------------------------------- method dispatch back edges

#[test]
fn a_call_back_through_a_user_instance_is_a_cycle() {
    // `run` is a class method, and this instance's `run` calls `helper`,
    // which calls `run` again. A method call dispatches to the selected
    // instance's unit, so the back edge through it closes a real cycle.
    rejects(
        "instance-method-back-edge",
        common::cinch_corpus::source("termination_regressions", "a_call_back_through_a_user_instance_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_method_call_that_descends_is_still_admitted() {
    // The positive half: an instance method whose recursion descends over
    // its own argument is a structural cycle and stays admitted. The edge is
    // read, and it descends.
    accepts(
        "instance-method-descends",
        common::cinch_corpus::source("termination_regressions", "a_method_call_that_descends_is_still_admitted"),
    );
}

// ------------------- dispatch edges keyed and resolved at solve time (F1)

#[test]
fn a_method_call_whose_instance_is_only_known_at_solve_time_is_a_cycle() {
    // `Run ?lit` carries a free metavariable while the body is walked, so the
    // walk resolves no instance and records no site. The literal's type is
    // fixed only when wants solve, which is after the walk: the solve-time
    // edge must therefore join the graph under the same key every other row
    // uses, or the cycle is cut and the program is accepted.
    rejects(
        "dispatch-solve-time-key",
        common::cinch_corpus::source("termination_regressions", "a_method_call_whose_instance_is_only_known_at_solve_time_is_a_cycle"),
        "not proved terminating",
    );
}

// ------------------------------ a method used as a value (F2)

#[test]
fn a_method_value_passed_as_an_argument_is_a_cycle() {
    // `run` is passed to `apply` rather than called here, so the walk sees a
    // bare `DictProj`. It still reaches the instance's unit: whatever holds
    // the method can apply it, and the cycle through `helper` must be refused.
    rejects(
        "dispatch-method-value",
        common::cinch_corpus::source("termination_regressions", "a_method_value_passed_as_an_argument_is_a_cycle"),
        "not proved terminating",
    );
}

// --------------------------------- letrec sibling calls (F3)

#[test]
fn a_local_letrec_sibling_cycle_is_refused() {
    // `ping` calls `pong` and `pong` calls `ping`: neither is the enclosing
    // definition, so only the group's own nodes carry the cycle.
    rejects(
        "letrec-sibling-cycle",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_sibling_cycle_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_local_letrec_member_passed_as_a_value_is_a_cycle() {
    // The member is referenced as a value (`apply go n`), not called at this
    // site, so the reference must still record an edge.
    rejects(
        "letrec-member-value",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_member_passed_as_a_value_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_local_letrec_member_that_captures_is_still_admitted() {
    // The member reads an enclosing parameter, so its self-call carries that
    // captured word before its own argument. The capture prefix is stripped,
    // and the structural descent is read: the loop is total.
    accepts(
        "letrec-capture-admitted",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_member_that_captures_is_still_admitted"),
    );
}

// --------------------- a propagated dictionary's back edge (F5)

#[test]
fn a_method_call_through_a_propagated_dictionary_is_a_cycle() {
    // `poly` takes the `Run` dictionary from its caller, and the instance's
    // own `run` calls `poly`. The supply site is where the definition reaches
    // the instance's method, so the back edge is a cycle.
    rejects(
        "dispatch-propagated-dictionary",
        common::cinch_corpus::source("termination_regressions", "a_method_call_through_a_propagated_dictionary_is_a_cycle"),
        "not proved terminating",
    );
}

// -------- a wrapping I64 countdown wraps for negatives and diverges

#[test]
fn an_unguarded_wrapping_i64_countdown_in_a_local_member_is_refused() {
    // `wrapping-sub-i64 k 1` underflows at `k = minBound`, so a member that
    // steps by it never reaches zero from a negative argument. The guard is
    // written so it cannot bound the step.
    rejects(
        "letrec-wrapping-i64-countdown",
        common::cinch_corpus::source("termination_regressions", "an_unguarded_wrapping_i64_countdown_in_a_local_member_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn a_mutual_local_group_stepping_a_wrapping_i64_is_refused() {
    // The same divergence spread over two members.
    rejects(
        "letrec-wrapping-i64-mutual",
        common::cinch_corpus::source("termination_regressions", "a_mutual_local_group_stepping_a_wrapping_i64_is_refused"),
        "not proved terminating",
    );
}

// ---- a dictionary forwarded through a chain of definitions

#[test]
fn a_dictionary_forwarded_through_two_definitions_is_a_cycle() {
    // `Run_T.run` supplies the `Run T` dictionary to `poly`, which forwards it
    // to `poly2`, which dispatches `run` through it. The summary has to follow
    // the forwarded binder, or the chain from the instance back to itself is
    // invisible.
    rejects(
        "dispatch-forwarded-chain",
        common::cinch_corpus::source("termination_regressions", "a_dictionary_forwarded_through_two_definitions_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_local_letrec_member_calling_out_to_a_mutual_helper_is_a_cycle() {
    // The member's call to `other` is the definition's call: a descent on the
    // body's own `other q` must not hide the member's `other k`.
    rejects(
        "letrec-member-outside-mutual",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_member_calling_out_to_a_mutual_helper_is_a_cycle"),
        "not proved terminating",
    );
}

// ---- an instance reached through its own sub-dictionary

#[test]
fn a_method_reached_through_an_instance_sub_dictionary_is_a_cycle() {
    // `Run (List a)` is given `Run a` and its `run` dispatches `run` on an
    // element, while `Run_T.run` hands itself to `poly`, which wraps an
    // element and dispatches through `Run (List a)`. The sub-dictionary is
    // resolved before lowering, so the cycle is read even though no separate
    // `Run_List` unit is emitted.
    rejects(
        "dispatch-sub-dictionary",
        common::cinch_corpus::source("termination_regressions", "a_method_reached_through_an_instance_sub_dictionary_is_a_cycle"),
        "not proved terminating",
    );
}

// ---- a helper that rewraps its argument before dispatching

#[test]
fn a_helper_that_rewraps_its_argument_before_dispatch_is_a_cycle() {
    // `poly` passes `Ps p` to `run`, not `p`: the argument grows, so the
    // dispatch edge is not an identity mapping and the cycle has no descent.
    // An identity relation assumed by position would wrongly accept this.
    rejects(
        "dispatch-rewrap-argument",
        common::cinch_corpus::source("termination_regressions", "a_helper_that_rewraps_its_argument_before_dispatch_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_dictionary_helper_that_swaps_descending_and_non_descending_args_is_a_cycle() {
    // `swap-args x a b` passes `a` (`q < p`) into `run2`'s unused 3rd arg
    // and `b` (`Ps p`, growing!) into `run2`'s scrutinized 2nd arg.
    // Flattening origins across arguments would bleed `q < p` into the
    // 2nd arg and falsely admit this diverging recursion.
    rejects(
        "dispatch-swap-args-cycle",
        common::cinch_corpus::source("termination_regressions", "a_dictionary_helper_that_swaps_descending_and_non_descending_args_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_dictionary_helper_that_permutes_args_matching_callee_descent_is_admitted() {
    // `swap-args x a b = run2 x b a`: caller passes `(t, n, q)` where `q < p`.
    // Composition maps caller col 2 (`q`) -> callee col 2 (`b`) -> method col 1 (`p`),
    // giving strict descent on `p`.
    accepts(
        "dispatch-swap-args-admitted",
        common::cinch_corpus::source("termination_regressions", "a_dictionary_helper_that_permutes_args_matching_callee_descent_is_admitted"),
    );
}

#[test]
fn a_forwarded_dictionary_wrapper_that_grows_or_swaps_args_is_a_cycle() {
    // `forward-grow` forwards the `Run a` binder to `leaf`, growing the Peano
    // argument on the way; composition must erase descent and refuse the cycle.
    rejects(
        "dispatch-forwarded-grow",
        common::cinch_corpus::source("termination_regressions", "a_forwarded_dictionary_wrapper_that_grows_or_swaps_args_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_transitive_two_level_sub_dictionary_cycle_is_refused() {
    // Two-level sub-dictionary: `Run (List (Box a))` dispatches via `Box`,
    // which dispatches back to `Run_T.run` without descending.
    rejects(
        "dispatch-two-level-subdict-cycle",
        common::cinch_corpus::source("termination_regressions", "a_transitive_two_level_sub_dictionary_cycle_is_refused"),
        "not proved terminating",
    );
}

#[test]
fn repeated_class_constraints_dispatch_distinct_instances_and_catch_second_cycle() {
    // Two `Run` constraints `(Run a, Run b)`: position 0 (`A`) is a leaf,
    // position 1 (`B`) is in the cycle. Position lookup must not collapse both
    // wants onto slot 0.
    rejects(
        "dispatch-repeated-class-second",
        common::cinch_corpus::source("termination_regressions", "repeated_class_constraints_dispatch_distinct_instances_and_catch_second_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_helper_with_one_descending_and_one_non_descending_call_to_same_slot_is_a_cycle() {
    // `both-calls` invokes `run` twice on the same slot: once cleanly (`p`),
    // once growing (`Ps p`). Deduplicating sites by slot alone would keep only
    // the clean site and falsely admit the cycle.
    rejects(
        "dispatch-multi-site-same-slot",
        common::cinch_corpus::source("termination_regressions", "a_helper_with_one_descending_and_one_non_descending_call_to_same_slot_is_a_cycle"),
        "not proved terminating",
    );
}

#[test]
fn a_parameterized_instance_descending_through_sub_dict_is_admitted() {
    accepts(
        "dispatch-param-inst-descending",
        common::cinch_corpus::source("termination_regressions", "a_parameterized_instance_descending_through_sub_dict_is_admitted"),
    );
}

#[test]
fn a_computed_with_dictionary_in_a_cycle_fails_closed() {
    rejects(
        "with-computed-opaque-dict-cycle",
        common::cinch_corpus::source("termination_regressions", "a_computed_with_dictionary_in_a_cycle_fails_closed"),
        "not proved terminating",
    );
}

#[test]
fn calling_a_polymorphic_helper_twice_with_distinct_instances_catches_diverging_second() {
    rejects(
        "distinct-instances-same-callee",
        common::cinch_corpus::source("termination_regressions", "calling_a_polymorphic_helper_twice_with_distinct_instances_catches_diverging_second"),
        "not proved terminating",
    );
}

#[test]
fn foldr_and_foldl_with_excess_cps_arguments_do_not_drop_callback_loops() {
    let base = fixture_base_with_list(&common::cinch_corpus::source("termination_regressions", "foldr_and_foldl_with_excess_cps_arguments_do_not_drop_callback_loops"));
    let mut cases = Cases::on(Base::Custom(&base));
    for (tag, body) in [
        ("foldr-cps-loop", common::cinch_corpus::source("termination_regressions", "foldr_and_foldl_with_excess_cps_arguments_do_not_drop_callback_loops_2")),
        ("foldl-cps-loop", common::cinch_corpus::source("termination_regressions", "foldr_and_foldl_with_excess_cps_arguments_do_not_drop_callback_loops_3")),
    ] {
        let source = common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "foldr_and_foldl_with_excess_cps_arguments_do_not_drop_callback_loops_4"), &[("_n_body", &body)]);
        cases.rejects(tag, &source, "`bad` is not proved terminating");
    }
    let _ = std::fs::remove_dir_all(&base);
    cases.finish();
}

#[test]
fn non_is_fun_letrec_value_knot_and_escaped_closure_loops_are_refused() {
    for (tag, source, needle) in [
        (
            "letrec-box-lam-loop",
            common::cinch_corpus::source("termination_regressions", "non_is_fun_letrec_value_knot_and_escaped_closure_loops_are_refused"),
            "not proved terminating",
        ),
        (
            "letrec-box-tuple-loop",
            common::cinch_corpus::source("termination_regressions", "non_is_fun_letrec_value_knot_and_escaped_closure_loops_are_refused_2"),
            "not proved terminating",
        ),
        (
            "letrec-box-ctor-case-loop",
            common::cinch_corpus::source("termination_regressions", "non_is_fun_letrec_value_knot_and_escaped_closure_loops_are_refused_3"),
            "not proved terminating",
        ),
        (
            "letrec-mkclos-alias-escape",
            common::cinch_corpus::source("termination_regressions", "non_is_fun_letrec_value_knot_and_escaped_closure_loops_are_refused_4"),
            "not proved terminating",
        ),
        (
            "decreases-with-local-letrec-loop",
            common::cinch_corpus::source("termination_regressions", "non_is_fun_letrec_value_knot_and_escaped_closure_loops_are_refused_5"),
            "not proved terminating",
        ),
        (
            "logical-lambda-value-loop",
            common::cinch_corpus::source("termination_regressions", "non_is_fun_letrec_value_knot_and_escaped_closure_loops_are_refused_6"),
            "is a `spec`/`proof` definition and must terminate",
        ),
    ] {
        rejects(tag, source, needle);
    }
}

#[test]
fn logical_lambda_value_descending_structurally_is_admitted() {
    accepts(
        "logical-lambda-value-descending",
        common::cinch_corpus::source("termination_regressions", "logical_lambda_value_descending_structurally_is_admitted"),
    );
}

#[test]
fn over_applied_calls_do_not_strip_leading_arguments_into_descent() {
    for (tag, source, needle) in [
        (
            "over-applied-unit-runtime",
            common::cinch_corpus::source("termination_regressions", "over_applied_calls_do_not_strip_leading_arguments_into_descent"),
            "not proved terminating",
        ),
        (
            "over-applied-unit-spec",
            common::cinch_corpus::source("termination_regressions", "over_applied_calls_do_not_strip_leading_arguments_into_descent_2"),
            "is a `spec`/`proof` definition and must terminate",
        ),
        (
            "over-applied-dict-mutual",
            common::cinch_corpus::source("termination_regressions", "over_applied_calls_do_not_strip_leading_arguments_into_descent_3"),
            "not proved terminating",
        ),
    ] {
        rejects(tag, source, needle);
    }

    // Eta-reduced `map` over-application (`map (bad () (Node ts)) ts`) must not strip `()`.
    let base = fixture_base_with_list(&common::cinch_corpus::source("termination_regressions", "over_applied_calls_do_not_strip_leading_arguments_into_descent_4"));
    let mut cases = Cases::on(Base::Custom(&base));
    cases.rejects(
        "over-applied-map",
        &common::cinch_corpus::source("termination_regressions", "over_applied_calls_do_not_strip_leading_arguments_into_descent_5"),
        "`bad` is not proved terminating",
    );
    let _ = std::fs::remove_dir_all(&base);
    cases.finish();
}

#[test]
fn method_with_own_constraint_still_receives_instance_sub_dictionary() {
    rejects(
        "method-own-constraint-and-subdict",
        common::cinch_corpus::source("termination_regressions", "method_with_own_constraint_still_receives_instance_sub_dictionary"),
        "not proved terminating",
    );
}

#[test]
fn computed_with_dictionary_through_parameterized_instance_fails_closed() {
    rejects(
        "computed-with-param-inst-cycle",
        common::cinch_corpus::source("termination_regressions", "computed_with_dictionary_through_parameterized_instance_fails_closed"),
        "not proved terminating",
    );
}

#[test]
fn emit_ir_preserves_polymorphic_want_resolution() {
    let dir = scratch();
    let base = fixture_base();
    let ok_file = dir.join("Ok.cinch");
    std::fs::write(
        &ok_file,
        common::cinch_corpus::source("termination_regressions", "emit_ir_preserves_polymorphic_want_resolution"),
    )
    .expect("write Ok.cinch");
    let ok_ir = dir.join("Ok.ll");
    let ok_out = Command::new(env!("CARGO_BIN_EXE_cinch"))
        .current_dir(&dir)
        .env("CINCH_BASE", base)
        .env("CINCH_STDLIB", base)
        .args(["emit-ir", ok_file.to_str().unwrap(), "-o", ok_ir.to_str().unwrap()])
        .output()
        .expect("run cinch emit-ir on ok");
    assert!(
        ok_out.status.success(),
        "emit-ir must admit descending polymorphic call across Span/At; stderr:\n{}",
        String::from_utf8_lossy(&ok_out.stderr)
    );

    let bad_file = dir.join("Bad.cinch");
    std::fs::write(
        &bad_file,
        common::cinch_corpus::source("termination_regressions", "emit_ir_preserves_polymorphic_want_resolution_2"),
    )
    .expect("write Bad.cinch");
    let bad_ir = dir.join("Bad.ll");
    let bad_out = Command::new(env!("CARGO_BIN_EXE_cinch"))
        .current_dir(&dir)
        .env("CINCH_BASE", base)
        .env("CINCH_STDLIB", base)
        .args(["emit-ir", bad_file.to_str().unwrap(), "-o", bad_ir.to_str().unwrap()])
        .output()
        .expect("run cinch emit-ir on bad");
    assert!(!bad_out.status.success(), "emit-ir must refuse diverging polymorphic second call");
    let stderr = String::from_utf8_lossy(&bad_out.stderr).replace(&format!("{}/", dir.display()), "");
    if let Some(fault) = refusal_fault(&Outcome::of_failure(&stderr), "definitions `caller` are not proved terminating") {
        panic!("emit-ir-wants: {fault}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mixed_letrec_value_knot_lambda_return_taint_and_memo_knot_are_refused() {
    for (tag, source) in [
        (
            "mixed-is-fun-and-boxed-knot",
            common::cinch_corpus::source("termination_regressions", "mixed_letrec_value_knot_lambda_return_taint_and_memo_knot_are_refused"),
        ),
        (
            "lam-returning-tainted-knot-fn",
            common::cinch_corpus::source("termination_regressions", "mixed_letrec_value_knot_lambda_return_taint_and_memo_knot_are_refused_2"),
        ),
    ] {
        rejects(tag, source, "not proved terminating");
    }

    // 4c: recursive `~` memo knot invoking its own delayed closure
    // (`(demand x) ()`). The closure has to capture the memo cell to reach
    // itself, and a borrow of a memo cell may not outlive the cell's region,
    // so the knot is refused before termination is asked.
    let mut cases = Cases::on(Base::Real);
    cases.rejects(
        "lazy-memo-knot",
        &common::cinch_corpus::source("termination_regressions", "mixed_letrec_value_knot_lambda_return_taint_and_memo_knot_are_refused_3"),
        "region escape: x is captured in a lambda that may outlive region",
    );
    cases.finish();
}

#[test]
fn mutual_cycle_mixing_cancellable_diverges_and_unannotated_helper_is_refused() {
    rejects(
        "mixed-cancellable-diverges-unannotated-jpl",
        common::cinch_corpus::source("termination_regressions", "mutual_cycle_mixing_cancellable_diverges_and_unannotated_helper_is_refused"),
        "participates in a cycle with `#[diverges]`",
    );
}

#[test]
fn delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused() {
    for (tag, source, needle) in [
        (
            "delay-returning-tainted-knot-fn",
            common::cinch_corpus::source("termination_regressions", "delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused"),
            "not proved terminating",
        ),
        (
            "erased-param-knot-fn",
            common::cinch_corpus::source("termination_regressions", "delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused_2"),
            "region escape: a value retains recursive binding `r`",
        ),
        (
            "erased-param-curried-knot-fn",
            common::cinch_corpus::source("termination_regressions", "delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused_3"),
            "region escape: a value retains recursive binding `r`",
        ),
        (
            "direct-thunk-knot-force",
            common::cinch_corpus::source("termination_regressions", "delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused_4"),
            "multiplicity %aff: th must be used at most once",
        ),
        (
            "delay-let-force-tainted-knot-fn",
            common::cinch_corpus::source("termination_regressions", "delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused_5"),
            "not proved terminating",
        ),
        (
            "laterfix-unguarded-force-value",
            common::cinch_corpus::source("termination_regressions", "delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused_6"),
            "clocked `Later k a`",
        ),
        (
            "laterfix-unguarded-force-closure",
            common::cinch_corpus::source("termination_regressions", "delay_and_erased_param_local_knots_and_clocked_later_fix_force_are_refused_7"),
            "clocked `Later k a`",
        ),
    ] {
        rejects(tag, source, needle);
    }
}

#[test]
fn class_method_diverges_cycles_decl_order_and_spawn_dispatch_are_refused() {
    let mut cases = Cases::on(Base::Real);
    // The two class-cycle cases close a `#[diverges]` cycle through an
    // instance method. An instance method cannot carry `#[diverges]` (the
    // attribute does not parse there), so the method is the cycle's one
    // unannotated member and the cycle is refused as such, under `jpl` and
    // inside `timeout` alike.
    for (tag, source, needle) in [
        (
            "pure-diverges-class-cycle-jpl",
            common::cinch_corpus::source("termination_regressions", "class_method_diverges_cycles_decl_order_and_spawn_dispatch_are_refused"),
            "mutually recursive definitions `step` are not proved terminating: participates in a cycle with `#[diverges]` `f`",
        ),
        (
            "pure-diverges-class-cycle-timeout",
            common::cinch_corpus::source("termination_regressions", "class_method_diverges_cycles_decl_order_and_spawn_dispatch_are_refused_2"),
            "mutually recursive definitions `step` are not proved terminating: participates in a cycle with `#[diverges]` `f`",
        ),
        (
            "decl-order-cancellable-calling-unannotated-helper-then-uncancellable",
            common::cinch_corpus::source("termination_regressions", "class_method_diverges_cycles_decl_order_and_spawn_dispatch_are_refused_3"),
            "cannot run `Main.f` inside `with-background`: `Main.f` reaches uncancellable `#[diverges]`",
        ),
        (
            "with-background-direct-instance-method-uncancellable-diverges",
            common::cinch_corpus::source("termination_regressions", "class_method_diverges_cycles_decl_order_and_spawn_dispatch_are_refused_4"),
            "cannot run `Main.Div_T.div-m` inside `with-background`: `Main.Div_T.div-m` reaches uncancellable `#[diverges]`",
        ),
        (
            "timeout-polymorphic-helper-instance-method-uncancellable-diverges",
            common::cinch_corpus::source("termination_regressions", "class_method_diverges_cycles_decl_order_and_spawn_dispatch_are_refused_5"),
            "cannot run `Main.Div_T.div-m` inside `timeout`: `Main.Div_T.div-m` reaches uncancellable `#[diverges]`",
        ),
        (
            "caller-polymorphic-with-background-wrapper-instance-method-diverges",
            common::cinch_corpus::source("termination_regressions", "class_method_diverges_cycles_decl_order_and_spawn_dispatch_are_refused_6"),
            "cannot run `Main.Div_T.div-m` inside `with-background`: `Main.Div_T.div-m` reaches uncancellable `#[diverges]`",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }
    cases.finish();
}

#[test]
fn round5_join_mkclos_knots_and_skolem_region_escape_are_refused() {
    for (tag, source, needle) in [
        (
            "join-jump-fallback-knot",
            common::cinch_corpus::source("termination_regressions", "round5_join_mkclos_knots_and_skolem_region_escape_are_refused"),
            "not proved terminating",
        ),
        (
            "mkclos-env-capture-knot",
            common::cinch_corpus::source("termination_regressions", "round5_join_mkclos_knots_and_skolem_region_escape_are_refused_2"),
            "not proved terminating",
        ),
        (
            "laterfix-flex-clock-skolem-escape",
            common::cinch_corpus::source("termination_regressions", "round5_join_mkclos_knots_and_skolem_region_escape_are_refused_3"),
            "quantified annotation parameter escapes into a captured binding",
        ),
        (
            "laterfix-knot",
            common::cinch_corpus::source("termination_regressions", "round5_join_mkclos_knots_and_skolem_region_escape_are_refused_4"),
            "not proved terminating",
        ),
        (
            "perform-handle-knot",
            common::cinch_corpus::source("termination_regressions", "round5_join_mkclos_knots_and_skolem_region_escape_are_refused_5"),
            "not proved terminating",
        ),
        (
            "effrow-region-skolem-escape",
            common::cinch_corpus::source("termination_regressions", "round5_join_mkclos_knots_and_skolem_region_escape_are_refused_6"),
            "the polymorphic type variable `r` would escape its `forall` (through (Unit -> [Cancel r] Unit))",
        ),
    ] {
        rejects(tag, source, needle);
    }
}

#[test]
fn round5_diverges_local_letrec_cancellable_scopes_and_sct_guards() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "diverges-unguarded-local-letrec-with-background",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        // Under `jpl` a local `letrec` is refused as an allocation (D114)
        // before its divergence is judged.
        (
            "diverges-unguarded-local-letrec-jpl",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_2"),
            "the `jpl` profile admits no allocation outside initialization (decision D114): a `letrec` fixpoint box is constructed under a closure here",
        ),
        (
            "let-bound-closure-into-with-background",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_3"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "let-bound-closure-into-spawn",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_4"),
            "cannot run `Main.spin` inside `spawn`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "cancellable-diverges-caller-with-background-poly",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_5"),
            "cannot run `Main.Div_T.div-m` inside `with-background`: `Main.Div_T.div-m` reaches uncancellable `#[diverges]`",
        ),
        (
            "sct-record-proj-conflation",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_6"),
            "not proved terminating",
        ),
        (
            "sct-fake-eq-nat-with-override",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_7"),
            "not proved terminating",
        ),
        (
            "sct-fake-sub-nat-with-override",
            common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_8"),
            "not proved terminating",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    // Positive control: `#[diverges]` with a local `letrec` that polls `Cancel` inside the loop.
    cases.accepts("diverges-guarded-local-letrec-ok", &common::cinch_corpus::source("termination_regressions", "round5_diverges_local_letrec_cancellable_scopes_and_sct_guards_9"));
    cases.finish();
}

#[test]
fn round6_diverges_value_knot_case_hof_cancellable_and_canonical_not() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "diverges-value-knot-with-background",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        // As in round5: `jpl` refuses the `letrec` box itself (D114).
        (
            "diverges-value-knot-jpl",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_2"),
            "the `jpl` profile admits no allocation outside initialization (decision D114): a `letrec` fixpoint box is constructed under a closure here",
        ),
        (
            "case-bound-closure-into-with-background",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_3"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "case-bound-closure-into-timeout",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_4"),
            "cannot run `Main.spin` inside `timeout`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "case-int-closure-into-spawn",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_5"),
            "cannot run `Main.spin` inside `spawn`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "let-lambda-beta-into-with-background",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_6"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "top-level-hof-into-with-background",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_7"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "top-level-hof-method-dispatch-concrete",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_8"),
            "cannot run `Main.Div_T.div-m` inside `with-background`: `Main.Div_T.div-m` reaches uncancellable `#[diverges]`",
        ),
        (
            "top-level-hof-method-dispatch-poly",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_9"),
            "cannot run `Main.Div_T.div-m` inside `spawn`: `Main.Div_T.div-m` reaches uncancellable `#[diverges]`",
        ),
        (
            "sct-user-defined-not-identity",
            common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_10"),
            "not proved terminating",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    // Positive control: top-level HOF calling a total closure in `with-background` must pass.
    cases.accepts("top-level-hof-with-background-total-ok", &common::cinch_corpus::source("termination_regressions", "round6_diverges_value_knot_case_hof_cancellable_and_canonical_not_11"));
    cases.finish();
}

#[test]
fn round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "method-hof-with-background",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "hof-subdict-method-dispatch",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_2"),
            "cannot run `Main.Inner_Bad.inner-m` inside `with-background`: `Main.Inner_Bad.inner-m` reaches uncancellable `#[diverges]`",
        ),
        (
            "letrec-hof-member-with-background",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_3"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "curried-local-lam-with-background",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_4"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "let-before-lam-hof-with-background",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_5"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "erased-param-hof-with-background",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_6"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "hof-as-arg-apply-to-spin",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_7"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "record-field-hof-with-background",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_8"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "sct-user-defined-tuple-ctor",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_9"),
            "not proved terminating",
        ),
        (
            "idx-tyfamily-skolem-escape",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_10"),
            "the polymorphic type variable `a` would escape its `forall` (through V (Main.Rank a))",
        ),
        (
            "row-param-skolem-escape",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_11"),
            "the polymorphic type variable `e` would escape its `forall` (through (Unit -> [..e] Unit))",
        ),
        (
            "bind-row-region-skolem-escape",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_12"),
            "the polymorphic effect/region variable `r` would escape its `forall` (through [Cancel r])",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    for (tag, source) in [
        (
            "method-hof-total-ok",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_13"),
        ),
        (
            "erased-param-hof-total-ok",
            common::cinch_corpus::source("termination_regressions", "round7_method_hof_subdict_letrec_curried_erased_nonzero_and_skolem_escapes_14"),
        ),
    ] {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round8_capture_letrec_hof_args_branching_and_idx_flex_skolems() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "letrec-capture-hof-runner",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems"),
            "diverge",
        ),
        (
            "letrec-capture-partial-hof-arg",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_2"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "partial-class-method-hof-arg",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_3"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "opaque-class-method-hof-arg",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_4"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "inline-lam-cancellable-arg",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_5"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "partial-inline-lam-cancellable-arg",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_6"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "inline-lam-wrapped-class-method",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_7"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "branching-curried-param-cancellable",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_8"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "branching-case-ctor-hof",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_9"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "idx-meta-skolem-escape",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_10"),
            "the polymorphic type variable `a` would escape its `forall` (through V (Main.Rank a))",
        ),
        (
            "flex-region-promoted-skolem-escape",
            common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_11"),
            "the region/clock variable `r` would escape its `forall`",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    for (tag, source) in [(
        "apply-to-total-inline-lam-ok",
        common::cinch_corpus::source("termination_regressions", "round8_capture_letrec_hof_args_branching_and_idx_flex_skolems_12"),
    )] {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round9_boxed_eta_hof_composition_return_flow_and_safe_controls() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "boxed-inline-lam-cancellable",
            common::cinch_corpus::source("termination_regressions", "scratch"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "inline-lam-poly-hof-arg",
            common::cinch_corpus::source("termination_regressions", "scratch_2"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "eta-reduced-alias-cancellable",
            common::cinch_corpus::source("termination_regressions", "scratch_3"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "let-returned-closure-cancellable",
            common::cinch_corpus::source("termination_regressions", "scratch_4"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "branching-global-fn-cancellable",
            common::cinch_corpus::source("termination_regressions", "scratch_5"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "partial-param-hof-offset",
            common::cinch_corpus::source("termination_regressions", "scratch_6"),
            "diverge",
        ),
        (
            "hof-to-hof-composition",
            common::cinch_corpus::source("termination_regressions", "scratch_7"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "ignore-first-returns-second-bad",
            common::cinch_corpus::source("termination_regressions", "scratch_8"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "forward-declared-pick-second-bad",
            common::cinch_corpus::source("termination_regressions", "scratch_9"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "captured-param-inline-lam-bad",
            common::cinch_corpus::source("termination_regressions", "scratch_10"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    for (tag, source) in [(
        "ignore-first-discarded-cancellable-ok",
        common::cinch_corpus::source("termination_regressions", "scratch_11"),
    )] {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round10_audit_repros_memo_partial_capture_letrec_class_return_and_two_sites() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "memo-app-calls-let-beta",
            common::cinch_corpus::source("termination_regressions", "scratch_12"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "memo-lams-let-beta",
            common::cinch_corpus::source("termination_regressions", "scratch_13"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "memo-lams-letrec-pass",
            common::cinch_corpus::source("termination_regressions", "scratch_14"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "ret-picker-param-call",
            common::cinch_corpus::source("termination_regressions", "scratch_15"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "chained-id-pick-second",
            common::cinch_corpus::source("termination_regressions", "scratch_16"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "partial-pick-first",
            common::cinch_corpus::source("termination_regressions", "scratch_17"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "partial-fn-lt-ret-offset",
            common::cinch_corpus::source("termination_regressions", "scratch_18"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "partial-apply-hof-head-lt-ret",
            common::cinch_corpus::source("termination_regressions", "scratch_19"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "proj-applied-args-boxrec2",
            common::cinch_corpus::source("termination_regressions", "scratch_20"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "wrap-outer-arg-captured-hof",
            common::cinch_corpus::source("termination_regressions", "scratch_21"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "wrap-cap-returned-lam",
            common::cinch_corpus::source("termination_regressions", "scratch_22"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "wrap-rec-ret-captured",
            common::cinch_corpus::source("termination_regressions", "scratch_23"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "class-method-select-fn-return",
            common::cinch_corpus::source("termination_regressions", "scratch_24"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    for (tag, source) in [(
        "two-sites-pick-first-safe-ok",
        common::cinch_corpus::source("termination_regressions", "scratch_25"),
    )] {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round11_abstract_interp_audit_repros_and_safe_controls() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "branch-partial-pick-first",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "partial-app-apply2",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_2"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "branch-partial-apply2",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_3"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "cls-partial-select2",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_4"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "ret-picker1-param-call",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_5"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "ret-picker2-lam-arg",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_6"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "wrap-cap-mid",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_7"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "two-sites-curried",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_8"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "ret-id-sel-chain",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_9"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "id-partial-pick-first",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_10"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "branch-id-id-pick-second",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_11"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "mixed-ecore-proj-rec2",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_12"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "wrap-outer-cap2",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_13"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "wrap-rec-over2",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_14"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "wrap-rec-let-captured",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_15"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "wrap-rec-lam-captured",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_16"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "loop-wrap-bad",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_17"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    for (tag, source) in [
        (
            "wrap-m-multisite-safe",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_18"),
        ),
        (
            "loop-wrap-safe",
            common::cinch_corpus::source("termination_regressions", "round11_abstract_interp_audit_repros_and_safe_controls_19"),
        ),
    ] {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round12_effects_repr_mut_array_conc_opaque_and_param_mod() {
    let mut cases = Cases::on(Base::Real);
    for (tag, source, needle) in [
        (
            "repr-unboxed-wrapper",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "repr-niche-opt",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_2"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "unpack-record",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_3"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "mut-array-heap",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_4"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "effect-tail-resumptive",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_5"),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "effect-capture-resume-conc",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_6"),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "partial-race",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_7"),
            "cannot run `Main.spin` inside `race`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "opaque-subclass",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_8"),
            "cannot run `Main.Inner_Tok.inner-run` inside `spawn`: `Main.Inner_Tok.inner-run` reaches uncancellable `#[diverges]`",
        ),
    ] {
        cases.rejects(tag, &source, needle);
    }

    // Parameterized module negative test (`Api.cinch` + `Target.cinch` + `Main.cinch`).
    cases.rejects_files(
        "param-mod-neg",
        &[
            ("Api.cinch", &common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_9")),
            ("Target.cinch", &common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_10")),
            ("Main.cinch", &common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_11")),
        ],
        "cannot run `Api.BadRunner.go` inside `with-background`: `Api.BadRunner.go` reaches uncancellable `#[diverges]`",
    );

    // Positive controls: must accept cleanly.
    for (tag, source) in [
        (
            "widened-clos-safe-with-spin-present",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_12"),
        ),
        (
            "effect-safe",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_13"),
        ),
        (
            "mut-array-safe",
            common::cinch_corpus::source("termination_regressions", "round12_effects_repr_mut_array_conc_opaque_and_param_mod_14"),
        ),
    ] {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies() {
    let mut cases = Cases::on(Base::Real);
    let common_preamble = common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies");

    let rep_preamble = common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_2"), &[("_n_common_preamble", &(common_preamble).to_string())]);

    let negatives: &[(&str, String, &str)] = &[
        (
            "finding2-let-perform-before-shadowing-handle",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_3"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding3-represent-via-view-proxy",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_4"), &[("_n_rep_preamble", &(rep_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding4-ev-specialized-poly-ask",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_5"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding5-ty-arg-distinct-ask-no-shadow",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_6"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding6-inner-clause-reperforms-outer",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_7"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding7-run-mut-closure-escape",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_8"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding7-alloc-with-bump-closure-escape",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_9"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding7-quote-eval-closure-escape",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_10"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding8-join-all-or-cancel-handle-closure",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_11"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding8-unapplied-with-scope",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_12"), &[("_n_common_preamble", &(common_preamble).to_string())]),
            "background task in `with-background` may diverge without passing through a `Cancel r` checkpoint",
        ),
    ];

    for (tag, source, needle) in negatives {
        cases.rejects(tag, &source, needle);
    }

    let positives: &[(&str, String)] = &[
        (
            "round13-safe-ty-arg-shadow-reversed",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_13"), &[("_n_common_preamble", &(common_preamble).to_string())]),
        ),
        (
            "round13-safe-ev-run-mut-alloc-quote-join",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round13_audit_bypasses_effects_ev_poly_run_mut_alloc_quote_join_and_proxies_14"), &[("_n_rep_preamble", &(rep_preamble).to_string())]),
        ),
    ];

    for (tag, source) in positives {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round14_audit_bypasses_quote_splice_par_both_widened_handlers_and_join_ids() {
    let mut cases = Cases::on(Base::Real);
    let common = common::cinch_corpus::source("termination_regressions", "round14_audit_bypasses_quote_splice_par_both_widened_handlers_and_join_ids");

    let negatives: &[(&str, String, &str)] = &[
        (
            "finding1-quote-splice-eval",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round14_audit_bypasses_quote_splice_par_both_widened_handlers_and_join_ids_2"), &[("_n_common", &(common).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding1-quote-nested-splice-eval",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round14_audit_bypasses_quote_splice_par_both_widened_handlers_and_join_ids_3"), &[("_n_common", &(common).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding2-par-both-tuple-destructure",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round14_audit_bypasses_quote_splice_par_both_widened_handlers_and_join_ids_4"), &[("_n_common", &(common).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding4-widened-handlers-first-diverges-second-ok",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round14_audit_bypasses_quote_splice_par_both_widened_handlers_and_join_ids_5"), &[("_n_common", &(common).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
    ];

    for (tag, source, needle) in negatives {
        cases.rejects(tag, &source, needle);
    }

    let positives: &[(&str, String)] = &[
        (
            "round14-safe-quote-splice-par-both-widened",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round14_audit_bypasses_quote_splice_par_both_widened_handlers_and_join_ids_6"), &[("_n_common", &(common).to_string())]),
        ),
    ];

    for (tag, source) in positives {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole() {
    let mut cases = Cases::on(Base::Real);
    let common = common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole");

    let negatives: &[(&str, String, &str)] = &[
        (
            "finding-a-indirect-run-blocking-timeout",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_2"), &[("_n_common", &(common).to_string())]),
            "`run-blocking` cannot be used inside `timeout`",
        ),
        (
            "finding-a-indirect-run-blocking-bg",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_3"), &[("_n_common", &(common).to_string())]),
            "`run-blocking` cannot be used inside `with-background`",
        ),
        // The two `jpl` cases are whole modules (`#![profile "jpl"]` is a
        // module header). An aliased `run-blocking` is not read as a
        // discharge there, so its operand is a raw `[Blocking]` operation.
        (
            "finding-a-indirect-jpl-run-blocking",
            common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_4").to_string(),
            "`#[profile \"jpl\"]` forbids raw `[Blocking]` operations",
        ),
        (
            "finding-a-indirect-jpl-run-blocking-or-abandon",
            common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_5").to_string(),
            "`#[profile \"jpl\"]` forbids raw `[Blocking]` operations",
        ),
        (
            "finding-b-concurrent-poly-indirect-with-background",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_6"), &[("_n_common", &(common).to_string())]),
            "with-background must be applied directly to check the task callback",
        ),
        (
            "finding-b-concurrent-poly-indirect-timeout",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_7"), &[("_n_common", &(common).to_string())]),
            "timeout must be applied directly to check the task callback",
        ),
        (
            "finding-b-concurrent-poly-indirect-race",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_8"), &[("_n_common", &(common).to_string())]),
            "race must be applied directly to check the task callback",
        ),
        (
            "finding-b-if-with-background",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_9"), &[("_n_common", &(common).to_string())]),
            "with-background must be applied directly to check the task callback",
        ),
        (
            "finding-c-quote-hoisted-lambda-splice",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_10"), &[("_n_common", &(common).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding-c-quote-mixed-direct-and-hoisted-splice",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_11"), &[("_n_common", &(common).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
    ];

    for (tag, source, needle) in negatives {
        cases.rejects(tag, &source, needle);
    }

    let positives: &[(&str, String)] = &[
        (
            "round15-safe-run-blocking-before-conc-and-indirect-safe-controls",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round15_audit_bypasses_indirect_run_blocking_conc_dict_desync_and_hoisted_quote_hole_12"), &[("_n_common", &(common).to_string())]),
        ),
    ];

    for (tag, source) in positives {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont() {
    let mut cases = Cases::on(Base::Real);
    let common = common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont");

    let negatives: &[(&str, String, &str)] = &[
        // The hook is built outside the task and captured into it. Only a
        // closure whose construction is visible may cross, so the checker
        // sees through it to `spin`.
        (
            "finding1-rbwc-cancel-hook-diverges",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont_2"), &[("_n_common", &(common).to_string())]),
            "cannot run `Main.spin` inside `with-background`: `Main.spin` reaches uncancellable `#[diverges]`",
        ),
        (
            "finding2-bare-poll-cancel-top",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont_3"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding2-bare-poll-cancel-letrec",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont_4"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding2-sleep-or-cancel-arg-order",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont_5"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding3-rbwc-blocking-discharge-self-rec",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont_6"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding4-cps-bind-cont-cancel-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont_7"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
    ];

    for (tag, source, needle) in negatives {
        cases.rejects(tag, &source, needle);
    }

    let positives: &[(&str, String)] = &[
        (
            "round16-safe-rbwc-hook-and-applied-checkpoints",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round16_audit_bypasses_rbwc_hook_bare_cancel_blocking_discharge_and_cps_cont_8"), &[("_n_common", &(common).to_string())]),
        ),
    ];

    for (tag, source) in positives {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

#[test]
fn round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly() {
    let mut cases = Cases::on(Base::Real);
    let common = common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly");

    let negatives: &[(&str, String, &str)] = &[
        (
            "finding1-quote-template-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_2"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding2-unused-handler-clause-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_3"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding3-lazy-let-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_4"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding3-lazy-letrec-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_5"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding4-handle-abort-top-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_6"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding4-handle-abort-letrec-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_7"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding5-ambient-do-short-circuit-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_8"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
        (
            "finding6-cps-bind-poly-checkpoint-leak",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_9"), &[("_n_common", &(common).to_string())]),
            "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint",
        ),
    ];

    for (tag, source, needle) in negatives {
        cases.rejects(tag, &source, needle);
    }

    let positives: &[(&str, String)] = &[
        (
            "round17-safe-outer-and-in-body-checkpoints",
            common::cinch_corpus::fill(&common::cinch_corpus::source("termination_regressions", "round17_audit_bypasses_quote_handler_lazy_handle_abort_do_and_cps_bind_poly_10"), &[("_n_common", &(common).to_string())]),
        ),
    ];

    for (tag, source) in positives {
        cases.accepts(tag, &source);
    }
    cases.finish();
}

/// The diagnostic each negative round18 fixture is about, by file stem.
///
/// `laterPure` takes a pure body, so a checkpoint hidden in one is refused
/// as the `Cancel r` row that body may not have. `neg_target_param_variant_a`
/// recurses through an instance method, which cannot carry `#[diverges]`, so
/// its cycle is refused by the termination checker before any cancellation
/// rule is asked.
const ROUND18_REFUSALS: &[(&str, &str)] = &[
    ("neg_later_pure_check", "effect rows do not match: [Cancel r, ..?r] vs []"),
    ("neg_later_pure_infer", "effect rows do not match: [Cancel r, ..?r] vs []"),
    ("neg_target_param_variant_a", "mutually recursive definitions `step` are not proved terminating"),
    ("neg_var_b_abort_handle", "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint"),
    ("neg_var_b_uncalled_lam", "computation in `timeout` may diverge without passing through a `Cancel r` checkpoint"),
];

#[test]
fn round18_audit_fixtures_from_disk() {
    let fixtures_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/termination_round18");
    let mut entries: Vec<_> = std::fs::read_dir(&fixtures_dir)
        .expect("read round18 fixtures directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("cinch"))
        .collect();
    entries.sort();
    assert!(!entries.is_empty(), "round18 fixtures directory must not be empty");

    // Each fixture is copied into a scratch project before it is checked:
    // the fixture names themselves contain `pure`, `later` and `abort`.
    let mut cases = Cases::on(Base::Real);
    for path in entries {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let source = std::fs::read_to_string(&path).expect("read round18 fixture");
        if name.starts_with("neg_") {
            let needle = ROUND18_REFUSALS
                .iter()
                .find_map(|(fixture, needle)| (*fixture == name).then_some(*needle))
                .unwrap_or_else(|| panic!("{name}: a negative fixture needs its diagnostic in ROUND18_REFUSALS"));
            cases.rejects(&name, &source, needle);
        } else {
            cases.accepts(&name, &source);
        }
    }
    cases.finish();
}

#[test]
fn inequality_let_shift_div_and_branch_facts_are_sound() {
    // 1. Positive: `let q = wrapping-shr-u64 v 4 in if ne-u64 q 0 then recur q` (`write-u64-hex-back` shape).
    accepts(
        "ne-u64-let-shr-pos",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound"),
    );

    // 2. Positive: inline `if ne-u64 (raw-div-u64 v 10) 0` without `let`.
    accepts(
        "ne-u64-inline-div-pos",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_2"),
    );

    // 3. Negative: `wrapping-shr-u64 v 0` does NOT decrease `v` even when `ne-u64 q 0`.
    rejects(
        "ne-u64-let-shr-zero-neg",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_3"),
        "not proved terminating",
    );

    // 4. Negative: `ne-u64 q 1` leaves `q = 0` reachable (`v = 0` loops forever!).
    rejects(
        "ne-u64-one-allows-zero-neg",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_4"),
        "not proved terminating",
    );

    // 5. Positive: `let step = if c then a else b` (`repeat-double` shape with `filled > 0` guard).
    accepts(
        "let-if-branch-facts-pos",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_5"),
    );

    // 6. Negative: `let step = if ...` without `filled > 0` guard (`filled = 0` loops forever!).
    rejects(
        "let-if-branch-facts-zero-neg",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_6"),
        "termination proof failed for `rep-double-bad`",
    );

    // 7. Positive: parameter refinement + `case` pattern-bound field sort & refinement.
    accepts(
        "param-refine-and-case-field-sort-pos",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_7"),
    );

    // 8. Positive: `let lim = ...` guard bound synthesis (`bytes-len b - i` without `#[decreases]`).
    let source = common::cinch_corpus::source(
        "termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_8",
    );
    common::source_frontend::check_sources(source, "Main.cinch").expect("let-bound-limit-guard-pos");
}

#[test]
fn redundant_diverges_is_an_error_even_when_warnings_are_allowed() {
    // Includes non-recursion, inferred descent, allow/deny and a mutual cycle.
    for (suffix, name) in [
        ("", "id-div"),
        ("_2", "shr-loop"),
        ("_3", "id-div"),
        ("_4", "id-div"),
        ("_5", "id-div"),
        ("_7", "even-t"),
    ] {
        let case = format!("redundant_diverges_warning_respects_allow_deny_and_scc_soundness{suffix}");
        let source = common::cinch_corpus::source("termination_regressions", &case);
        let diagnostic = common::source_frontend::check_sources(source, "Main.cinch").unwrap_err();
        assert!(
            diagnostic.contains("E-REDUNDANT-DIVERGES") && diagnostic.contains(name),
            "{case}: expected a redundant annotation error on {name}, got {diagnostic}",
        );
    }
    // A genuinely divergent callee, local recursive group or SCC still needs its annotation.
    let necessary = common::cinch_corpus::source(
        "termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness_6",
    );
    common::source_frontend::check_sources(necessary, "Main.cinch").unwrap();
}

#[test]
fn decreases_multi_clause_parameter_positions_are_consistent_and_sound() {
    for (case, needle) in [
        ("decreases_multi_clause_flip_refused", "conflicting parameter positions"),
        ("decreases_multi_clause_flip_synth_refused", "not proved terminating"),
        ("decreases_multi_clause_g_refused", "conflicting parameter positions"),
        ("decreases_multi_clause_h_refused", "decreases"),
        ("decreases_multi_clause_sig_conflict_refused", "conflicting parameter positions"),
    ] {
        let src = common::cinch_corpus::source("termination_regressions", case);
        let err = crate::common::source_frontend::check_sources(src, "Main.cinch")
            .expect_err(&format!("{case} must be refused"));
        assert!(err.contains(needle), "{case}: expected `{needle}`, got:\n{err}");
    }

    let ok_src = common::cinch_corpus::source("termination_regressions", "decreases_multi_clause_span_accepted");
    let exit = crate::common::source_frontend::run_source(ok_src)
        .expect("consistent multi-clause span measures must check and run");
    assert_eq!(exit, 0);
}

#[test]
fn structural_results_preserve_descent_through_helpers_and_visitors() {
    let source = common::cinch_corpus::source("termination_regressions", "structural_results");
    common::source_frontend::check_sources(source, "Main.cinch").unwrap();
}

#[test]
fn structural_results_require_every_return_and_every_callback() {
    for case in [
        "structural_mixed",
        "structural_visitor_parent",
        "structural_visitor_shadow",
        "structural_nested_call",
        "structural_siblings",
    ] {
        let source = common::cinch_corpus::source("termination_regressions", case);
        let diagnostic = common::source_frontend::check_sources(source, "Main.cinch").unwrap_err();
        assert!(diagnostic.contains("terminat"), "{case}: {diagnostic}");
    }
}

#[test]
fn explicit_decreases_checks_calls_beyond_the_old_traversal_limit() {
    let source = common::cinch_corpus::source("termination_regressions", "structural_depth");
    let diagnostic = common::source_frontend::check_sources(source, "Main.cinch").unwrap_err();
    assert!(diagnostic.contains("decrease"), "{diagnostic}");
}

#[test]
fn structural_induction_on_returning_calls() {
    let source = common::cinch_corpus::source("termination_regressions", "structural_span");
    common::source_frontend::check_sources(source, "Main.cinch").unwrap();
    for case in ["structural_span_weak", "structural_span_grow"] {
        let source = common::cinch_corpus::source("termination_regressions", case);
        let diagnostic = common::source_frontend::check_sources(source, "Main.cinch").unwrap_err();
        assert!(diagnostic.contains("terminat"), "{case}: {diagnostic}");
    }
}

#[test]
fn structural_saved_lookup() {
    check_termination_examples(&[("lookup_saved", true), ("lookup_rebound", false)]);
}

#[test]
fn structural_length_and_step_refinements() {
    check_termination_examples(&[
        ("metric_prefix", true),
        ("metric_empty_step", false),
        ("metric_negative", false),
        ("metric_list", true),
        ("metric_grow", false),
    ]);
}

#[test]
fn structural_branch_witnesses() {
    check_termination_examples(&[
        ("lookup_bound", true),
        ("lookup_failure", false),
        ("lookup_repeat", false),
        ("lookup_shadow", false),
        ("lookup_changed", false),
        ("saturated_path", true),
        ("saturated_stuck", false),
        ("saturated_zero", false),
        ("saturated_shadow", false),
        ("dispatch_base", true),
        ("dispatch_argument", false),
        ("dispatch_cycle", false),
        ("dispatch_guard", false),
        ("multiset_work", true),
        ("multiset_parent", false),
        ("multiset_tail", false),
        ("metric_quotient", true),
        ("metric_unit", false),
        ("metric_zero", false),
    ]);
}

fn check_termination_examples(examples: &[(&str, bool)]) {
    for &(case, expected) in examples {
        let source = common::cinch_corpus::source("termination_regressions", case);
        let result = common::source_frontend::check_sources(source, "Main.cinch");
        if expected {
            result.unwrap_or_else(|e| panic!("{case}: {e}"));
        } else {
            let diagnostic = result.err().unwrap_or_else(|| panic!("{case}: expected rejection"));
            assert!(diagnostic.contains("terminat"), "{case}: {diagnostic}");
        }
    }
}

#[test]
fn aggregate_postconditions() {
    check_termination_examples(&[
        ("aggregate_sort", true),
        ("aggregate_sconcat", true),
        ("aggregate_matrix", true),
        ("aggregate_transpose", true),
    ]);
}

#[test]
fn aggregate_refusals() {
    check_termination_examples(&[
        ("aggregate_one", false),
        ("aggregate_prefix", false),
        ("aggregate_suffix", false),
        ("aggregate_divisor", false),
        ("aggregate_preserve", false),
        ("aggregate_hidden", false),
        ("aggregate_empty", false),
        ("aggregate_row", false),
        ("aggregate_unchanged", false),
        ("aggregate_reinsert", false),
        ("aggregate_duplicate", false),
    ]);
}

#[test]
fn aggregate_child_provenance() {
    check_termination_examples(&[
        ("aggregate_children_work", true),
        ("aggregate_children_parent", false),
        ("aggregate_children_reinsert", false),
        ("aggregate_children_mismatch", false),
    ]);
}

#[test]
fn necessary_cursor_when_a_successful_test_excludes_the_default() {
    let source = common::cinch_corpus::source("termination_regressions", "necessary_cursor_ok");
    common::source_frontend::check_sources(source, "Main.cinch").unwrap();
}

fn refuse_cursor(case: &str, needle: &str) {
    let source = common::cinch_corpus::source("termination_regressions", case);
    let diagnostic = common::source_frontend::check_sources(source, "Main.cinch")
        .expect_err(&format!("{case} must be refused"));
    assert!(diagnostic.contains(needle) && diagnostic.contains("scan"), "{case}: {diagnostic}");
}

#[test]
fn necessary_cursor_requires_a_strict_step_on_the_tested_index() {
    refuse_cursor("necessary_cursor_stuck", "terminat");
    refuse_cursor("necessary_cursor_wrong_index", "terminat");
}

#[test]
fn necessary_cursor_requires_the_default_to_fail() {
    refuse_cursor("necessary_cursor_default", "terminat");
    refuse_cursor("necessary_cursor_or", "terminat");
}

#[test]
fn necessary_cursor_requires_the_original_predicate_and_positive_polarity() {
    refuse_cursor("necessary_cursor_false", "terminat");
    refuse_cursor("necessary_cursor_shadow", "terminat");
}

#[test]
fn necessary_cursor_makes_a_divergence_annotation_redundant() {
    refuse_cursor("necessary_cursor_redundant", "E-REDUNDANT-DIVERGES");
}
