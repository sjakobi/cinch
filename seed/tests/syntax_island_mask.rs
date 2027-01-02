//! Exercise source masking through the selected frontend, including re-lexing holes.
mod common;

fn run(case: &str) {
    let source = common::cinch_corpus::source("syntax_island_mask", case);
    assert_eq!(common::source_frontend::run_source(source).unwrap(), 42);
}

#[test]
fn raw_text_survives_multiple_delimiters_and_false_openers() {
    run("mixed");
}

#[test]
fn nested_holes_keep_their_source_offsets() {
    run("nested");
}

#[test]
fn comment_and_quote_cursors_keep_real_openers_at_their_byte_offsets() {
    run("offsets");
}

#[test]
fn sigil_names_before_unicode_rewrites_and_real_openers() {
    run("sigils");
}
