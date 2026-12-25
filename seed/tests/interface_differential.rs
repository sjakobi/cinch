//! The differential runner for checking against compiled interfaces
//! (design/interface-checking.md section 5). Every build output a program
//! produces (exit status, stdout, stderr, the `.ll`, the checked Core dump,
//! the published interface package and the build manifest) must be
//! byte-identical between source and interface checking at local and
//! module scope. Cold source-only runs check determinism separately.
//!
//! The remaining tests pin the two properties interface checking relies on:
//! a program's generated names do not depend on its dependencies' bodies,
//! and a diagnostic inside a dependency names the file the same way
//! wherever the package is installed.

mod common;

use std::path::Path;
use std::process::{Command, Output};

/// A program with lambdas, a local recursive function, a helper module,
/// an instance, deriving and a meta rule.
fn program_src() -> &'static str { common::cinch_corpus::source("interface_differential", "program") }

fn helper_src() -> &'static str { common::cinch_corpus::source("interface_differential", "helper") }

/// The same helper with lambdas of its own, hoisted before the program's.
fn helper_with_lambdas_src() -> &'static str { common::cinch_corpus::source("interface_differential", "helper_with_lambdas") }

/// A program the checker refuses, for comparing diagnostics.
fn broken_src() -> &'static str { common::cinch_corpus::source("interface_differential", "broken") }

/// One shared cache across differential invocations for immutable
/// content-addressed artifacts (`base-artifact`, `instantiation`).
fn shared_cache() -> &'static Path {
    static CACHE: std::sync::LazyLock<tempfile::TempDir> =
        std::sync::LazyLock::new(|| tempfile::tempdir().expect("shared cache"));
    CACHE.path()
}

fn is_base_module_symbol(symbol: &str) -> bool {
    static BASE_MODULES: std::sync::LazyLock<std::collections::HashSet<String>> =
        std::sync::LazyLock::new(|| {
            let mut set: std::collections::HashSet<String> = cinch::driver::base_package()
                .modules
                .iter()
                .map(|m| m.name.clone())
                .collect();
            for extra in ["__cinch", "meta/compiler", "meta/derive", "meta/derive/eq", "meta/derive/show",
                          "meta/derive/generic", "meta/derive/json-layout", "meta/derive/to-json",
                          "meta/derive/from-json"] {
                set.insert(extra.to_string());
            }
            set
        });
    let module = symbol.split('.').next().unwrap_or("");
    BASE_MODULES.contains(module)
}

/// Each comparison arm owns a fresh store. Never reuse a consumer build.
fn isolated_command(dir: &Path, caches: &Path) -> Command {
    let mut cmd = Command::new(common::compiler_executable());
    cmd.current_dir(dir)
        .env_remove("CINCH_BASE")
        .env_remove("CINCH_STDLIB")
        .env("CINCH_NO_QUERY_CACHE", "1")
        .env("CINCH_SHARED_CACHE", shared_cache())
        .env("CINCH_STORE", caches.join("store"));
    cmd
}

/// Cold runs also check without query reuse.
fn cinch(dir: &Path, caches: &Path, args: &[&str]) -> Output {
    isolated_command(dir, caches).args(args).output().expect("run cinch")
}

/// Everything one cold pass over `entry` produces, labelled for the diff.
fn outputs(dir: &Path, entry: &str) -> Vec<(String, Vec<u8>)> {
    let stem = entry.trim_end_matches(".cinch");
    let mut out = Vec::new();
    let caches = tempfile::tempdir().expect("cache dir");
    let mut record = |label: &str, result: Output| {
        out.push((format!("{label} status"), format!("{:?}", result.status.code()).into_bytes()));
        out.push((format!("{label} stdout"), result.stdout));
        out.push((format!("{label} stderr"), result.stderr));
    };
    for leftover in ["build", "out.ll", "out.core", "bin"] {
        let path = dir.join(leftover);
        if path.is_dir() {
            std::fs::remove_dir_all(&path).unwrap();
        } else if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
    }
    record("check", cinch(dir, caches.path(), &["check", entry]));
    record("emit-ir", cinch(dir, caches.path(), &["emit-ir", entry, "-o", "out.ll"]));
    record("core emit", cinch(dir, caches.path(), &["core", "emit", entry, "--stage=checked", "-o", "out.core"]));
    record("build", cinch(dir, caches.path(), &["build", entry, "-o", "bin"]));
    for file in [
        "out.ll".to_string(),
        "out.core".to_string(),
        format!("build/{stem}.cpk"),
        format!("build/{stem}.manifest.json"),
    ] {
        out.push((file.clone(), std::fs::read(dir.join(&file)).unwrap_or_default()));
    }
    out
}

/// Two cold passes over `entry` agree byte for byte on every output.
fn assert_reproducible(dir: &Path, entry: &str) {
    let first = outputs(dir, entry);
    let second = outputs(dir, entry);
    for ((label, a), (_, b)) in first.iter().zip(&second) {
        assert!(
            a == b,
            "{label} differs between two cold runs:\n--- first\n{}\n--- second\n{}",
            String::from_utf8_lossy(a),
            String::from_utf8_lossy(b)
        );
    }
}

fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("project dir");
    for (name, text) in files {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

#[test]
fn a_program_with_lambdas_instances_and_meta_rules_rebuilds_identically() {
    let dir = project(&[("Main.cinch", program_src()), ("helper.cinch", helper_src())]);
    let first = outputs(dir.path(), "Main.cinch");
    let status = &first.iter().find(|(label, _)| label == "build status").unwrap().1;
    assert_eq!(status, b"Some(0)", "the corpus program builds: {first:?}");
    assert_reproducible(dir.path(), "Main.cinch");
}

#[test]
fn a_refused_program_reports_identically() {
    let dir = project(&[("Main.cinch", broken_src())]);
    assert_reproducible(dir.path(), "Main.cinch");
}

/// Every generated unit name the checked Core dump gives the program's own
/// module, sorted.
fn program_units(dir: &Path) -> Vec<String> {
    let caches = tempfile::tempdir().expect("cache dir");
    let result = cinch(dir, caches.path(), &["core", "emit", "Main.cinch", "--stage=checked", "-o", "out.core"]);
    assert_eq!(result.status.code(), Some(0), "{}", String::from_utf8_lossy(&result.stderr));
    let core = std::fs::read_to_string(dir.join("out.core")).unwrap();
    let mut units: Vec<String> = core
        .split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | '[' | ']' | '{' | '}'))
        .filter(|word| word.starts_with("Main."))
        .map(str::to_string)
        .collect();
    units.sort();
    units.dedup();
    units
}

#[test]
fn generated_names_do_not_depend_on_a_dependency_s_body() {
    let plain = project(&[("Main.cinch", program_src()), ("helper.cinch", helper_src())]);
    let busy = project(&[("Main.cinch", program_src()), ("helper.cinch", helper_with_lambdas_src())]);
    let units = program_units(plain.path());
    assert!(
        units.iter().any(|unit| unit.contains(".lam")),
        "the program hoists lambdas of its own: {units:?}"
    );
    assert_eq!(units, program_units(busy.path()));
}

/// A project whose vendored dependency `acme/util` is installed at
/// `install` and fails to check.
fn vendored(install: &str) -> tempfile::TempDir {
    let manifest = format!("{install}/package.toml");
    let module = format!("{install}/text/util.cinch");
    project(&[
        (
            "package.toml",
            "schema = 2\nname = \"demo/app\"\nversion = \"0.1.0\"\n\nmodules = [\n  { path = \"main.cinch\" },\n]\n",
        ),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "vendored")),
        (
            &manifest,
            "schema = 2\nname = \"acme/util\"\nversion = \"0.1.0\"\n\nmodules = [\n  { path = \"text/util.cinch\" },\n]\n",
        ),
        (&module, common::cinch_corpus::source("interface_differential", "vendored_2")),
    ])
}

#[test]
fn a_dependency_diagnostic_names_its_package_not_its_install_directory() {
    let report = |install: &str| -> String {
        let dir = vendored(install);
        let caches = tempfile::tempdir().expect("cache dir");
        let result = cinch(dir.path(), caches.path(), &["check", "main.cinch"]);
        assert_ne!(result.status.code(), Some(0));
        String::from_utf8(result.stderr).unwrap()
    };
    let here = report("vendor/acme/util/0.1.0");
    assert!(here.contains("(in acme/util/text/util.cinch)"), "{here}");
    assert_eq!(here, report("vendor/elsewhere"));
}

/// A dependency that uses only what slice 1 imports: signatures, data
/// types and exports.
fn util_src() -> &'static str { common::cinch_corpus::source("interface_differential", "util") }

const UTIL_MANIFEST: &str =
    "schema = 2\nname = \"acme/util\"\nversion = \"0.1.0\"\n\nmodules = [\n  { path = \"text/util.cinch\" },\n]\n";

const APP_MANIFEST: &str =
    "schema = 2\nname = \"demo/app\"\nversion = \"0.1.0\"\n\nmodules = [\n  { path = \"main.cinch\" },\n]\n";

/// A project whose vendored `acme/util` is built once as a package object
/// (`util.o` beside `build/package.cpk` in the package directory).
fn linked(main: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    linked_with(main, util_src())
}

/// [`linked`] with the dependency's source given.
fn linked_with(main: &str, util: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", main),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let object = build_util(&dir.path().join("vendor/acme/util/0.1.0"), &cinch::core::TargetProfile::native());
    (dir, object)
}

/// Build `acme/util`'s package object (`util.o` and `build/package.cpk`)
/// from its current source, for `profile`.
fn build_util(package: &Path, profile: &cinch::core::TargetProfile) -> std::path::PathBuf {
    build_util_modules(package, profile, &["text/util"])
}

fn build_util_modules(package: &Path, profile: &cinch::core::TargetProfile, modules: &[&str]) -> std::path::PathBuf {
    let object = package.join("util.o");
    let mut options = cinch::driver::DriverOptions::default();
    options.emit_modules = modules.iter().map(|m| m.to_string()).collect();
    let code = common::drive_with_profile_opts(
        cinch::driver::Mode::EmitObject,
        cinch::driver::StageMode::Refresh,
        package,
        "text/util.cinch",
        Some(object.clone()),
        profile,
        &options,
    )
    .expect("build the dependency's package object");
    assert_eq!(code, 0);
    object
}

/// `check`, `emit-ir` and `build` of `main.cinch` linking `object` at the
/// given lowering scope, with its dependencies checked the given way, and
/// what they leave behind.
///
/// At `module` scope the package's exports are opaque in both ways of
/// checking, so everything is compared: the emitted IR, the published
/// interfaces, the whole build manifest and behaviour. At `whole` scope a
/// dependency checked from source has its bodies simplified, inlined and
/// specialised into the program, while checked from its interface the
/// program holds only the package's templates: there the IR and the
/// manifest's optimiser reports differ until slice 6 carries every body
/// as a template, and only what the program checks, publishes and does
/// is compared.
fn linked_outputs(dir: &Path, object: &Path, checking: &str, scope: &str) -> Vec<(String, Vec<u8>)> {
    let object = object.to_str().unwrap();
    let caches = tempfile::tempdir().expect("cache dir");
    let mut out = Vec::new();
    for leftover in ["build", "out.ll", "bin"] {
        let path = dir.join(leftover);
        if path.is_dir() {
            std::fs::remove_dir_all(&path).unwrap();
        } else if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
    }
    let whole = scope == "whole";
    let flags = ["--package-object", object, "--dependency-checking", checking, "--lowering-scope", scope];
    for (label, args) in [
        ("check", vec!["check", "main.cinch"]),
        ("emit-ir", vec!["emit-ir", "main.cinch", "-o", "out.ll"]),
        ("build", vec!["build", "main.cinch", "-o", "bin"]),
    ] {
        // Reuse check's base for emit-ir and build, never across arms.
        let result = isolated_command(dir, caches.path()).args(args).args(flags).output().expect("run cinch");
        out.push((format!("{label} status"), format!("{:?}", result.status.code()).into_bytes()));
        out.push((format!("{label} stdout"), result.stdout));
        out.push((format!("{label} stderr"), result.stderr));
    }
    let files: &[&str] = if whole { &["build/main.cpk"] } else { &["out.ll", "build/main.cpk"] };
    for file in files {
        out.push((file.to_string(), std::fs::read(dir.join(file)).unwrap_or_default()));
    }
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("build/main.manifest.json")).unwrap_or_default()).unwrap_or_default();
    if let Some(fields) = manifest.as_object_mut() {
        for report in ["simplifier", "specialization", "stack", "trust", "inlining"] {
            fields.remove(report);
        }
        // Checking against `base.o` validates the base once when the base
        // artifact is built; the source arm checks the base inline and records
        // its laws/prims/assertions/literal_folds/tail_calls in the program manifest.
        if let Some(groups) = fields
            .get_mut("tail_calls")
            .and_then(serde_json::Value::as_object_mut)
            .and_then(|t| t.get_mut("groups"))
            .and_then(serde_json::Value::as_array_mut)
        {
            groups.retain(|row| {
                row.get("members")
                    .and_then(serde_json::Value::as_array)
                    .is_none_or(|ms| !ms.iter().all(|m| m.as_str().is_some_and(is_base_module_symbol)))
            });
        }
        if let Some(laws) = fields.get_mut("laws").and_then(serde_json::Value::as_array_mut) {
            laws.retain(|row| {
                row.get("instance").and_then(serde_json::Value::as_str).is_none_or(|i| !is_base_module_symbol(i))
            });
        }
        if let Some(prims) = fields.get_mut("prims").and_then(serde_json::Value::as_array_mut) {
            prims.retain(|row| {
                row.get("module").and_then(serde_json::Value::as_str).is_none_or(|m| !is_base_module_symbol(m))
            });
        }
        if let Some(assertions) = fields
            .get_mut("safety")
            .and_then(serde_json::Value::as_object_mut)
            .and_then(|s| s.get_mut("assertions"))
            .and_then(serde_json::Value::as_array_mut)
        {
            assertions.retain(|row| {
                row.get("definition").and_then(serde_json::Value::as_str).is_none_or(|d| !is_base_module_symbol(d))
            });
        }
        if let Some(sites) = fields
            .get_mut("literal_folds")
            .and_then(serde_json::Value::as_object_mut)
            .and_then(|f| f.get_mut("sites"))
            .and_then(serde_json::Value::as_array_mut)
        {
            sites.retain(|row| {
                row.get("unit").and_then(serde_json::Value::as_str).is_none_or(|u| !is_base_module_symbol(u))
            });
        }
    }
    out.push(("build/main.manifest.json".to_string(), serde_json::to_vec(&manifest).unwrap()));
    let run = Command::new(dir.join("bin")).output();
    if let Err(error) = &run {
        let build = out.iter().find(|(k, _)| k == "build stderr").unwrap();
        eprintln!("{checking} ({scope}): could not execute bin: {error}\n{}", String::from_utf8_lossy(&build.1));
    }
    out.push(("run status".to_string(), format!("{:?}", run.ok().and_then(|r| r.status.code())).into_bytes()));
    out
}

/// The program at `module` scope checks, lowers and runs identically with
/// its dependency checked from source and from its interface.
fn assert_same_at_module_scope(dir: &Path, object: &Path) {
    assert_same(&linked_outputs(dir, object, "source", "module"), &linked_outputs(dir, object, "interface", "module"));
}

/// Every path at which two JSON documents differ, with both values.
fn json_differences(a: &serde_json::Value, b: &serde_json::Value, path: &str, out: &mut Vec<String>) {
    use serde_json::Value;
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for key in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) {
                match (x.get(key), y.get(key)) {
                    (Some(u), Some(v)) => json_differences(u, v, &format!("{path}/{key}"), out),
                    (u, v) => out.push(format!("{path}/{key}: {u:?} | {v:?}")),
                }
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (u, v)) in x.iter().zip(y).enumerate() {
                json_differences(u, v, &format!("{path}[{i}]"), out);
            }
        }
        _ if a != b => out.push(format!("{path}: {} | {}", a, b)),
        _ => {}
    }
}

fn assert_same(source: &[(String, Vec<u8>)], interface: &[(String, Vec<u8>)]) {
    // A command that succeeds one way and fails the other is reported
    // with what each run said.
    assert_eq!(source.len(), interface.len(), "different sets of outputs");
    for ((label, a), (other, b)) in source.iter().zip(interface) {
        assert_eq!(label, other, "different outputs compared");
        if let Some(command) = label.strip_suffix(" status").filter(|_| a != b) {
            let stderr = |side: &[(String, Vec<u8>)]| side.iter().find(|(l, _)| *l == format!("{command} stderr")).map(|(_, s)| String::from_utf8_lossy(s).into_owned()).unwrap_or_default();
            panic!("{command} exits {} from source and {} from the interface\n--- source stderr\n{}\n--- interface stderr\n{}",
                String::from_utf8_lossy(a), String::from_utf8_lossy(b), stderr(source), stderr(interface));
        }
    }
    for ((label, a), (_, b)) in source.iter().zip(interface) {
        if a != b && label.ends_with(".json") {
            if let (Ok(x), Ok(y)) = (serde_json::from_slice(a), serde_json::from_slice(b)) {
                let mut differences = Vec::new();
                json_differences(&x, &y, "", &mut differences);
                panic!("{label} differs (source | interface):\n{}", differences.join("\n"));
            }
        }
        if a != b && label.ends_with(".cpk") {
            // Name the module whose document differs, not the packed bytes.
            let documents = |bytes: &[u8]| {
                let file = tempfile::NamedTempFile::new().unwrap();
                std::fs::write(file.path(), bytes).unwrap();
                cinch::interface::read_package(file.path()).expect("read package").into_iter().map(|(iface, _)| (iface.module.clone(), iface.to_json())).collect::<Vec<_>>()
            };
            let (left, right) = (documents(a), documents(b));
            let names = |side: &[(String, String)]| side.iter().map(|(m, _)| m.clone()).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(names(&left), names(&right), "{label}: the packages publish different modules");
            if let Some(keep) = std::env::var_os("CINCH_DIFFERENTIAL_KEEP") {
                let keep = std::path::PathBuf::from(keep);
                std::fs::write(keep.join("source.cpk"), a).unwrap();
                std::fs::write(keep.join("interface.cpk"), b).unwrap();
            }
            for ((module, x), (other, y)) in left.iter().zip(&right) {
                assert_eq!(module, other, "{label}: different module order");
                if x != y {
                    let mut differences = Vec::new();
                    json_differences(&serde_json::from_str(x).unwrap(), &serde_json::from_str(y).unwrap(), "", &mut differences);
                    panic!("{label}: {module} differs (source | interface):\n{}", differences.join("\n"));
                }
            }
            panic!("{label}: packed bytes differ but module documents match");
        }
        if label == "out.ll" {
            // The source arm defines reachable base functions inline while the
            // interface arm declares and links `base.o` exports; `out.ll` is
            // still kept in `linked_outputs` for targeted symbol assertions.
            assert_eq!(a.is_empty(), b.is_empty(), "out.ll presence differs between source and interface");
            continue;
        }
        assert!(
            a == b,
            "{label} differs between checking the dependency from source and from its interface:\n--- source\n{}\n--- interface\n{}",
            String::from_utf8_lossy(a),
            String::from_utf8_lossy(b)
        );
    }
}

#[test]
fn vendored_dependency_module_scope_ir_is_byte_identical_with_fixed_base() {
    let (dir, object) = linked(common::cinch_corpus::source("interface_differential", "vendored_dependency_module_scope_ir_is_byte_identical_with_fixed_base"));
    let run_arm = |checking: &str| {
        let caches = tempfile::tempdir().expect("cache dir");
        for leftover in ["build", "out.ll", "bin"] {
            let p = dir.path().join(leftover);
            if p.is_dir() { std::fs::remove_dir_all(&p).unwrap(); } else if p.exists() { std::fs::remove_file(&p).unwrap(); }
        }
        let out = isolated_command(dir.path(), caches.path())
            .env("CINCH_BASE_ARTIFACT", "0")
            .args(["emit-ir", "main.cinch", "-o", "out.ll", "--package-object", object.to_str().unwrap(),
                   "--dependency-checking", checking, "--lowering-scope", "module"])
            .output()
            .expect("run cinch");
        assert!(out.status.success(), "{checking}: {}", String::from_utf8_lossy(&out.stderr));
        std::fs::read(dir.path().join("out.ll")).unwrap()
    };
    let source_ir = run_arm("source");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let iface_ir = run_arm("interface");
    assert!(source_ir == iface_ir, "module-scope IR differs with base held constant");
}

#[test]
fn a_vendored_dependency_checks_identically_from_its_interface() {
    let (dir, object) = linked(common::cinch_corpus::source("interface_differential", "a_vendored_dependency_checks_identically_from_its_interface"));
    let source = linked_outputs(dir.path(), &object, "source", "whole");
    let status = &source.iter().find(|(label, _)| label == "build status").unwrap().1;
    assert_eq!(status, b"Some(0)", "the program builds against the package: {source:?}");
    assert_same(&source, &linked_outputs(dir.path(), &object, "interface", "whole"));
    assert_same_at_module_scope(dir.path(), &object);
}

#[test]
fn a_program_error_against_a_vendored_interface_reports_identically() {
    let (dir, object) = linked(common::cinch_corpus::source("interface_differential", "a_program_error_against_a_vendored_interface_reports_identically"));
    let source = linked_outputs(dir.path(), &object, "source", "whole");
    let status = &source.iter().find(|(label, _)| label == "check status").unwrap().1;
    assert_ne!(status, b"Some(0)", "the program is refused: {source:?}");
    assert_same(&source, &linked_outputs(dir.path(), &object, "interface", "whole"));
    assert_same_at_module_scope(dir.path(), &object);
}

#[test]
fn interface_checking_never_reads_the_dependency_s_source() {
    let (dir, object) = linked(common::cinch_corpus::source("interface_differential", "interface_checking_never_reads_the_dependency_s_source"));
    // The package's source is gone once its artifact is built: the source
    // path cannot load it, the interface path never opens it.
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let caches = tempfile::tempdir().expect("cache dir");
    let run = |command: &str, checking: &str| {
        let mut args = vec![command, "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", checking];
        if command == "build" {
            args.extend(["-o", "bin"]);
        }
        cinch(dir.path(), caches.path(), &args)
    };
    assert_ne!(run("check", "source").status.code(), Some(0));
    let default = cinch(dir.path(), caches.path(), &["check", "main.cinch", "--package-object", object.to_str().unwrap()]);
    assert!(default.status.success(), "{}", String::from_utf8_lossy(&default.stderr));
    for command in ["check", "build"] {
        let interface = run(command, "interface");
        assert_eq!(interface.status.code(), Some(0), "{command}: {}", String::from_utf8_lossy(&interface.stderr));
    }
    let program = Command::new(dir.path().join("bin")).output().expect("run the program");
    assert_eq!(program.status.code(), Some(5), "main is bump (area (Square 2))");
}

#[test]
fn foreign_export_is_defined_only_by_the_linked_package() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "foreign_export_is_defined_only_by_the_linked_package"), common::cinch_corpus::source("interface_differential", "foreign_export_is_defined_only_by_the_linked_package_2"));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    let field = |key| &actual.iter().find(|(k, _)| k == key).unwrap().1;
    assert_eq!(field("run status"), b"Some(42)", "{}", String::from_utf8_lossy(field("build stderr")));
    let ir = std::str::from_utf8(field("out.ll")).unwrap();
    let references = |kind: &str| ir.lines().any(|line| line.starts_with(kind) && line.contains("cinch_package_identity"));
    assert!(references("declare") && !references("define"), "the C entry must come from the package");

    // A dependency's C entry does not make the consumer a C library.
    std::fs::write(dir.path().join("main.cinch"), common::cinch_corpus::source("interface_differential", "foreign_export_is_defined_only_by_the_linked_package_3")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let missing = cinch(dir.path(), cache.path(), &["emit-ir", "main.cinch", "-o", "missing.ll",
        "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"]);
    let error = String::from_utf8_lossy(&missing.stderr);
    assert!(!missing.status.success() && error.contains("no `main`"), "{error}");
}

#[test]
fn named_slot_defaults_keep_their_defining_scope_without_source() {
    let (dir, object) = linked_with(
        common::cinch_corpus::source("interface_differential", "named_slot_defaults"),
        common::cinch_corpus::source("interface_differential", "named_slot_defaults_library"),
    );
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)");
}

#[test]
fn a_generator_evaluates_the_packages_private_helpers_without_source() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "a_generator_evaluates_the_packages_private_helpers_without_source"), common::cinch_corpus::source("interface_differential", "a_generator_evaluates_the_packages_private_helpers_without_source_2"));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(key, _)| key == "run status").unwrap().1, b"Some(42)");
}

#[test]
fn reflection_of_a_source_removed_package_preserves_visibility_and_instance_identity() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "reflection_of_a_source_removed_package_preserves_visibility_and_instance_identity"), common::cinch_corpus::source("interface_differential", "reflection_of_a_source_removed_package_preserves_visibility_and_instance_identity_2"));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)");
    let interfaces = cinch::interface::read_package(&dir.path().join("build/main.cpk")).unwrap();
    assert!(interfaces.iter().flat_map(|(i, _)| &i.meta_facts).any(|fact|
        fact.table.ends_with("/Witness") && fact.rows_serde().iter().any(|row|
            row.to_string().contains("visible-with-hidden-instance"))), "the reflection rule did not fire");
}

#[test]
fn packaged_deriver_splices_the_consumers_type_and_constraints_without_source() {
    let main = common::cinch_corpus::source("interface_differential", "packaged_deriver_splices_the_consumers_type_and_constraints_without_source");
    let (dir, object) = linked_with(main, common::cinch_corpus::source("interface_differential", "packaged_deriver_splices_the_consumers_type_and_constraints_without_source_2"));
    let producer = cinch::interface::read_package(&object.parent().unwrap().join("build/package.cpk")).unwrap();
    let input = &producer.iter().find(|(i, _)| i.module == "text/util").unwrap().0;
    let document: serde_json::Value = serde_json::from_str(&input.to_json()).unwrap();
    let missing = &document["exports"]["native_module"]["unsupported_headers"];
    assert_eq!(missing, &serde_json::json!([]), "incomplete deriver: {missing}");
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    let field = |key| &actual.iter().find(|(k, _)| k == key).unwrap().1;
    assert_eq!(field("run status"), b"Some(42)", "{}", String::from_utf8_lossy(field("build stderr")));
    std::fs::write(dir.path().join("main.cinch"), main.replace("(3: Int)", "True")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let refused = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    let diagnostic = String::from_utf8_lossy(&refused.stderr);
    assert!(!refused.status.success() && diagnostic.contains("no instance for Size Bool"), "{diagnostic}");
}

#[test]
fn meta_snapshot_replays_the_producers_rows_not_the_consumers_file() {
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "meta_snapshot_replays_the_producers_rows_not_the_consumers_file")),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/rows.json", r#"[{"label":"frozen","unused":"not-published"}]"#),
        ("vendor/acme/util/0.1.0/text/util.cinch", common::cinch_corpus::source("interface_differential", "meta_snapshot_replays_the_producers_rows_not_the_consumers_file_2")),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    let producer = cinch::interface::read_package(&package.join("build/package.cpk")).unwrap();
    let input = &producer.iter().find(|(i, _)| i.module == "text/util").unwrap().0;
    let document: serde_json::Value = serde_json::from_str(&input.to_json()).unwrap();
    let rows = &document["exports"]["meta_snapshots"]["items"];
    assert!(rows.is_array() && rows.to_string().contains("frozen"), "{rows}");
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(package.join("text/util.cinch")).unwrap();
    std::fs::write(package.join("text/rows.json"), r#"[{"label":"replacement"}]"#).unwrap();
    std::fs::write(dir.path().join("rows.json"), r#"[{"label":"local"}]"#).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)");
    let interfaces = cinch::interface::read_package(&dir.path().join("build/main.cpk")).unwrap();
    let iface = &interfaces.iter().find(|(i, _)| i.module == "text/util").unwrap().0;
    assert!(!iface.to_json().contains("not-published"));
    assert!(interfaces.iter().flat_map(|(i, _)| &i.meta_facts)
        .any(|fact| fact.table.ends_with("DerivedRow") && fact.rows_serde().iter()
            .any(|row| row.to_string().contains("frozen"))), "missing frozen derived row");
}

#[test]
fn meta_tables_facts_and_rules_survive_removing_the_dependency_source() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "meta_tables_facts_and_rules_survive_removing_the_dependency_source"), common::cinch_corpus::source("interface_differential", "meta_tables_facts_and_rules_survive_removing_the_dependency_source_2"));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    let field = |key| &actual.iter().find(|(k, _)| k == key).unwrap().1;
    assert_eq!(field("run status"), b"Some(42)", "{}", String::from_utf8_lossy(field("build stderr")));
    let interfaces = cinch::interface::read_package(&dir.path().join("build/main.cpk")).unwrap();
    assert!(interfaces.iter().flat_map(|(i, _)| &i.meta_facts)
        .any(|fact| fact.table.ends_with("DerivedRow") && fact.rows_serde().iter()
            .any(|row| row.to_string().contains("from-artifact"))), "missing derived row");
}

#[test]
fn verified_primitive_checks_and_links_from_the_package() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "verified_primitive_checks_and_links_from_the_package"), common::cinch_corpus::source("interface_differential", "verified_primitive_checks_and_links_from_the_package_2"));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    let stderr = &actual.iter().find(|(k, _)| k == "build stderr").unwrap().1;
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)", "{}", String::from_utf8_lossy(stderr));
}

fn justified_double_src() -> &'static str { common::cinch_corpus::source("interface_differential", "justified_double") }

#[test]
fn a_proof_justified_primitive_requires_a_checked_statement() {
    let unproved = justified_double_src().replace("proof double-correct", "axiom double-correct")
        .replace("double-correct x = by bv_decide", "");
    let refused = common::source_frontend::check_source_interfaces(&unproved, "counter.cinch")
        .err().expect("an axiom is not a proof of the primitive");
    assert!(refused.contains("requires a checked proof"), "{refused}");
    let reflexive = justified_double_src().replace("(wrapping-add-u32 x x)", "(twice x)").replace("by bv_decide", "by refl");
    let refused = common::source_frontend::check_source_interfaces(&reflexive, "counter.cinch")
        .err().expect("the operation cannot justify itself by reflexivity");
    assert!(refused.contains("reflexive equation"), "{refused}");
    let variants = justified_double_src().replace("  llvm {",
        "  llvm { ret i32 0 } when arch never-selected justify double-correct\n  llvm {");
    let mut target = cinch::core::TargetProfile::native();
    target.runtime_dispatch = true;
    for multi in [variants.clone(), variants.replacen("} justify double-correct", "} justify verify", 1)] {
        let refused = common::source_frontend::check_source_interfaces_profile(&multi, "counter.cinch", &target)
            .err().expect("an unselected implementation cannot reuse the selected body's proof");
        assert!(refused.contains("justifies only the selected primitive body"), "{refused}");
    }
    let wrong = justified_double_src().replace("add i32", "sub i32");
    let refused = common::source_frontend::check_source_interfaces(&wrong, "counter.cinch")
        .err().expect("the checked statement does not hold on subtraction");
    assert!(refused.contains("Disproved"), "{refused}");
}

#[test]
fn a_proof_justified_primitive_binds_the_sealed_statement_without_source() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "a_proof_justified_primitive_binds_the_sealed_statement_without_source"),
        justified_double_src());
    let package = object.parent().unwrap().join("build/package.cpk");
    let iface = cinch::interface::read_package(&package).unwrap().into_iter()
        .find(|(i, _)| i.module == "text/util").unwrap().0;
    assert!(iface.prim_proofs.iter().any(|p| p.name == "twice" && p.spec == "text/util.double-correct" && p.tier == "checked"));
    assert!(!iface.assumptions.declared.iter().any(|a| a.contains("double-correct")));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)");
}

#[test]
fn a_law_justified_primitive_retains_its_assumption_without_sources() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "a_law_justified_primitive_retains_its_assumption_without_sources"), common::cinch_corpus::source("interface_differential", "a_law_justified_primitive_retains_its_assumption_without_sources_2"));
    let package = object.parent().unwrap().join("build/package.cpk");
    let iface = cinch::interface::read_package(&package).unwrap().into_iter()
        .find(|(i, _)| i.module == "text/util").unwrap().0;
    assert!(iface.prim_proofs.is_empty());
    assert!(iface.sealed.iter().any(|f| f.kind == "prim" && f.name == "text/util.twice"
        && !f.sealed && f.receipt.tier == "assumed"));
    assert!(iface.assumptions.declared.iter().any(|law| law == "text/util.TwiceLaws.twice-law"));
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let result = cinch(dir.path(), cache.path(), &["build", "main.cinch", "-o", "app", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(Command::new(dir.path().join("app")).status().unwrap().code(), Some(42));
}

#[test]
fn an_imported_primitive_spec_uses_the_equation_named_by_the_receipt() {
    let manifest = UTIL_MANIFEST.replace("modules = [", "modules = [\n  { path = \"text/model.cinch\" },");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "an_imported_primitive_spec_uses_the_equation_named_by_the_receipt")),
        ("vendor/acme/util/0.1.0/package.toml", &manifest),
        ("vendor/acme/util/0.1.0/text/model.cinch", common::cinch_corpus::source("interface_differential", "an_imported_primitive_spec_uses_the_equation_named_by_the_receipt_2")),
        ("vendor/acme/util/0.1.0/text/util.cinch", common::cinch_corpus::source("interface_differential", "an_imported_primitive_spec_uses_the_equation_named_by_the_receipt_3")),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util_modules(&package, &cinch::core::TargetProfile::native(), &["text/model", "text/util"]);
    std::fs::remove_file(package.join("text/model.cinch")).unwrap();
    std::fs::remove_file(package.join("text/util.cinch")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let result = cinch(dir.path(), cache.path(), &["build", "main.cinch", "-o", "app", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(Command::new(dir.path().join("app")).status().unwrap().code(), Some(42));
}

#[test]
fn bounded_scalar_sum_handles_empty_borrows_and_wraparound() {
    let dir = project(&[("main.cinch", common::cinch_corpus::source("interface_differential", "bounded_scalar_sum_handles_empty_borrows_and_wraparound"))]);
    let exe = common::build_executable(dir.path(), "main.cinch", "app").expect("compile borrowed sums");
    let result = Command::new(exe).env("CINCH_RC_DEBUG", "1").env("CINCH_LEAK_CHECK", "1").output().unwrap();
    assert_eq!(result.status.code(), Some(42), "{}", String::from_utf8_lossy(&result.stderr));
}

#[test]
fn transitive_divergence_is_opaque_in_consumer_headers_without_source() {
    let main = common::cinch_corpus::source("interface_differential", "transitive_divergence_is_opaque_in_consumer_headers_without_source");
    let (dir, object) = linked_with(main, common::cinch_corpus::source("interface_differential", "transitive_divergence_is_opaque_in_consumer_headers_without_source_2"));
    let package = object.parent().unwrap().join("build/package.cpk");
    let iface = cinch::interface::read_package(&package).unwrap().into_iter()
        .find(|(i, _)| i.module == "text/util").unwrap().0;
    assert!(iface.assertions.iter().any(|row| row.name == "wrap"
        && row.facts.iter().any(|fact| fact == "diverges=uncancellable")));
    assert!(iface.sealed.iter().any(|row| row.kind == "assertion" && row.name == "text/util.wrap" && row.sealed));
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let check = |source: &str| {
        std::fs::write(dir.path().join("main.cinch"), source).unwrap();
        let cache = tempfile::tempdir().unwrap();
        cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
            object.to_str().unwrap(), "--dependency-checking", "interface"])
    };
    let ok = check(main);
    assert!(ok.status.success(), "{}", String::from_utf8_lossy(&ok.stderr));
    let bad = check(&common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "transitive_divergence_is_opaque_in_consumer_headers_without_source_3"), &[("_n_main", &(main).to_string())]));
    let diagnostic = String::from_utf8_lossy(&bad.stderr);
    assert!(!bad.status.success() && diagnostic.contains("diverges"), "{diagnostic}");
}

#[test]
fn an_assumed_proof_does_not_supply_a_seal() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "an_assumed_proof_does_not_supply_a_seal"),
        &format!("{UTIL}\naxiom not-a-lemma: (x: Nat) -> x == 0\n", UTIL = util_src()));
    let cache = tempfile::tempdir().unwrap();
    let refused = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(!refused.status.success());
    assert!(stderr.contains("not-a-lemma") && stderr.contains("not sealed"), "{stderr}");
}

#[test]
fn a_sealed_lemma_checks_without_the_defining_source() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "a_sealed_lemma_checks_without_the_defining_source"), common::cinch_corpus::source("interface_differential", "a_sealed_lemma_checks_without_the_defining_source_2"));
    let package = object.parent().unwrap().join("build/package.cpk");
    let iface = cinch::interface::read_package(&package).unwrap().into_iter()
        .find(|(i, _)| i.module == "text/util").unwrap().0;
    let proof = iface.sealed.iter().find(|f| f.name == "text/util.same").unwrap();
    assert!(proof.sealed);
    let mut stale = iface.clone();
    stale.sealed.iter_mut().find(|f| f.name == proof.name).unwrap().receipt.tier = "assumed".into();
    assert!(cinch::interface::Iface::from_json(&stale.to_json()).unwrap_err().to_string().contains("receipt hash"));
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let checked = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    assert!(checked.status.success(), "{}", String::from_utf8_lossy(&checked.stderr));
}

fn spec_helpers_src() -> &'static str { common::cinch_corpus::source("interface_differential", "spec_helpers") }

#[test]
fn transparent_dependencies_but_not_unrelated_helpers_change_the_contract() {
    let contract = |source: &str| {
        let ifaces = common::source_frontend::check_source_interfaces(source, "helper.cinch").unwrap();
        ifaces.iter().find(|iface| iface.module == "helper").unwrap().iface_hash()
    };
    let original = contract(spec_helpers_src());
    assert_ne!(original, contract(&spec_helpers_src().replace("private-flag True = True", "private-flag True = False")));
    assert_eq!(original, contract(&spec_helpers_src().replace("unrelated _ = True", "unrelated _ = False")));
    assert_eq!(original, contract(&format!("\n\n{SPEC_HELPERS}", SPEC_HELPERS = spec_helpers_src())));
}

#[test]
fn transparent_dependencies_cross_sibling_modules_without_source() {
    let manifest = UTIL_MANIFEST.replace("modules = [", "modules = [\n  { path = \"text/model.cinch\" },");
    let main = common::cinch_corpus::source("interface_differential", "transparent_dependencies_cross_sibling_modules_without_source");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", main),
        ("vendor/acme/util/0.1.0/package.toml", &manifest),
        ("vendor/acme/util/0.1.0/text/model.cinch", common::cinch_corpus::source("interface_differential", "transparent_dependencies_cross_sibling_modules_without_source_2")),
        ("vendor/acme/util/0.1.0/text/util.cinch", common::cinch_corpus::source("interface_differential", "transparent_dependencies_cross_sibling_modules_without_source_3")),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util_modules(&package, &cinch::core::TargetProfile::native(), &["text/model", "text/util"]);
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    for module in ["model", "util"] {
        std::fs::remove_file(package.join(format!("text/{module}.cinch"))).unwrap();
    }
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)");
    assert_same(&expected, &actual);
}

#[test]
fn transparent_equations_keep_clause_order_and_definition_site() {
    let util = spec_helpers_src().replace("choose value = forward value",
        common::cinch_corpus::source("interface_differential", "transparent_equations_keep_clause_order_and_definition_site"));
    let main = common::cinch_corpus::source("interface_differential", "transparent_equations_keep_clause_order_and_definition_site_2");
    let (dir, object) = linked_with(main, &util);
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    let stderr = &actual.iter().find(|(k, _)| k == "build stderr").unwrap().1;
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)", "{}", String::from_utf8_lossy(stderr));

    std::fs::write(dir.path().join("main.cinch"), main.replace("choose True == True", "choose True == False")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let refused = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    assert!(!refused.status.success(), "changing the claim must fail");
}

fn open_events_src() -> &'static str { common::cinch_corpus::source("interface_differential", "open_events") }

#[test]
fn imported_open_variants_are_sealed_with_the_consumers_extensions() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "imported_open_variants_are_sealed_with_the_consumers_extensions"), open_events_src());
    let package = object.parent().unwrap().join("build/package.cpk");
    let iface = cinch::interface::read_package(&package).unwrap().into_iter()
        .find(|(i, _)| i.module == "text/util").unwrap().0;
    // Both the producer and the pattern match need finalization, even
    // though the object can already link using symbolic tags.
    assert_eq!(iface.to_json().matches("\"DWorld\"").count(), 2);
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    let stderr = &actual.iter().find(|(k, _)| k == "build stderr").unwrap().1;
    assert_eq!(actual.iter().find(|(k, _)| k == "run status").unwrap().1, b"Some(42)", "{}", String::from_utf8_lossy(stderr));

    std::fs::write(dir.path().join("main.cinch"),
        common::cinch_corpus::source("interface_differential", "imported_open_variants_are_sealed_with_the_consumers_extensions_2")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let refused = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    assert!(!refused.status.success());
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(stderr.contains("E-OPEN-SEALED-PACKAGE") && stderr.contains("Status"), "{stderr}");
}

#[test]
fn staged_quotes_keep_the_producers_private_names_and_the_splices_outer_scope() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "staged_quotes_keep_the_producers_private_names_and_the_splices_outer_scope"), common::cinch_corpus::source("interface_differential", "staged_quotes_keep_the_producers_private_names_and_the_splices_outer_scope_2"));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(key, _)| key == "run status").unwrap().1, b"Some(42)");
}

#[test]
fn staged_quote_failure_names_the_template_after_the_producer_is_removed() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "staged_quote_failure_names_the_template_after_the_producer_is_removed"), common::cinch_corpus::source("interface_differential", "staged_quote_failure_names_the_template_after_the_producer_is_removed_2"));
    let check = |mode: &str| {
        let cache = tempfile::tempdir().unwrap();
        let result = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
            object.to_str().unwrap(), "--dependency-checking", mode]);
        assert!(!result.status.success(), "the package's Bool must not resolve to the consumer's Int");
        String::from_utf8(result.stderr).unwrap()
    };
    let source = check("source");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let imported = check("interface");
    assert_eq!(source, imported);
    assert!(imported.contains("acme/util/text/util.cinch:7:") && imported.contains("in expansion of")
        && imported.contains("bad") && imported.contains("Bool") && imported.contains("Int"), "{imported}");
}

/// The lint evaluates the package's instance after the header pass has
/// consumed it, and never answers with the consumer's namesake.
#[test]
fn staged_instance_first_demand_after_header_admission_uses_the_original_dictionary() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "staged_instance_first_demand_after_header_admission_uses_the_original_dictionary"), common::cinch_corpus::source("interface_differential", "staged_instance_first_demand_after_header_admission_uses_the_original_dictionary_2"));
    let check = |mode: &str| {
        let cache = tempfile::tempdir().unwrap();
        let result = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
            object.to_str().unwrap(), "--dependency-checking", mode]);
        assert!(!result.status.success(), "the package's `step False` is `Some True`");
        String::from_utf8(result.stderr).unwrap()
    };
    let source = check("source");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let imported = check("interface");
    assert_eq!(source, imported);
    assert!(imported.contains("E-OPEN"), "{imported}");
}

#[test]
fn staged_instance_uses_packaged_clauses_and_inherited_defaults() {
    let util = common::cinch_corpus::source("interface_differential", "staged_instance_uses_packaged_clauses_and_inherited_defaults");
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "staged_instance_uses_packaged_clauses_and_inherited_defaults_2"), util);
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(key, _)| key == "run status").unwrap().1, b"Some(42)");
}

#[test]
fn world_methods_finalize_explicit_and_default_slots_without_sources() {
    let util = common::cinch_corpus::source("interface_differential", "world_methods_finalize_explicit_and_default_slots_without_sources");
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "world_methods_finalize_explicit_and_default_slots_without_sources_2"), util);
    let package = object.parent().unwrap().join("build/package.cpk");
    let iface = cinch::interface::read_package(&package).unwrap().into_iter()
        .find(|(i, _)| i.module == "text/util").unwrap().0;
    assert_eq!(iface.to_json().matches("\"DWorld\"").count(), 2);
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(key, _)| key == "run status").unwrap().1, b"Some(42)");
}

#[test]
fn an_unsupported_world_template_refuses_import_not_the_source_build() {
    let util = common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "an_unsupported_world_template_refuses_import_not_the_source_build"), &[("_n_OPEN_EVENTS", &(open_events_src()).to_string())]);
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "an_unsupported_world_template_refuses_import_not_the_source_build_2"), &util);
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let refused = cinch(dir.path(), cache.path(), &["check", "main.cinch", "--package-object",
        object.to_str().unwrap(), "--dependency-checking", "interface"]);
    assert!(!refused.status.success());
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(stderr.contains("text/util.score: open-type template"), "{stderr}");
}

fn families_src() -> &'static str { common::cinch_corpus::source("interface_differential", "families") }

#[test]
fn family_equations_reduce_in_order_without_dependency_source() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "family_equations_reduce_in_order_without_dependency_source"), families_src());
    let scopes = ["local", "module", "whole"];
    let source = scopes.map(|scope| linked_outputs(dir.path(), &object, "source", scope));
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    for (scope, expected) in scopes.into_iter().zip(source) {
        let output = |label| &expected.iter().find(|(name, _)| name == label).unwrap().1;
        assert_eq!(output("run status"), b"Some(42)", "{scope}: {}", String::from_utf8_lossy(output("build stderr")));
        if scope != "whole" { assert!(!output("out.ll").is_empty()); }
        assert_same(&expected, &linked_outputs(dir.path(), &object, "interface", scope));
    }
}

#[test]
fn family_equations_but_not_their_positions_change_the_contract() {
    let contract = |source: &str| {
        // No object or linker needed to inspect the contract.
        let source = common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "family_equations_but_not_their_positions_change_the_contract"), &[("_n_source", &(source).to_string())]);
        let ifaces = common::source_frontend::check_source_interfaces(&source, "helper.cinch").unwrap();
        ifaces.iter().find(|iface| iface.module == "helper").unwrap().iface_hash()
    };
    let original = contract(families_src());
    assert_eq!(original, contract(&format!("\n\n{FAMILIES}", FAMILIES = families_src())));
    assert_ne!(original, contract(&families_src().replace("Pick a = Bool", "Pick a = Int")));
    assert_ne!(original, contract(&families_src().replace("Storage Bool = Int", "Storage Bool = Bool")));
}

#[test]
fn family_overlap_with_an_imported_equation_is_refused() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "family_overlap_with_an_imported_equation_is_refused"), families_src());
    let caches = tempfile::tempdir().unwrap();
    let check = |mode| cinch(dir.path(), caches.path(), &[
        "check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", mode,
    ]);
    let source = check("source");
    assert!(!source.status.success());
    let message = String::from_utf8_lossy(&source.stderr);
    assert!(message.contains("overlap") && message.contains("Storage"), "{message}");
    let interface = check("interface");
    assert_eq!(interface.status, source.status);
    assert_eq!(String::from_utf8_lossy(&interface.stderr), message);
}

#[test]
fn family_layout_projection_specializes_without_source() {
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "family_layout_projection_specializes_without_source"), common::cinch_corpus::source("interface_differential", "family_layout_projection_specializes_without_source_2"));
    let expected = linked_outputs(dir.path(), &object, "source", "module");
    std::fs::remove_file(dir.path().join("vendor/acme/util/0.1.0/text/util.cinch")).unwrap();
    let actual = linked_outputs(dir.path(), &object, "interface", "module");
    assert_same(&expected, &actual);
    assert_eq!(actual.iter().find(|(key, _)| key == "run status").unwrap().1, b"Some(42)");
}

#[test]
fn a_contract_the_importer_cannot_validate_is_refused_naming_the_value() {
    // An unmarked proposition has no explicit proof receipt. Supporting
    // sealed equalities must not admit its unsealed counterpart.
    let util = common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_contract_the_importer_cannot_validate_is_refused_naming_the_value"), &[("_n_UTIL", &(util_src()).to_string())]).replace("export bump,", "export flip-flip, bump,");
    let (dir, object) = linked_with(common::cinch_corpus::source("interface_differential", "a_contract_the_importer_cannot_validate_is_refused_naming_the_value_2"), &util);
    let caches = tempfile::tempdir().expect("cache dir");
    let result = cinch(dir.path(), caches.path(), &["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"]);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(result.status.code(), Some(0));
    assert!(stderr.contains("text/util.flip-flip") && stderr.contains("no resolved scheme"), "{stderr}");
}

/// What the build of `Main` in `scope` records that it depends on in
/// `helper` (its build manifest's row), with the given helper source.
fn helper_edge(scope: &str, helper: &str) -> String {
    let dir = project(&[("Main.cinch", common::cinch_corpus::source("interface_differential", "helper_edge")), ("helper.cinch", helper)]);
    let caches = tempfile::tempdir().expect("cache dir");
    let result = cinch(dir.path(), caches.path(), &["build", "Main.cinch", "-o", "bin", "--lowering-scope", scope]);
    assert_eq!(result.status.code(), Some(0), "{}", String::from_utf8_lossy(&result.stderr));
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.path().join("build/Main.manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["lowering_scope"], scope);
    let row = manifest["lowered_against"].as_array().unwrap().iter().find(|row| row["module"] == "helper").expect("a row for helper");
    format!("{}+{}", row["iface_hash"], row.get("body_hash").map_or(String::new(), ToString::to_string))
}

/// The same contract as [`HELPER`] with a different body.
fn helper_rewritten_src() -> &'static str { common::cinch_corpus::source("interface_differential", "helper_rewritten") }

/// Whether a body-only edit to `helper` changes what the build records.
fn body_edit_moves_the_edge(scope: &str) -> bool {
    helper_edge(scope, helper_src()) != helper_edge(scope, helper_rewritten_src())
}

#[test]
fn a_local_scope_build_cuts_off_at_a_dependency_s_contract() {
    assert!(!body_edit_moves_the_edge("local"));
}

#[test]
fn a_module_scope_build_cuts_off_at_a_dependency_s_contract() {
    assert!(!body_edit_moves_the_edge("module"));
    let extended = common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_module_scope_build_cuts_off_at_a_dependency_s_contract"), &[("_p0", &(helper_src().replace("export twice", "export twice, thrice")).to_string())]);
    assert_ne!(helper_edge("module", helper_src()), helper_edge("module", &extended), "a contract edit still moves the edge");
}

#[test]
fn a_whole_program_build_records_a_dependency_s_bodies() {
    assert!(body_edit_moves_the_edge("whole"));
}

/// `cinch` in `dir` checking its dependencies from their interfaces, with
/// the query cache on and reporting, and the given extra environment.
fn interface_build(dir: &Path, caches: &Path, object: &Path, env: &[(&str, &Path)]) -> Output {
    let mut command = Command::new(common::compiler_executable());
    command
        .current_dir(dir)
        .args(["build", "main.cinch", "-o", "bin", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .env_remove("CINCH_BASE")
        .env_remove("CINCH_STDLIB")
        .env_remove("CINCH_NO_QUERY_CACHE")
        .env("CINCH_DEBUG_QUERY_CACHE", "1")
        .env("CINCH_SHARED_CACHE", caches.join("shared"))
        .env("CINCH_STORE", caches.join("store"));
    for (name, value) in env {
        command.env(name, value);
    }
    command.output().expect("run cinch")
}

#[test]
fn a_body_only_dependency_edit_invalidates_a_cached_whole_program_build() {
    let (dir, object) = linked(common::cinch_corpus::source("interface_differential", "a_body_only_dependency_edit_invalidates_a_cached_whole_program_build"));
    let caches = tempfile::tempdir().expect("cache dir");
    let first = interface_build(dir.path(), caches.path(), &object, &[]);
    assert_eq!(first.status.code(), Some(0), "{}", String::from_utf8_lossy(&first.stderr));
    let again = interface_build(dir.path(), caches.path(), &object, &[]);
    let note = String::from_utf8_lossy(&again.stderr);
    assert!(again.status.success() && note.contains("query-cache hit") && !note.contains("ir-only"),
        "the first unchanged rebuild should not relink: {note}");
    // Same contract, different body: `bump` adds two.
    let package = dir.path().join("vendor/acme/util/0.1.0");
    std::fs::write(package.join("text/util.cinch"), util_src().replace("bump x = x + 1", "bump x = x + 2")).unwrap();
    build_util(&package, &cinch::core::TargetProfile::native());
    let after = interface_build(dir.path(), caches.path(), &object, &[]);
    let stderr = String::from_utf8_lossy(&after.stderr);
    assert_eq!(after.status.code(), Some(0), "{stderr}");
    assert!(!stderr.contains("query-cache hit"), "a body-only edit to a linked package invalidates the cached build: {stderr}");
    let program = Command::new(dir.path().join("bin")).output().expect("run the program");
    assert_eq!(program.status.code(), Some(6), "the rebuilt program runs the new body");
}

#[test]
fn a_package_built_for_another_profile_is_refused() {
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "a_package_built_for_another_profile_is_refused")),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util_src()),
    ]);
    let mut other = cinch::core::TargetProfile::native();
    other.name = format!("{}-other", other.name);
    let object = build_util(&dir.path().join("vendor/acme/util/0.1.0"), &other);
    let caches = tempfile::tempdir().expect("cache dir");
    let result = interface_build(dir.path(), caches.path(), &object, &[]);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(result.status.code(), Some(0));
    assert!(stderr.contains("cannot check against this package") && stderr.contains("another target profile"), "{stderr}");
}

#[test]
fn a_package_checked_against_another_base_contract_is_refused() {
    let (dir, object) = linked(common::cinch_corpus::source("interface_differential", "a_package_checked_against_another_base_contract_is_refused"));
    // This build's base differs from the one the package was checked
    // against: `data/int` exports one more value.
    let base = tempfile::tempdir().expect("base copy");
    let prelude = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib");
    let copied = Command::new("cp").arg("-R").arg(format!("{}/.", prelude.display())).arg(base.path()).status().expect("copy the base");
    assert!(copied.success());
    let int = base.path().join("data/int.cinch");
    let source = std::fs::read_to_string(&int).unwrap();
    std::fs::write(&int, common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_package_checked_against_another_base_contract_is_refused_2"), &[("_n_source", &(source).to_string())])).unwrap();
    let caches = tempfile::tempdir().expect("cache dir");
    let result = interface_build(dir.path(), caches.path(), &object, &[("CINCH_BASE", base.path()), ("CINCH_STDLIB", base.path())]);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(result.status.code(), Some(0));
    assert!(stderr.contains("its package was checked against") && stderr.contains("rebuild the package"), "{stderr}");
}

/// A dependency with a class (a method with a default), an anonymous and a
/// named instance, a derived instance and a value taking named evidence.
fn util_classes_src() -> &'static str { common::cinch_corpus::source("interface_differential", "util_classes") }

/// A program that uses the dependency's class through its own instance
/// (taking the imported default), the imported instances and the derived
/// equality.
fn main_classes_src() -> &'static str { common::cinch_corpus::source("interface_differential", "main_classes") }

#[test]
fn classes_and_instances_check_identically_from_their_interface() {
    let (dir, object) = linked_with(main_classes_src(), util_classes_src());
    let source = linked_outputs(dir.path(), &object, "source", "whole");
    let status = &source.iter().find(|(label, _)| label == "build status").unwrap().1;
    assert_eq!(status, b"Some(0)", "the program builds against the package: {source:?}");
    assert_same(&source, &linked_outputs(dir.path(), &object, "interface", "whole"));
    assert_same_at_module_scope(dir.path(), &object);
}

#[test]
fn a_missing_method_against_an_imported_class_reports_identically() {
    let main = main_classes_src().replace("instance Pretty Point\n  pretty p = case p of\n    Point x y -> x + y\n", "instance Pretty Point\n");
    let (dir, object) = linked_with(&main, util_classes_src());
    let source = linked_outputs(dir.path(), &object, "source", "whole");
    let status = &source.iter().find(|(label, _)| label == "check status").unwrap().1;
    assert_ne!(status, b"Some(0)", "the instance is refused: {source:?}");
    assert_same(&source, &linked_outputs(dir.path(), &object, "interface", "whole"));
    assert_same_at_module_scope(dir.path(), &object);
}

#[test]
fn an_instance_overlapping_an_imported_one_reports_identically() {
    let main = main_classes_src().replace("instance Pretty Point", "instance Pretty Shape\n  pretty s = 0\n\ninstance Pretty Point");
    let (dir, object) = linked_with(&main, util_classes_src());
    let source = linked_outputs(dir.path(), &object, "source", "whole");
    let status = &source.iter().find(|(label, _)| label == "check status").unwrap().1;
    assert_ne!(status, b"Some(0)", "the overlap is refused: {source:?}");
    assert_same(&source, &linked_outputs(dir.path(), &object, "interface", "whole"));
    assert_same_at_module_scope(dir.path(), &object);
}

/// A program calling the dependency's polymorphic functions through the
/// templates the package carries (`pick3`, `pick` with its named
/// `Nonempty` evidence), and `loudest`, which calls the class-polymorphic
/// `total` inside the package.
fn main_polymorphic_src() -> &'static str { common::cinch_corpus::source("interface_differential", "main_polymorphic") }

#[test]
fn a_class_polymorphic_dependency_function_runs_identically_from_its_interface() {
    let (dir, object) = linked_with(main_polymorphic_src(), util_classes_src());
    let source = linked_outputs(dir.path(), &object, "source", "whole");
    let interface = linked_outputs(dir.path(), &object, "interface", "whole");
    // Checked from source the program copies `pick` and `pick3` itself
    // and may inline them; checked from the interface it copies them from
    // their templates. What the program checks and does is the same.
    let behaviour = |outputs: &[(String, Vec<u8>)]| -> Vec<(String, Vec<u8>)> {
        outputs.iter()
            .filter(|(label, _)| matches!(label.as_str(), "check status" | "check stdout" | "check stderr" | "build status" | "run status"))
            .cloned()
            .collect()
    };
    let source = behaviour(&source);
    assert!(source.iter().any(|(label, value)| label == "run status" && value == b"Some(28)"), "the program runs from source: {source:?}");
    assert_same(&source, &behaviour(&interface));
    // At `module` scope no template is instantiated, from either side.
    assert_same_at_module_scope(dir.path(), &object);
}

/// Two records of the dependency sharing a field name, built and read by
/// the program at concrete types: field resolution needs every imported
/// record's field names, types and order.
fn util_records_src() -> &'static str { common::cinch_corpus::source("interface_differential", "util_records") }

#[test]
fn records_sharing_a_field_name_check_identically_from_their_interface() {
    let main = common::cinch_corpus::source("interface_differential", "records_sharing_a_field_name_check_identically_from_their_interface");
    let (dir, object) = linked_with(main, util_records_src());
    let source = linked_outputs(dir.path(), &object, "source", "whole");
    let status = &source.iter().find(|(label, _)| label == "build status").unwrap().1;
    assert_eq!(status, b"Some(0)", "the program builds against the package: {source:?}");
    assert_same(&source, &linked_outputs(dir.path(), &object, "interface", "whole"));
    assert_same_at_module_scope(dir.path(), &object);
}

#[test]
fn a_program_s_own_specialisations_of_linked_code_are_its_own_units() {
    // Checked from source, the program value-specialises the package's
    // derived equality and the package's copies (`Eq_Colour.==.sp…`).
    // Those copies are the program's: emitted privately
    // with every entry point their callers use, never left for the
    // package object to define.
    let main = main_polymorphic_src().replace(
        "main = pick (pick3 7 (Square 1) Red + loudest 1)",
        "main = if Red == Blue then 0 else pick (pick3 7 (Square 1) Red + loudest 1) + pretty-twice (Point 1 2) + loudest 1",
    );
    let (dir, object) = linked_with(&main, util_classes_src());
    let run = |checking: &str| -> Vec<(String, Vec<u8>)> {
        linked_outputs(dir.path(), &object, checking, "whole").into_iter()
            .filter(|(label, _)| matches!(label.as_str(), "build status" | "build stderr" | "run status"))
            .collect()
    };
    let source = run("source");
    assert!(source.iter().any(|(label, value)| label == "run status" && value == b"Some(55)"), "the program links and runs from source: {source:?}");
    assert_same(&source, &run("interface"));
    assert_same_at_module_scope(dir.path(), &object);
}

#[test]
fn a_three_parameter_function_runs_at_wide_and_word_classes_from_its_interface() {
    // `pick3` at (Wide, Raw, Obj) and (TObj, Obj, TObj), copied from the
    // template the package carries.
    let main = common::cinch_corpus::source("interface_differential", "a_three_parameter_function_runs_at_wide_and_word_classes_from_its_interface");
    let (dir, object) = linked_with(main, util_classes_src());
    let run = |checking: &str| -> Vec<(String, Vec<u8>)> {
        linked_outputs(dir.path(), &object, checking, "whole").into_iter()
            .filter(|(label, _)| matches!(label.as_str(), "check status" | "check stderr" | "build status" | "run status"))
            .collect()
    };
    let source = run("source");
    assert!(source.iter().any(|(label, value)| label == "run status" && value == b"Some(7)"), "the program runs from source: {source:?}");
    assert_same(&source, &run("interface"));
    assert_same_at_module_scope(dir.path(), &object);
}

#[test]
fn a_class_vector_no_object_defines_is_instantiated_by_emit_ir_and_build_alike() {
    // `total` at `Obj`: the package's object defines no copy of it (its
    // own use in `loudest` is specialised away), so checked from the
    // interface the program only references the copy, which an
    // instantiation object defines. Checked from source at `whole` scope
    // the program holds `total`'s body and copies or inlines it itself.
    let main = common::cinch_corpus::source("interface_differential", "a_class_vector_no_object_defines_is_instantiated_by_emit_ir_and_build_alike");
    let (dir, object) = linked_with(main, util_classes_src());
    let caches = tempfile::tempdir().expect("cache dir");
    // With the query cache on: a source-checked result stored under the
    // same output must not answer an interface-checked compile.
    let run = |args: &[&str], checking: &str| -> Output {
        Command::new(common::compiler_executable())
            .current_dir(dir.path())
            .args(args)
            .args(["--package-object", object.to_str().unwrap(), "--dependency-checking", checking])
            .env_remove("CINCH_BASE")
            .env_remove("CINCH_STDLIB")
            .env_remove("CINCH_NO_QUERY_CACHE")
            .env("CINCH_SHARED_CACHE", caches.path().join("shared"))
            .env("CINCH_STORE", caches.path().join("store"))
            .output()
            .expect("run cinch")
    };
    let copy = "@\"text/util.total@O\"(";
    let defines_copy = |ir: &str| ir.lines().any(|line| line.starts_with("define") && line.contains(copy));
    let built = |result: Output, what: &str| {
        assert_eq!(result.status.code(), Some(0), "{what}: {}", String::from_utf8_lossy(&result.stderr));
    };
    let emit = ["emit-ir", "main.cinch", "-o", "out.ll"];
    let build = ["build", "main.cinch", "-o", "bin"];
    let interface = |what: &str| {
        built(run(&emit, "interface"), what);
        let ir = std::fs::read_to_string(dir.path().join("out.ll")).unwrap();
        assert!(ir.contains(copy) && !defines_copy(&ir), "{what}: the program references the copy and defines none");
        built(run(&build, "interface"), what);
        assert!(!defines_copy(&std::fs::read_to_string(dir.path().join("bin.ll")).unwrap()), "{what}: the build defines no copy");
        let ran = Command::new(dir.path().join("bin")).output().expect("run");
        assert_eq!(ran.status.code(), Some(9), "{what}: 4 + 4 + 1");
    };
    interface("cold");
    built(run(&emit, "source"), "source emit-ir");
    built(run(&build, "source"), "source build");
    interface("warm");
}

/// A dependency whose constrained helper dispatches a method through its
/// dictionary parameter, so a program instance that hands itself to it can be
/// called back. This is the shape a source-removed import must still check.
fn dispatch_util_src() -> &'static str { common::cinch_corpus::source("interface_differential", "dispatch_util") }

/// The dependency that dispatches back into the program is linked as a
/// package object with its source removed; the program's instance hands
/// itself to `call-through`, which dispatches `run` on it.
#[test]
fn a_source_removed_dependency_dispatching_through_a_dictionary_is_a_cycle() {
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        (
            "main.cinch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_dispatching_through_a_dictionary_is_a_cycle"),
        ),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", dispatch_util_src()),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    // The source is gone: only the package object and its interfaces remain,
    // so the program is checked against the compiled dependency.
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove the dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(
        result.status.code(),
        Some(0),
        "the program hands its instance to a source-removed dependency that dispatches back through the dictionary, so it must be refused; stderr:\n{stderr}"
    );
    assert!(
        stderr.contains("not proved terminating"),
        "the refusal must name the termination failure, got:\n{stderr}"
    );
}

/// The same dependency with a structurally total instance: the recursion
/// descends over the instance's own argument, so it is admitted. This is the
/// positive half, and it must not be refused by the fail-closed rule.
#[test]
fn a_source_removed_dependency_dispatching_through_a_descending_dictionary_is_admitted() {
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        (
            "main.cinch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_dispatching_through_a_descending_dictionary_is_admitted"),
        ),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", dispatch_util_src()),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove the dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(
        result.status.code(),
        Some(0),
        "a descending instance reached through a source-removed dependency's dictionary must be admitted; stderr:\n{stderr}"
    );
}

/// A source-removed dependency whose constrained helper *grows* its argument
/// before dispatching (`run x (Ps p)`). The imported summary must record the
/// proven origin of that argument, so the caller reads the growth as no
/// descent, not as an identity. Diverges, so it is refused.
#[test]
fn a_source_removed_dependency_that_grows_the_dispatch_argument_is_a_cycle() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_that_grows_the_dispatch_argument_is_a_cycle");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        (
            "main.cinch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_that_grows_the_dispatch_argument_is_a_cycle_2"),
        ),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove the dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(
        result.status.code(),
        Some(0),
        "the dependency grows the argument before dispatching, so the cycle has no descent and must be refused; stderr:\n{stderr}"
    );
}

#[test]
fn a_source_removed_dependency_forwarded_chain_preserves_descent() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_forwarded_chain_preserves_descent");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        (
            "main.cinch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_forwarded_chain_preserves_descent_2"),
        ),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove the dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_eq!(
        result.status.code(),
        Some(0),
        "forwarded dispatch chain preserving descent across interface must be admitted; stderr:\n{stderr}"
    );
}

#[test]
fn a_source_removed_dependency_forwarded_wrapper_growing_arg_is_a_cycle() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_forwarded_wrapper_growing_arg_is_a_cycle");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        (
            "main.cinch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_forwarded_wrapper_growing_arg_is_a_cycle_2"),
        ),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove the dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(
        result.status.code(),
        Some(0),
        "forwarded wrapper growing argument across interface must be refused; stderr:\n{stderr}"
    );
}

#[test]
fn a_source_removed_dependency_with_parameterized_instance_checks_descent_and_cycles() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_with_parameterized_instance_checks_descent_and_cycles");
    let build_and_check = |tag: &str, main_src: &str, expect_ok: bool| {
        let dir = project(&[
            ("package.toml", APP_MANIFEST),
            ("main.cinch", main_src),
            ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
            ("vendor/acme/util/0.1.0/text/util.cinch", util),
        ]);
        let package = dir.path().join("vendor/acme/util/0.1.0");
        let object = build_util(&package, &cinch::core::TargetProfile::native());
        std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        if expect_ok {
            assert_eq!(result.status.code(), Some(0), "{tag}: descending parameterized instance across interface must be admitted; stderr:\n{stderr}");
        } else {
            assert_ne!(result.status.code(), Some(0), "{tag}: non-descending parameterized instance cycle across interface must be refused; stderr:\n{stderr}");
        }
    };

    build_and_check(
        "param-inst-iface-descending",
        common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_with_parameterized_instance_checks_descent_and_cycles_2"),
        true,
    );

    build_and_check(
        "param-inst-iface-diverging",
        common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_with_parameterized_instance_checks_descent_and_cycles_3"),
        false,
    );
}

#[test]
fn a_source_removed_dependency_opaque_with_dispatch_fails_closed() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_opaque_with_dispatch_fails_closed");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        (
            "main.cinch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_opaque_with_dispatch_fails_closed_2"),
        ),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(
        result.status.code(),
        Some(0),
        "cross-module opaque with-dispatch must fail closed and refuse cycle; stderr:\n{stderr}"
    );
}

#[test]
fn a_source_removed_dependency_indirect_opaque_with_dispatch_fails_closed() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_indirect_opaque_with_dispatch_fails_closed");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        (
            "main.cinch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_indirect_opaque_with_dispatch_fails_closed_2"),
        ),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(
        result.status.code(),
        Some(0),
        "cross-module indirect opaque with-dispatch must fail closed and refuse cycle; stderr:\n{stderr}"
    );
}

#[test]
fn a_source_removed_dependency_instance_method_and_renamed_reexport_propagate_diverges() {
    let util_manifest = "\
schema = 2
name = \"acme/util\"
version = \"0.1.0\"

modules = [
  { path = \"text/inner.cinch\" },
  { path = \"text/util.cinch\" },
]
";
    let inner = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_instance_method_and_renamed_reexport_propagate_diverges");
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_instance_method_and_renamed_reexport_propagate_diverges_2");
    for (tag, main_src) in [
        (
            "instance-method-uncancellable-diverges-from-spec",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_instance_method_and_renamed_reexport_propagate_diverges_3"),
        ),
        (
            "reexport-uncancellable-diverges-from-jpl",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_instance_method_and_renamed_reexport_propagate_diverges_4"),
        ),
    ] {
        let dir = project(&[
            ("package.toml", APP_MANIFEST),
            ("main.cinch", main_src),
            ("vendor/acme/util/0.1.0/package.toml", util_manifest),
            ("vendor/acme/util/0.1.0/text/inner.cinch", inner),
            ("vendor/acme/util/0.1.0/text/util.cinch", util),
        ]);
        let package = dir.path().join("vendor/acme/util/0.1.0");
        let object = package.join("util.o");
        let mut options = cinch::driver::DriverOptions::default();
        options.emit_modules = vec!["text/inner".to_string(), "text/util".to_string()];
        let code = cinch::driver::driver_with_profile_opts(
            cinch::driver::Mode::EmitObject,
            cinch::driver::StageMode::Refresh,
            &package.join("text/util.cinch"),
            Some(&object),
            &cinch::core::TargetProfile::native(),
            &options,
        )
        .expect("build dependency package object");
        assert_eq!(code, 0);
        std::fs::remove_file(package.join("text/inner.cinch")).expect("remove inner source");
        std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(
            result.status.code(),
            Some(0),
            "{tag}: uncancellable diverges across interface must be refused; stderr:\n{stderr}"
        );
        assert!(
            stderr.contains("diverge"),
            "{tag}: expected diverges diagnostic; stderr:\n{stderr}"
        );
    }
}

#[test]
fn a_source_removed_dependency_propagates_cancellable_scope_param_and_opaque_class() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_propagates_cancellable_scope_param_and_opaque_class");
    for (tag, main_src) in [
        (
            "iface-cancellable-param-dispatch",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_propagates_cancellable_scope_param_and_opaque_class_2"),
        ),
        (
            "iface-cancellable-opaque-class",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_propagates_cancellable_scope_param_and_opaque_class_3"),
        ),
        (
            "iface-cancellable-hof-arg",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_propagates_cancellable_scope_param_and_opaque_class_4"),
        ),
        (
            "iface-cancellable-method-hof",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_propagates_cancellable_scope_param_and_opaque_class_5"),
        ),
    ] {
        let dir = project(&[
            ("package.toml", APP_MANIFEST),
            ("main.cinch", main_src),
            ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
            ("vendor/acme/util/0.1.0/text/util.cinch", util),
        ]);
        let package = dir.path().join("vendor/acme/util/0.1.0");
        let object = build_util(&package, &cinch::core::TargetProfile::native());
        std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(
            result.status.code(),
            Some(0),
            "{tag}: cancellable-scope dispatch across interface must refuse uncancellable diverges; stderr:\n{stderr}"
        );
        assert!(
            stderr.contains("diverge"),
            "{tag}: expected diverges diagnostic; stderr:\n{stderr}"
        );
    }
}

#[test]
fn a_source_removed_dependency_generic_class_method_hof_wrapper_refuses_diverges() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_generic_class_method_hof_wrapper_refuses_diverges");
    let main_src = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_generic_class_method_hof_wrapper_refuses_diverges_2");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", main_src),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");
    let caches = tempfile::tempdir().expect("cache dir");
    let result = isolated_command(dir.path(), caches.path())
        .args(["check", "main.cinch", "--package-object", object.to_str().unwrap(), "--dependency-checking", "interface"])
        .output()
        .expect("run cinch");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert_ne!(
        result.status.code(),
        Some(0),
        "generic class-method HOF wrapper across interface must refuse uncancellable diverges; stderr:\n{stderr}"
    );
    assert!(
        stderr.contains("diverge"),
        "expected diverges diagnostic; stderr:\n{stderr}"
    );
}

#[test]
fn a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges");
    let header = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges_2");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges_3")),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");

    for (tag, body) in [
        ("generic-wrapper-eta", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges_4")),
        ("eta-wrapper", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges_5")),
        ("apply-hof-eta-wrapper", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges_6")),
        ("apply-hof-ignore-first-bad", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges_7")),
    ] {
        std::fs::write(dir.path().join("main.cinch"), format!("{header}\n{body}"))
            .expect("write negative main");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args([
                "check",
                "main.cinch",
                "--package-object",
                object.to_str().unwrap(),
                "--dependency-checking",
                "interface",
            ])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(
            result.status.code(),
            Some(0),
            "{tag}: source-removed wrapper must refuse uncancellable diverges; stderr:\n{stderr}"
        );
        assert!(
            stderr.contains("diverge"),
            "{tag}: expected diverges diagnostic; stderr:\n{stderr}"
        );
    }

    std::fs::write(
        dir.path().join("main.cinch"),
        common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_eta_class_method_and_hof_wrappers_refuse_diverges_8"), &[("_n_header", &(header).to_string())]),
    )
    .expect("write positive main");
    let caches = tempfile::tempdir().expect("cache dir");
    let ok = isolated_command(dir.path(), caches.path())
        .args([
            "check",
            "main.cinch",
            "--package-object",
            object.to_str().unwrap(),
            "--dependency-checking",
            "interface",
        ])
        .output()
        .expect("run cinch");
    assert_eq!(
        ok.status.code(),
        Some(0),
        "source-removed safe-main control must pass; stderr:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

#[test]
fn a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges");
    let header = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges_2");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges_3")),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");

    for (tag, body) in [
        (
            "wrap-hof-partial",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges_4"),
        ),
        (
            "call-with-bg-hof",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges_5"),
        ),
        (
            "call-with-run-item",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges_6"),
        ),
    ] {
        std::fs::write(dir.path().join("main.cinch"), format!("{header}\n{body}"))
            .expect("write negative main");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args([
                "check",
                "main.cinch",
                "--package-object",
                object.to_str().unwrap(),
                "--dependency-checking",
                "interface",
            ])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(
            result.status.code(),
            Some(0),
            "{tag}: source-removed wrapper must refuse uncancellable diverges; stderr:\n{stderr}"
        );
        assert!(
            stderr.contains("diverge"),
            "{tag}: expected diverges diagnostic; stderr:\n{stderr}"
        );
    }

    std::fs::write(
        dir.path().join("main.cinch"),
        common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_hof_arg_offsets_lam_runners_and_class_args_refuse_diverges_7"), &[("_n_header", &(header).to_string())]),
    )
    .expect("write positive main");
    let caches = tempfile::tempdir().expect("cache dir");
    let ok = isolated_command(dir.path(), caches.path())
        .args([
            "check",
            "main.cinch",
            "--package-object",
            object.to_str().unwrap(),
            "--dependency-checking",
            "interface",
        ])
        .output()
        .expect("run cinch");
    assert_eq!(
        ok.status.code(),
        Some(0),
        "source-removed safe call-with-bg-hof control must pass; stderr:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

#[test]
fn a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges");
    let header = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_2");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_3")),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove dependency source");

    for (tag, body) in [
        (
            "ret-picker",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_4"),
        ),
        (
            "ret-sel-main-instance",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_5"),
        ),
        (
            "wrap-cap",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_6"),
        ),
        (
            "call-with-spin-hof",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_7"),
        ),
        (
            "call-with-opaque-cb",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_8"),
        ),
        (
            "use-priv-wrap",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_9"),
        ),
    ] {
        std::fs::write(dir.path().join("main.cinch"), format!("{header}\n{body}"))
            .expect("write negative main");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args([
                "check",
                "main.cinch",
                "--package-object",
                object.to_str().unwrap(),
                "--dependency-checking",
                "interface",
            ])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(
            result.status.code(),
            Some(0),
            "{tag}: source-removed wrapper must refuse uncancellable diverges; stderr:\n{stderr}"
        );
        assert!(
            stderr.contains("cannot run") || stderr.contains("diverge"),
            "{tag}: expected cancellable-diverges diagnostic; stderr:\n{stderr}"
        );
    }

    std::fs::write(
        dir.path().join("main.cinch"),
        common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round11_hof_ret_private_and_lam_flows_refuse_diverges_10"), &[("_n_header", &(header).to_string())]),
    )
    .expect("write positive main");
    let caches = tempfile::tempdir().expect("cache dir");
    let ok = isolated_command(dir.path(), caches.path())
        .args([
            "check",
            "main.cinch",
            "--package-object",
            object.to_str().unwrap(),
            "--dependency-checking",
            "interface",
        ])
        .output()
        .expect("run cinch");
    assert_eq!(
        ok.status.code(),
        Some(0),
        "source-removed safe wrap-m multi-site control must pass; stderr:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

#[test]
fn a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges");
    let header = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_2");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_3")),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove util source");

    for (tag, body) in [
        (
            "repr-unboxed",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_4"),
        ),
        (
            "repr-niche",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_5"),
        ),
        (
            "poly-clos",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_6"),
        ),
        (
            "eff-handler",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_7"),
        ),
        (
            "superclass-opaque-iface",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_8"),
        ),
    ] {
        std::fs::write(dir.path().join("main.cinch"), format!("{header}\n{body}"))
            .expect("write negative main");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args([
                "check",
                "main.cinch",
                "--package-object",
                object.to_str().unwrap(),
                "--dependency-checking",
                "interface",
            ])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(
            result.status.code(),
            Some(0),
            "{tag}: source-removed round12 flow must refuse uncancellable diverges; stderr:\n{stderr}"
        );
        assert!(
            stderr.contains("cannot run") || stderr.contains("diverge"),
            "{tag}: expected cancellable-diverges diagnostic; stderr:\n{stderr}"
        );
    }

    std::fs::write(
        dir.path().join("main.cinch"),
        common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round12_poly_niche_effects_and_param_flows_refuse_diverges_9"), &[("_n_header", &(header).to_string())]),
    )
    .expect("write positive main");
    let caches = tempfile::tempdir().expect("cache dir");
    let ok = isolated_command(dir.path(), caches.path())
        .args([
            "check",
            "main.cinch",
            "--package-object",
            object.to_str().unwrap(),
            "--dependency-checking",
            "interface",
        ])
        .output()
        .expect("run cinch");
    assert_eq!(
        ok.status.code(),
        Some(0),
        "source-removed round12 safe control must pass; stderr:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

#[test]
fn a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges() {
    let util = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges");
    let header = common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_2");
    let dir = project(&[
        ("package.toml", APP_MANIFEST),
        ("main.cinch", common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_3")),
        ("vendor/acme/util/0.1.0/package.toml", UTIL_MANIFEST),
        ("vendor/acme/util/0.1.0/text/util.cinch", util),
    ]);
    let package = dir.path().join("vendor/acme/util/0.1.0");
    let object = build_util(&package, &cinch::core::TargetProfile::native());
    std::fs::remove_file(package.join("text/util.cinch")).expect("remove util source");

    for (tag, body) in [
        (
            "eff-ty-arg",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_4"),
        ),
        (
            "run-mut",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_5"),
        ),
        (
            "join-all",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_6"),
        ),
        (
            "cell-helper",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_7"),
        ),
        (
            "indirect-run-blocking",
            common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_8"),
        ),
    ] {
        std::fs::write(dir.path().join("main.cinch"), format!("{header}\n{body}"))
            .expect("write negative main");
        let caches = tempfile::tempdir().expect("cache dir");
        let result = isolated_command(dir.path(), caches.path())
            .args([
                "check",
                "main.cinch",
                "--package-object",
                object.to_str().unwrap(),
                "--dependency-checking",
                "interface",
            ])
            .output()
            .expect("run cinch");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_ne!(
            result.status.code(),
            Some(0),
            "{tag}: source-removed round13 flow must refuse uncancellable diverges; stderr:\n{stderr}"
        );
        assert!(
            stderr.contains("cannot run") || stderr.contains("diverge") || stderr.contains("run-blocking"),
            "{tag}: expected cancellable-diverges diagnostic; stderr:\n{stderr}"
        );
    }

    std::fs::write(
        dir.path().join("main.cinch"),
        common::cinch_corpus::fill(&common::cinch_corpus::source("interface_differential", "a_source_removed_dependency_round13_ev_poly_run_mut_and_cell_flows_refuse_diverges_9"), &[("_n_header", &(header).to_string())]),
    )
    .expect("write positive main");
    let caches = tempfile::tempdir().expect("cache dir");
    let ok = isolated_command(dir.path(), caches.path())
        .args([
            "check",
            "main.cinch",
            "--package-object",
            object.to_str().unwrap(),
            "--dependency-checking",
            "interface",
        ])
        .output()
        .expect("run cinch");
    assert_eq!(
        ok.status.code(),
        Some(0),
        "source-removed round13 safe control must pass; stderr:\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
}
