//! Termination and task-boundary regressions. A new case belongs in the
//! corpus: give the program an `-- expect:` line, and `tests/cinch_corpus.rs`
//! runs it on both compilers.
//!
//! The cases that go through `check_files` run on the seed alone:
//!
//! - programs that Stage 3 judges differently, or refuses for another reason.
//!   Most are about tasks that cannot be cancelled, which Stage 3 does not
//!   check yet;
//! - programs that need a second file or their own base library;
//! - checks of the seed's exact message, where Stage 3 words it differently.
//!
//! Most cases use a minimal fixture base rather than the real prelude, so
//! they run independently of the stdlib migration.
//!
//! Some of the rules:
//!
//!   total tasks     `spawn` refuses a `#[diverges]` task without a
//!                   cancellation checkpoint (surface syntax v2 section
//!                   7.7);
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

// ------------------------------------------------------------- total tasks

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

// ---------------------------------------------------- halving and division steps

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
fn an_alias_without_its_guard_is_refused() {
    // An alias of `i - 1` with no branch fact giving `1 <= i` is not a descent.
    rejects(
        "alias-step-unguarded",
        common::cinch_corpus::source("termination_regressions", "an_alias_without_its_guard_is_refused"),
        "exactness",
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

// ---------------------------------------- top-level lambda values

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

// ------------------------------------------ `spec` wording

#[test]
fn a_runtime_spin_is_never_described_as_a_spec() {
    // The refusal of a runtime definition must not mention the logical
    // fragment's wording.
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
fn a_local_letrec_sibling_cycle_is_refused() {
    // `ping` calls `pong` and `pong` calls `ping`: neither is the enclosing
    // definition, so only the group's own nodes carry the cycle.
    rejects(
        "letrec-sibling-cycle",
        common::cinch_corpus::source("termination_regressions", "a_local_letrec_sibling_cycle_is_refused"),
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

// ---- descent through a dictionary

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
fn a_parameterized_instance_descending_through_sub_dict_is_admitted() {
    accepts(
        "dispatch-param-inst-descending",
        common::cinch_corpus::source("termination_regressions", "a_parameterized_instance_descending_through_sub_dict_is_admitted"),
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

/// Run `cinch check` against the fixture base for a test that reads the
/// warnings of an admitted program: whether it checked, and what was printed.
fn check_fixture_output(source: &str) -> (bool, String) {
    let outcome = check_files(Base::Fixture, &[("Main.cinch", source)]);
    (matches!(outcome, Outcome::Admitted(_)), outcome.text().to_string())
}

#[test]
fn inequality_let_shift_div_and_branch_facts_are_sound() {
    // Positive: inline `if ne-u64 (raw-div-u64 v 10) 0` without `let`.
    accepts(
        "ne-u64-inline-div-pos",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_2"),
    );

    // Negative: `let step = if ...` without `filled > 0` guard (`filled = 0` loops forever!).
    rejects(
        "let-if-branch-facts-zero-neg",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_6"),
        "termination proof failed for `rep-double-bad`",
    );

    // Positive: parameter refinement + `case` pattern-bound field sort & refinement.
    accepts(
        "param-refine-and-case-field-sort-pos",
        common::cinch_corpus::source("termination_regressions", "inequality_let_shift_div_and_branch_facts_are_sound_7"),
    );
}

#[test]
fn redundant_diverges_warning_respects_allow_deny_and_scc_soundness() {
    // 1. Trivial non-recursive `#[diverges]` emits warning on stderr.
    let (ok, stderr) = check_fixture_output(
        common::cinch_corpus::source("termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness"),
    );
    assert!(ok, "redundant-diverges must remain a non-fatal warning by default; stderr:\n{stderr}");
    assert!(
        stderr.contains("warning:") && stderr.contains("redundant"),
        "expected redundant-diverges warning on stderr; got:\n{stderr}",
    );

    // 2. Proved self-recursive `#[diverges]` (`guard_measure_candidates` + `ne-u64`) emits warning.
    let (ok, stderr) = check_fixture_output(
        common::cinch_corpus::source("termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness_2"),
    );
    assert!(ok, "expected warning only; stderr:\n{stderr}");
    assert!(
        stderr.contains("shr-loop") && stderr.contains("redundant"),
        "expected redundant-diverges warning for shr-loop; got:\n{stderr}",
    );

    // 3. `#[allow(redundant-diverges)]` suppresses the warning (even under `#[deny-warnings]`).
    let (ok, stderr) = check_fixture_output(
        common::cinch_corpus::source("termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness_3"),
    );
    assert!(ok, "#[allow(redundant-diverges)] must suppress warning even under #[deny-warnings]; stderr:\n{stderr}");
    assert!(
        !stderr.contains("redundant"),
        "expected suppressed warning; got:\n{stderr}",
    );

    // 4. `#[deny-warnings]` rejects redundant `#[diverges]`.
    let (ok, stderr) = check_fixture_output(
        common::cinch_corpus::source("termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness_4"),
    );
    assert!(!ok, "#[deny-warnings] must reject redundant #[diverges]");
    assert!(
        stderr.contains("redundant") && stderr.contains("denied by `#[deny-warnings]`"),
        "expected deny-warnings error; got:\n{stderr}",
    );

    // 5. `#[deny(redundant-diverges)]` rejects redundant `#[diverges]` without `#[deny-warnings]`.
    let (ok, stderr) = check_fixture_output(
        common::cinch_corpus::source("termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness_5"),
    );
    assert!(!ok, "#[deny(redundant-diverges)] must reject redundant #[diverges]");
    assert!(stderr.contains("redundant"), "expected redundant error; got:\n{stderr}");

    // 6. Truly needed `#[diverges]` (non-terminating loop, caller of `#[diverges]`,
    //    unproved mutual SCC, unproved local `letrec`) must NEVER warn.
    let (ok, stderr) = check_fixture_output(
        common::cinch_corpus::source("termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness_6"),
    );
    assert!(ok, "needed #[diverges] functions must compile; stderr:\n{stderr}");
    assert!(
        !stderr.contains("redundant"),
        "must not emit false redundant-diverges warning for needed #[diverges]; got:\n{stderr}",
    );

    // 7. Terminating mutual SCC marked `#[diverges]` DOES warn for both members!
    let (ok, stderr) = check_fixture_output(
        common::cinch_corpus::source("termination_regressions", "redundant_diverges_warning_respects_allow_deny_and_scc_soundness_7"),
    );
    assert!(ok, "terminating mutual SCC with #[diverges] must compile with warning; stderr:\n{stderr}");
    assert!(
        stderr.contains("even-t") && stderr.contains("odd-t") && stderr.contains("redundant"),
        "expected redundant-diverges warnings for both SCC members; got:\n{stderr}",
    );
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
