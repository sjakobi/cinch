//! The row builders of `meta/compiler` (relational metaprogramming
//! specification section 2.4). Each case runs a builder through a real rule
//! into its `compiler/*` sink on the real base, and asserts what the sink
//! does with the row: the diagnostic reported, the declaration usable, the
//! symbol refused, the artifact written, the test run, the wrapper applied.
//! The builders are ordinary Cinch, so a builder whose row the sink rejects
//! or misreads fails here.

mod common;

use cinch::driver::check_sources_full_report;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::LazyLock;

/// The real base package, set before the in-process driver loads its base.
static BASE: LazyLock<PathBuf> = LazyLock::new(|| {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib");
    unsafe {
        std::env::set_var("CINCH_BASE", &p);
        std::env::set_var("CINCH_STDLIB", &p);
    }
    p
});

fn cinch_cmd(cwd: &Path) -> std::process::Command {
    let base = BASE.as_path();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_cinch"));
    cmd.current_dir(cwd).env("CINCH_BASE", base).env("CINCH_STDLIB", base);
    cmd
}

fn scratch_dir(tag: &str) -> PathBuf {
    static CTR: AtomicU64 = AtomicU64::new(0);
    let n = CTR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cinch_meta_builders_{}_{tag}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

/// Write `files` into a fresh directory and run `cinch check Main.cinch`:
/// whether it succeeded, and its output.
fn check_files(tag: &str, files: &[(&str, &str)]) -> (PathBuf, bool, String) {
    let dir = scratch_dir(tag);
    for (name, src) in files {
        std::fs::write(dir.join(name), src).unwrap();
    }
    let out = cinch_cmd(&dir).args(["check", "Main.cinch"]).output().expect("run cinch check");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (dir, out.status.success(), text)
}

/// The converged rows of the table `name`.
fn table_rows(rep: &cinch::check::StageReport, name: &str) -> Vec<Vec<cinch::meta_tables::MetaValue>> {
    rep.meta_tables.iter().find(|(n, _)| n.ends_with(name)).map(|(_, rows)| rows.clone()).unwrap_or_default()
}

/// The 1-based line of the first source line containing `needle`.
fn line_of(src: &str, needle: &str) -> u32 {
    src.lines().position(|l| l.contains(needle)).expect("needle in source") as u32 + 1
}

fn diag_src_src() -> &'static str { common::cinch_corpus::source("meta_compiler_builders", "diag_src") }

/// Each severity builder reaches `compiler/Diagnostic` with its code, span
/// and message, and the modifiers thread their fields onto the row.
#[test]
fn diag_builders_and_modifiers_reach_the_diagnostic_sink() {
    let _ = BASE.as_path();
    let (_, _, rep) = check_sources_full_report(diag_src_src(), "Main.cinch").expect("warnings do not fail the check");
    let find = |code: &str| {
        rep.meta_diagnostics
            .iter()
            .find(|d| d.code == code)
            .unwrap_or_else(|| panic!("{code} missing: {:?}", rep.meta_diagnostics))
    };
    let all = find("W-ALL");
    assert_eq!(all.severity, "Warning");
    assert_eq!(all.message, "warned");
    let span = all.span;
    assert!(span.line() > 0, "the diagnostic carries the helper's span");
    assert_eq!(all.notes, vec![(span, "a note".to_string()), (span, "second note".to_string())]);
    assert_eq!(all.code_flow, vec![(span, "defined here".to_string())]);
    assert_eq!(all.target.as_deref(), Some("Main/helper"));
    let edit = all.suggest_edit.as_ref().expect("diag/fix sets the suggested edit");
    assert_eq!((edit.span, edit.replacement.as_str(), edit.description.as_str()), (span, "helper2", "rename it"));
    assert_eq!(find("W-SHORT").severity, "Warning");
    assert_eq!(find("H-ONE").severity, "Hint");
    assert_eq!(find("I-ONE").severity, "Info");
    assert!(find("H-ONE").notes.is_empty() && find("H-ONE").target.is_none());
}

/// `diag/error` builds an `Error` row, which fails the build at its span.
#[test]
fn diag_error_fails_the_check_with_its_code_and_message() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "diag_error_fails_the_check_with_its_code_and_message");
    let (dir, ok, out) = check_files("diag_error", &[("Main.cinch", src)]);
    assert!(!ok, "an Error diagnostic fails the check:\n{out}");
    assert!(out.contains("E-HELPER") && out.contains("no helpers"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `decl/here` builds a row of whichever declaration sink the `insert`
/// names, and each generated declaration is usable from `main`; the row's
/// origin is the span of the builder call.
#[test]
fn decl_here_emits_usable_type_instance_and_value_declarations() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "decl_here_emits_usable_type_instance_and_value_declarations");
    let _ = BASE.as_path();
    let (_, _, rep) = check_sources_full_report(src, "Main.cinch").expect("generated declarations check");
    let rows = table_rows(&rep, "compiler/ValueDecl");
    let call = line_of(src, "insert compiler/ValueDecl");
    assert!(
        rows.iter().any(|row| matches!(
            row.as_slice(),
            [cinch::meta_tables::MetaValue::ModulePath(m), _, cinch::meta_tables::MetaValue::Span(line, _)]
                if m == "Main" && *line == call
        )),
        "the row names the rule's module and the call's span: {rows:?}"
    );
    let dir = scratch_dir("decl_run");
    std::fs::write(dir.join("Main.cinch"), src).unwrap();
    let exe = dir.join("app");
    let build = cinch_cmd(&dir).args(["build", "Main.cinch", "-o", exe.to_str().unwrap()]).output().unwrap();
    assert!(build.status.success(), "build: {}", String::from_utf8_lossy(&build.stderr));
    let run = std::process::Command::new(&exe).output().expect("run");
    assert_eq!(run.status.code(), Some(42), "Green is 0, the instance gives 7, answer is 35");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A declaration of the wrong kind for its sink is a type error when the
/// rule is checked, before any rule runs.
#[test]
fn decl_here_refuses_a_declaration_of_the_wrong_kind() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "decl_here_refuses_a_declaration_of_the_wrong_kind");
    let (dir, ok, out) = check_files("decl_wrong", &[("Main.cinch", src)]);
    assert!(!ok && out.contains("no instance for DeclRow CompilerTypeDecl ValueDeclAst"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `hide/symbol` removes the symbol from the module's scope; a reference is
/// refused with the rule's reason.
#[test]
fn hide_symbol_refuses_a_hidden_reference() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "hide_symbol_refuses_a_hidden_reference");
    let _ = BASE.as_path();
    let err = check_sources_full_report(src, "Main.cinch").map(|_| ()).expect_err("the reference is hidden");
    let msg = err.to_string();
    assert!(msg.contains("E-META-HIDDEN-SYMBOL") && msg.contains("internal only"), "{msg}");
}

/// `lint/allow` on a symbol suppresses that symbol's warning; `lint/deny`
/// everywhere turns a warning into an error.
#[test]
fn lint_allow_suppresses_and_lint_deny_upgrades() {
    let allow = common::cinch_corpus::source("meta_compiler_builders", "lint_allow_suppresses_and_lint_deny_upgrades");
    let (dir, ok, out) = check_files("lint_allow", &[("Main.cinch", allow)]);
    assert!(ok, "{out}");
    assert!(out.contains("W-NOISE") && out.contains("loud"), "the unallowed warning stays:\n{out}");
    assert!(!out.contains("quiet"), "the allowed warning is suppressed:\n{out}");
    let _ = std::fs::remove_dir_all(&dir);

    let deny = common::cinch_corpus::source("meta_compiler_builders", "lint_allow_suppresses_and_lint_deny_upgrades_2");
    let (dir, ok, out) = check_files("lint_deny", &[("Main.cinch", deny)]);
    assert!(!ok && out.contains("W-LOUD") && out.contains("loud warns"), "a denied warning fails:\n{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `artifact/text` writes its content under `build/artifacts/`.
#[test]
fn artifact_text_is_written() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "artifact_text_is_written");
    let src = format!("import algebra/semigroup ((<>))\n{src}");
    let (dir, ok, out) = check_files("artifact", &[("Main.cinch", &src)]);
    assert!(ok, "{out}");
    let written = std::fs::read_to_string(dir.join("build/artifacts/notes/out.txt")).expect("artifact file");
    assert_eq!(written, "written by Main");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A `test/guard-mutation` row is discovered and run by the meta test
/// runner, which fails it when the guard is not load-bearing; a `test/unit`
/// row reaches the sink, which names it when it
/// refuses the kind it cannot run yet.
#[test]
fn test_builders_reach_the_test_runner() {
    let _ = BASE.as_path();
    let dir = scratch_dir("tests");
    std::fs::write(
        dir.join("package.toml"),
        "schema = 2\nname = \"acme/guard\"\nversion = \"0.1.0\"\nprelude = \"none\"\n\n[[modules]]\npath = \"Main.cinch\"\nname = \"Main\"\nexposed = true\n",
    )
    .unwrap();
    let src = common::cinch_corpus::source("meta_compiler_builders", "test_builders_reach_the_test_runner");
    std::fs::write(dir.join("Main.cinch"), src).unwrap();
    cinch::driver::run_meta_tests_for_file(&dir.join("Main.cinch"), None).expect("the guard is load-bearing");
    // With a proof that holds whatever the guard does, removing the guard
    // breaks nothing, and the discovered test fails.
    std::fs::write(dir.join("Main.cinch"), src.replace("notBad good = good", "notBad _ = True")).unwrap();
    let err = cinch::driver::run_meta_tests_for_file(&dir.join("Main.cinch"), None)
        .expect_err("a vacuous proof lets the mutated guard survive")
        .to_string();
    assert!(err.contains("E-META-TEST-FAILED"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);

    let unit = common::cinch_corpus::source("meta_compiler_builders", "test_builders_reach_the_test_runner_2");
    let (dir, ok, out) = check_files("unit_test", &[("Main.cinch", unit)]);
    assert!(!ok && out.contains("E-META-UNSUPPORTED-SINK") && out.contains("unit_check"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `wrap/around` with `wrap/outer-of` and `wrap/order` installs ordered
/// middleware without numeric priorities.
#[test]
fn wrap_around_is_applied() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "wrap_around_is_applied");
    let dir = scratch_dir("wrap");
    std::fs::write(dir.join("Main.cinch"), src).unwrap();
    let exe = dir.join("app");
    let build = cinch_cmd(&dir).args(["build", "Main.cinch", "-o", exe.to_str().unwrap()]).output().unwrap();
    assert!(build.status.success(), "build: {}", String::from_utf8_lossy(&build.stderr));
    let run = std::process::Command::new(&exe).output().expect("run");
    // `with-double` is outer, `with-plus-one` is inner: `(20 + 1) * 2 == 42`
    assert_eq!(run.status.code(), Some(42), "the ordered Around wrappers run outer-to-inner");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A builder defined in another module reads the calling rule's module and
/// the span of the call through `RuleSite`.
#[test]
fn rule_site_reaches_a_builder_in_another_module() {
    let helper = common::cinch_corpus::source("meta_compiler_builders", "rule_site_reaches_a_builder_in_another_module");
    let main = common::cinch_corpus::source("meta_compiler_builders", "rule_site_reaches_a_builder_in_another_module_2");
    let (dir, ok, out) = check_files("site", &[("helper.cinch", helper), ("Main.cinch", main)]);
    assert!(ok, "{out}");
    let line = line_of(main, "(site-warning");
    assert!(out.contains(&format!("Main:{line}: warning [W-SITE]: Main")), "module and span of the rule's call:\n{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `decl/in` adds a declaration to the module and at the origin the rule
/// names; the member is declared as `(in)` in `meta/compiler`.
#[test]
fn decl_in_targets_the_named_module_and_origin() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "decl_in_targets_the_named_module_and_origin");
    let _ = BASE.as_path();
    let (_, _, rep) = check_sources_full_report(src, "Main.cinch").expect("the injected value checks");
    let rows = table_rows(&rep, "compiler/ValueDecl");
    let helper = line_of(src, common::cinch_corpus::source("meta_compiler_builders", "decl_in_targets_the_named_module_and_origin_2"));
    assert!(
        rows.iter().any(|row| matches!(
            row.as_slice(),
            [cinch::meta_tables::MetaValue::ModulePath(m), _, cinch::meta_tables::MetaValue::Span(line, _)]
                if m == "Main" && *line == helper
        )),
        "the row's origin is the span the rule gave: {rows:?}"
    );
}

/// `wrap/meta` sets the static metadata the wrapper receives; the member is
/// declared as `(meta)`.
#[test]
fn wrap_meta_sets_the_static_metadata() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "wrap_meta_sets_the_static_metadata");
    let _ = BASE.as_path();
    let (_, _, rep) = check_sources_full_report(src, "Main.cinch").expect("the wrap checks");
    let rows = table_rows(&rep, "compiler/WrapFn");
    assert!(
        rows.iter().any(|row| matches!(row.get(7), Some(cinch::meta_tables::MetaValue::Symbol(s)) if s == "Main/span-name")),
        "static_meta is the value wrap/meta gave: {rows:?}"
    );
}

/// A keyword is a member name only when escaped: `(in)` declares and
/// exports `decl/in`, and the bare keyword at a definition site is refused
/// with a diagnostic that says how to write it.
#[test]
fn keyword_member_names_are_written_in_parentheses() {
    let escaped = common::cinch_corpus::source("meta_compiler_builders", "keyword_member_names_are_written_in_parentheses");
    let (dir, ok, out) = check_files("kw_escaped", &[("Main.cinch", escaped)]);
    assert!(ok, "{out}");
    let _ = std::fs::remove_dir_all(&dir);
    for (tag, src, hint) in [
        ("kw_in", common::cinch_corpus::source("meta_compiler_builders", "keyword_member_names_are_written_in_parentheses_2"), "`(in)`"),
        ("kw_meta_export", common::cinch_corpus::source("meta_compiler_builders", "keyword_member_names_are_written_in_parentheses_3"), "`(meta)`"),
        ("kw_meta_decl", common::cinch_corpus::source("meta_compiler_builders", "keyword_member_names_are_written_in_parentheses_4"), "`(meta)`"),
    ] {
        let (dir, ok, out) = check_files(tag, &[("Main.cinch", src)]);
        assert!(!ok && out.contains(hint), "{tag}: {out}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Build `src` as `Main.cinch` and run it: its exit code.
fn build_and_run(tag: &str, src: &str) -> i32 {
    let dir = scratch_dir(tag);
    std::fs::write(dir.join("Main.cinch"), src).unwrap();
    let exe = dir.join("app");
    let build = cinch_cmd(&dir).args(["build", "Main.cinch", "-o", exe.to_str().unwrap()]).output().unwrap();
    assert!(
        build.status.success(),
        "{tag}: build failed\n{}{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let run = std::process::Command::new(&exe).output().expect("run");
    let _ = std::fs::remove_dir_all(&dir);
    run.status.code().expect("exit code")
}

/// An enum built from data: the type name and its constructors are
/// spliced (`$(#ctors ...)`), and the label maps match the constructors by
/// spliced constructor patterns and the labels by string literal patterns
/// (`quoteString` code in a pattern position).
#[test]
fn spliced_constructors_and_patterns_build_an_enum_from_data() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "spliced_constructors_and_patterns_build_an_enum_from_data");
    let _ = BASE.as_path();
    assert_eq!(build_and_run("splice_enum", src), 42);
}

/// Record fields built from data: each spliced declaration contributes a
/// field named by a splice, its own type parameter read as the receiving
/// record's, and a quoted type may name a promoted constructor.
#[test]
fn spliced_fields_take_their_names_and_the_receivers_parameters() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "spliced_fields_take_their_names_and_the_receivers_parameters");
    let _ = BASE.as_path();
    assert_eq!(build_and_run("splice_fields", src), 42);
}

/// Every row a `snapshot` fills records the declaring module in its
/// `snapshot_module` column, whatever the payload says.
#[test]
fn snapshot_rows_record_the_declaring_module() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "snapshot_rows_record_the_declaring_module");
    let _ = BASE.as_path();
    let (_, _, rep) = check_sources_full_report(src, "Main.cinch").expect("the snapshot checks");
    let rows = table_rows(&rep, "/Item");
    assert_eq!(rows.len(), 2, "{rows:?}");
    for row in &rows {
        assert!(
            matches!(row.first(), Some(cinch::meta_tables::MetaValue::ModulePath(m)) if m == "Main"),
            "{rows:?}"
        );
    }
}

/// An aggregate after a draw reads that draw's row: `to-list` of a keyed
/// query on `o.id` collects each owner's own items.
#[test]
fn an_aggregate_reads_the_rows_drawn_before_it() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "an_aggregate_reads_the_rows_drawn_before_it");
    let _ = BASE.as_path();
    let (_, _, rep) = check_sources_full_report(src, "Main.cinch").expect("the rule checks");
    let mut rows: Vec<String> = table_rows(&rep, "/Holding").iter().map(|r| format!("{r:?}")).collect();
    rows.sort();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[0].contains("Int(1)") && rows[0].contains("Nat(2)"), "{rows:?}");
    assert!(rows[1].contains("Int(2)") && rows[1].contains("Nat(1)"), "{rows:?}");
}

/// Write `files` into a fresh directory, build `Main.cinch` and run it:
/// the exit status, or the build's output when it fails.
fn run_files(tag: &str, files: &[(&str, &str)]) -> Result<i32, String> {
    let dir = scratch_dir(tag);
    for (name, src) in files {
        std::fs::write(dir.join(name), src).unwrap();
    }
    let exe = dir.join("app");
    let build = cinch_cmd(&dir).args(["build", "Main.cinch", "-o", exe.to_str().unwrap()]).output().unwrap();
    let result = if build.status.success() {
        let run = std::process::Command::new(&exe).output().expect("run");
        Ok(run.status.code().expect("exit status"))
    } else {
        Err(format!("{}{}", String::from_utf8_lossy(&build.stdout), String::from_utf8_lossy(&build.stderr)))
    };
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn leaf_src() -> &'static str { common::cinch_corpus::source("meta_compiler_builders", "leaf") }

/// `Mid` imports `Leaf`; `Main` imports only `Mid`.
fn mid_src() -> &'static str { common::cinch_corpus::source("meta_compiler_builders", "mid") }

/// `quoteRef` turns a symbol into code referring to that declaration,
/// whatever the module the code lands in imports: `Main` never imports
/// `Leaf`.
#[test]
fn quote_ref_reaches_a_declaration_the_target_does_not_import() {
    let main = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_reaches_a_declaration_the_target_does_not_import");
    let _ = BASE.as_path();
    assert_eq!(run_files("ref_far", &[("Leaf.cinch", leaf_src()), ("Mid.cinch", mid_src()), ("Main.cinch", main)]), Ok(42));
}

/// A rule in a library module may refer to a private declaration of the
/// module its code lands in: the code sees what that module sees.
#[test]
fn quote_ref_reaches_the_landing_modules_own_private_declaration() {
    let leaf = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_reaches_the_landing_modules_own_private_declaration");
    let rules = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_reaches_the_landing_modules_own_private_declaration_2");
    let main = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_reaches_the_landing_modules_own_private_declaration_3");
    let _ = BASE.as_path();
    assert_eq!(run_files("ref_own", &[("Leaf.cinch", leaf), ("Rules.cinch", rules), ("Main.cinch", main)]), Ok(42));
}

/// A rule cannot hand another module a reference to its own private
/// declaration: the code lands in `Main`, which could not name it.
#[test]
fn quote_ref_refuses_a_private_declaration_of_another_module() {
    let rules = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_refuses_a_private_declaration_of_another_module");
    let main = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_refuses_a_private_declaration_of_another_module_2");
    let (dir, ok, out) = check_files("ref_private", &[("Rules.cinch", rules), ("Main.cinch", main)]);
    assert!(!ok, "the reference must be refused:\n{out}");
    assert!(out.contains("'Rules/hidden") && out.contains("not exported from `Rules`") && out.contains("`Main`"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A symbol naming no declaration is an error where it is spliced.
#[test]
fn quote_ref_of_an_unknown_symbol_is_an_error() {
    let main = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_of_an_unknown_symbol_is_an_error");
    let (dir, ok, out) = check_files("ref_unknown", &[("Leaf.cinch", leaf_src()), ("Main.cinch", main)]);
    assert!(!ok, "{out}");
    assert!(out.contains("no value or constructor `eight` is declared in module `Leaf`"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A reference `quoteRef` makes still obeys `compiler/HideSymbol` where it
/// lands.
#[test]
fn quote_ref_of_a_hidden_symbol_is_refused() {
    let main = common::cinch_corpus::source("meta_compiler_builders", "quote_ref_of_a_hidden_symbol_is_refused");
    let (dir, ok, out) = check_files("ref_hidden", &[("Leaf.cinch", leaf_src()), ("Main.cinch", main)]);
    assert!(!ok, "{out}");
    assert!(out.contains("E-META-HIDDEN-SYMBOL") && out.contains("use eight"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A record field's attributes reach the typed `attr/<name>` table (the
/// owning type as target, the field in `field`) and `meta/fields.attrs`;
/// a declaration's attribute has no field.
#[test]
fn field_attributes_reach_the_attribute_tables() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "field_attributes_reach_the_attribute_tables");
    use cinch::meta_tables::MetaValue::{List, Option as Opt, String as Str, Symbol};
    let _ = BASE.as_path();
    let (_, _, rep) = check_sources_full_report(src, "Main.cinch").expect("field attributes check");
    let help = table_rows(&rep, "attr/help");
    assert_eq!(help.len(), 1, "{help:?}");
    assert!(
        matches!(help[0].as_slice(), [Symbol(t), _, _, Opt(Some(f)), Str(text)]
            if t == "Main/Opts" && **f == Str("name".into()) && text == "who to greet"),
        "{help:?}"
    );
    let note = table_rows(&rep, "attr/note");
    assert!(matches!(note[0].as_slice(), [Symbol(t), _, _, Opt(None), Str(text)] if t == "Main/main" && text == "entry"), "{note:?}");
    let fields = table_rows(&rep, "meta/fields");
    let attrs_of = |name: &str| {
        fields
            .iter()
            .find(|row| matches!(&row[0], Symbol(o) if o == "Main/Opts") && row[2] == Str(name.into()))
            .map(|row| row[8].clone())
            .unwrap_or_else(|| panic!("field {name}: {fields:?}"))
    };
    let help_attr = cinch::meta_tables::MetaValue::Record {
        fields: vec![
            ("name".into(), Str("help".into())),
            (
                "args".into(),
                List(vec![cinch::meta_tables::MetaValue::Adt {
                    ctor: "data/reflect.AttrString".into(),
                    tag: 2,
                    fields: vec![Str("who to greet".into())],
                }]),
            ),
        ],
    };
    assert_eq!(attrs_of("name"), List(vec![help_attr]));
    assert_eq!(attrs_of("loud"), List(Vec::new()));
}

/// `quoteString` takes a string an ordinary function computed at compile
/// time, empty or not ASCII, as well as one written in the rule.
#[test]
fn quote_string_takes_a_computed_string() {
    let main = common::cinch_corpus::source("meta_compiler_builders", "quote_string_takes_a_computed_string");
    let _ = BASE.as_path();
    assert_eq!(run_files("computed_string", &[("Main.cinch", main)]), Ok(0));
}

/// A module header carries an attribute a `meta attr ... on Module`
/// declares: it is checked against that declaration, a rule reads it from
/// `meta/modules.attrs`, and its typed `attr/<name>` row names the module.
/// A name no declaration allows on a module is refused.
#[test]
fn a_module_header_carries_a_declared_meta_attr() {
    let main = common::cinch_corpus::source("meta_compiler_builders", "a_module_header_carries_a_declared_meta_attr");
    let (dir, ok, out) = check_files("module_attr", &[("Main.cinch", main)]);
    assert!(ok, "{out}");
    let inspect = |table: &str| {
        let out = std::process::Command::new(common::stage3_cli::stage3_compiler()).current_dir(&dir).args(["meta", "inspect", table, "Main.cinch"]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let safe = inspect("SafeModule");
    assert!(safe.contains("(1 rows)") && safe.lines().any(|l| l.trim() == "Main"), "{safe}");
    let rows = inspect("attr/safe");
    assert!(rows.contains("(1 rows)") && rows.contains("'Main"), "{rows}");
    let _ = std::fs::remove_dir_all(&dir);

    for (tag, src, expected) in [
        ("module_attr_unknown", common::cinch_corpus::source("meta_compiler_builders", "a_module_header_carries_a_declared_meta_attr_2"), "unknown module attribute `bogus`"),
        (
            "module_attr_misplaced",
            common::cinch_corpus::source("meta_compiler_builders", "a_module_header_carries_a_declared_meta_attr_3"),
            "`#[tagged]` attaches to a `data` or `record` declaration",
        ),
        (
            "module_attr_arguments",
            common::cinch_corpus::source("meta_compiler_builders", "a_module_header_carries_a_declared_meta_attr_4"),
            "`#[safe]` takes no arguments",
        ),
    ] {
        let (dir, ok, out) = check_files(tag, &[("Main.cinch", src)]);
        assert!(!ok && out.contains(expected), "{tag}: expected `{expected}` in:\n{out}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// A lattice probe `v <- L[k]` reads the cell at the key an earlier draw
/// bound, row by row, and yields no row where that cell is `bottom`.
#[test]
fn a_lattice_probe_reads_each_rows_cell_and_skips_bottom() {
    let src = common::cinch_corpus::source("meta_compiler_builders", "a_lattice_probe_reads_each_rows_cell_and_skips_bottom");
    let (_, _, rep) = check_sources_full_report(src, "Main.cinch").expect("the probe rules check");
    let rows: Vec<(String, bool)> = table_rows(&rep, "Copied")
        .iter()
        .map(|row| {
            let caller = row[0].as_str_like().expect("a caller symbol").to_string();
            (caller, matches!(row[1], cinch::meta_tables::MetaValue::Bool(true)))
        })
        .collect();
    assert_eq!(rows, vec![("Main/mid".to_string(), true)], "{rows:?}");
}

/// Design walkthrough 7 ("Safe Cinch"), its code read verbatim from the
/// specification: in a `#![safe]` module every function that reaches a
/// `prim`, a `foreign import` or an `#[unsafe]` function without passing
/// a `#[trustworthy]` one is hidden, and in a `#![no-alloc]` module every
/// function that allocates on the heap is. The attributes it reads are
/// declared beside it.
#[test]
fn walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid() {
    let spec = include_str!("../../design/relational-metaprogramming-proposal.md");
    let start = spec.find("-- meta/safe.cinch\n").expect("walkthrough 7's code in the specification");
    let walkthrough = &spec[start..start + spec[start..].find("```").expect("the end of walkthrough 7's code")];
    let safe = format!(
        "meta attr safe on Module\nmeta attr no-alloc on Module\nmeta attr unsafe on Fn\nmeta attr trustworthy on Fn\n\n{walkthrough}"
    );
    let lib = common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid");
    let main = |header: &str, body: &str| common::cinch_corpus::fill(&common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_2"), &[("_n_header", &(header).to_string()), ("_n_body", &(body).to_string())]);
    for (tag, header, body, refused) in [
        ("safe_unsafe", "safe", common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_3"), Some("references hidden symbol `Lib/poke` in `Main`: transitively uses unsafe/prim/FFI code")),
        ("safe_spread", "safe", common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_4"), Some("references hidden symbol `Lib/wrapped` in `Main`: transitively uses unsafe/prim/FFI code")),
        ("safe_trustworthy", "safe", common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_5"), None),
        ("safe_foreign", "safe", common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_6"), Some("references hidden symbol `Lib/rc-probe` in `Main`")),
        ("safe_total", "safe", common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_7"), None),
        (
            "no_alloc_allocating",
            "no-alloc",
            common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_8"),
            Some("references hidden symbol `Lib/singleton` in `Main`: allocates heap memory (forbidden in #![no-alloc] module)"),
        ),
        ("no_alloc_total", "no-alloc", common::cinch_corpus::source("meta_compiler_builders", "walkthrough_safe_and_no_alloc_modules_hide_what_they_forbid_9"), None),
    ] {
        let src = main(header, body);
        let (dir, ok, out) =
            check_files(tag, &[("Safe.cinch", safe.as_str()), ("Lib.cinch", lib), ("Main.cinch", src.as_str())]);
        match refused {
            Some(expected) => assert!(!ok && out.contains("E-META-HIDDEN-SYMBOL") && out.contains(expected), "{tag}: expected `{expected}` in:\n{out}"),
            None => assert!(ok, "{tag}: {out}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
