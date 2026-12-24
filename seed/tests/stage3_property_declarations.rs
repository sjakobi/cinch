//! `property NAME of MACHINE = FORM`. Only the self-hosted compiler reads it, so these
//! tests do nothing unless `CINCH_TEST_COMPILER` selects one.

mod common;

use common::cinch_corpus::source;
use common::source_frontend::check_sources;

fn check(case: &str) -> Result<(), String> {
    if std::env::var_os("CINCH_TEST_COMPILER").is_none() {
        return Ok(());
    }
    check_sources(source("stage3_property_declarations", case), case)
}

fn refused(case: &str, message: &str) {
    if let Err(error) = check(case) {
        assert!(error.contains(message), "{error}");
    } else {
        assert!(std::env::var_os("CINCH_TEST_COMPILER").is_none(), "{case} was accepted");
    }
}

#[test]
fn every_form_holds() {
    check("every_form").unwrap();
}

#[test]
fn a_violation_names_the_property() {
    refused("violated", "temporal safety violation in contract `small` on machine `M`");
}

#[test]
fn a_refinement_checks_its_rank() {
    refused("refinement_whose_rank_does_not_decrease", "did not decrease `measure`");
}

#[test]
fn a_predicate_is_type_checked() {
    refused("ill_typed_predicate", "integer literal cannot have type Bool");
}

#[test]
fn forms_do_not_nest() {
    refused("nested", "a property is `always P`");
}

#[test]
fn names_are_unique() {
    refused("same_name", "there is already a property `x`");
}
