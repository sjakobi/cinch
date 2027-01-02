//! Verifies that legacy `#[alloc("potential(r,b)")]` is cleanly retired while
//! the underlying recursive control programs still build and run unchanged.

mod common;

use common::cinch_corpus::{fill, source};
use common::source_frontend::{check_sources, run_source};

fn claim(bound: &str) -> String {
    fill(source("alloc_potential", "claim"), &[("bound", bound)])
}

fn program(case: &str, contract: &str) -> String {
    fill(source("alloc_potential", case), &[("contract", contract)])
}

#[test]
fn control_programs_still_run_and_legacy_potential_attribute_is_rejected() {
    for (case, bound) in [
        ("zero", "0,0"),
        ("branch", "1,0"),
        ("chain", "1,0"),
        ("hidden", "2,0"),
        ("fork", "2,1"),
    ] {
        let control = run_source(&program(case, "")).unwrap();
        assert_eq!(control, 0, "{case} control");

        let legacy = program(case, &claim(bound));
        let err = check_sources(&legacy, "Main.cinch")
            .expect_err(&format!("{case}: retired #[alloc(\"potential(...)\")] must be rejected"));
        assert!(
            err.contains("alloc") || err.contains("unknown") || err.contains("retired"),
            "{case}: unexpected diagnostic for retired potential attr: {err}"
        );
    }
}
