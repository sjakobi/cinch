//! Shared structural bodies through the selected compiler.
mod common;

#[test]
fn both_paths_through_a_shared_dependency_run() {
    let source = common::cinch_corpus::source("structural_dependencies", "diamond");
    assert_eq!(common::source_frontend::run_source(source).unwrap(), 42);
}
