//! Check the compiler's own multiplicity operations. The laws import the
//! production modules, so they hold of the shipped functions.
mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;
use cinch::types::Mult;
use common::source_frontend::{check_sources, run_source, run_source_io};
use std::fs;

fn case(name: &str) -> &'static str {
    common::cinch_corpus::source("closure_multiplicity", name)
}

fn check_laws(weaken: bool) -> Result<(), String> {
    let dir = common::project("closure_laws", &[("Main.cinch", case("laws"))]);
    if weaken {
        // Modify only the copy resolved for this test project.
        let path = dir.join("cinch/typing/mult.cinch");
        let source = fs::read_to_string(&path).expect("compiler multiplicity rules");
        let guard = case("affine_guard").trim_end();
        assert_eq!(
            source.matches(guard).count(),
            1,
            "mutation must match one guard"
        );
        fs::write(
            path,
            source.replace(guard, case("weakened_guard").trim_end()),
        )
        .unwrap();
    }
    let checked = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &TargetProfile::native(),
    );
    common::cleanup(&dir);
    checked.map(|_| ())
}

#[test]
fn compiler_closure_laws() {
    check_laws(false).expect("closure usage laws");
}

#[test]
fn weakening_the_compiler_guard_breaks_a_law() {
    let error = check_laws(true).expect_err("allowing affine use of a linear capture must fail");
    assert!(error.contains("E-CLOSURE-LAW"), "{error}");
}

#[test]
fn seed_runtime_bounds_match_allowed_call_counts() {
    // All runtime bounds distinguish only zero, one, and more than one.
    // Erased arguments add no capture. Flex is an inference placeholder.
    use Mult::{Aff, Many, One, Zero};
    let allowed = |bound| match bound {
        One => [false, true, false],
        Aff => [true, true, false],
        Many => [true, true, true],
        _ => panic!("unexpected runtime bound {bound:?}"),
    };
    for a in [One, Aff, Many] {
        assert_eq!(a.join_runtime(Zero), a);
        for b in [One, Aff, Many] {
            let permits = allowed(a).into_iter().zip(allowed(b));
            assert_eq!(
                a.at_least_as_strict_as(b),
                permits.clone().all(|(x, y)| !x || y),
                "using {b} as {a}"
            );
            for (both, (x, y)) in allowed(a.join_runtime(b)).into_iter().zip(permits) {
                assert_eq!(both, x && y, "capturing {a} and {b}");
            }
        }
    }
}

#[test]
fn an_affine_capture_preserves_an_earlier_linear_callback() {
    assert_eq!(run_source(case("mixed")).unwrap(), 0);
    let error = check_sources(case("mixed_weaken"), "Main.cinch").unwrap_err();
    assert!(error.contains("multiplicity %1"), "{error}");
}

#[test]
fn an_aborting_argument_cannot_strand_a_linear_closure() {
    let error = check_sources(case("abort_early"), "Main.cinch").unwrap_err();
    assert!(error.contains("earlier linear argument"), "{error}");
    let (status, output) = run_source_io(case("abort_after"), b"").unwrap();
    assert_eq!((status, output.as_str()), (0, "released\n"));
}
