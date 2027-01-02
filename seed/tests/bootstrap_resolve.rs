//! Module hygiene is observed through values, not only through symbol text.
mod common;

#[test]
fn source_module_imports_exports_and_lexical_scopes_resolve() {
    let dir = common::project("resolve", &[
        ("cinch/ast.cinch", include_str!("../../compiler/cinch/ast.cinch")),
        ("cinch/builtin.cinch", include_str!("../../compiler/cinch/builtin.cinch")),
        ("cinch/report.cinch", include_str!("../../compiler/cinch/report.cinch")),
        ("cinch/parse.cinch", include_str!("../../compiler/cinch/parse.cinch")),
        ("cinch/resolve.cinch", include_str!("../../compiler/cinch/resolve.cinch")),
        ("cinch/inputs.cinch", include_str!("../../compiler/cinch/inputs.cinch")),
        ("cinch/contracts.cinch", include_str!("../../compiler/cinch/contracts.cinch")),
        ("cinch/load.cinch", include_str!("../../compiler/cinch/load.cinch")),
        ("cinch/interface.cinch", include_str!("../../compiler/cinch/interface.cinch")),
        ("cinch/check.cinch", include_str!("../../compiler/cinch/check.cinch")),
        ("cinch/eval.cinch", include_str!("../../compiler/cinch/eval.cinch")),
        ("Main.cinch", include_str!("../../compiler/programs/Run.Resolve.cinch")),
    ]);
    let exe = common::build(&dir, "Main.cinch", "resolve").expect("build namespace runner");
    let code = std::process::Command::new(exe).current_dir(&dir)
        .env("CINCH_HEAP_LIMIT", std::env::var("CINCH_HEAP_LIMIT").unwrap_or_else(|_| "2G".into()))
        .status().expect("run namespace runner").code().expect("runner exit code");
    let report = common::read_output(&dir, "resolve-report.txt");
    assert_eq!(code, 0, "resolution case {code}: values or named refusals; project: {}\n{report}", dir.display());
    common::cleanup(&dir);
}

#[test]
fn hidden_constructors_cannot_be_imported_by_alias() {
    use common::cinch_corpus::source;

    let project = |client| common::project("opaque_alias", &[
        ("Secrets.cinch", source("bootstrap_resolve", "Secrets")),
        ("Main.cinch", source("bootstrap_resolve", client)),
    ]);
    let good = project("opaque_factory");
    assert_eq!(common::run_executable(&good, "Main.cinch").unwrap(), 42);
    common::cleanup(&good);

    let bad = project("opaque_alias");
    let error = common::check(&bad, "Main.cinch").expect_err("imported an opaque constructor");
    assert!(error.contains("Second"), "{error}");
    common::cleanup(&bad);
}

#[test]
fn source_body_waves_preserve_dependency_and_diagnostic_order() {
    let source = common::cinch_corpus::source("bootstrap_resolve", "source_body_waves");
    let dir = common::project("source-waves", &[("Main.cinch", source)]);
    assert_eq!(common::run_executable(&dir, "Main.cinch").unwrap(), 0);
    common::cleanup(&dir);
}
