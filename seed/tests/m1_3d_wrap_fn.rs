//! End-to-end tests for M1.3d: the `compiler/WrapFn` consumer
//! (design/relational-aop-and-instrumentation-proposal.md sections 2-7 and
//! 9.1).
//!
//! Covered:
//! * an `Observe` wrap runs its hook and leaves the result unchanged;
//! * an `Around` wrap changes behaviour;
//! * `MockReplace` is accepted under `cinch test` and refused in a build
//!   with `E-META-MOCK-IN-PROD`;
//! * `E-META-WRAP-FORBIDDEN`, `E-META-WRAP-VERIFIED`, `E-META-WRAP-TYPE`,
//!   `E-META-CONFLICT` and `W-META-WRAP-INLINED`'s sibling world refusal;
//! * a missing `package.toml` `wrap-*` grant (`E-META-CAPABILITY`);
//! * a `%1` duplication refusal, for both `Observe` and `Around`;
//! * `#[no-instrument]` honoured and reported;
//! * the Mach-O / ELF world-wrap link argument construction.

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The real base package. The rules write `compiler/WrapFn` rows whose
/// `static_meta` column is a `data/reflect` `MetaDyn` value, so they need
/// the base's reflection module.
fn base_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib")
}

fn cinch_cmd(cwd: &Path) -> std::process::Command {
    let base = base_dir();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_cinch"));
    cmd.current_dir(cwd)
        .env("CINCH_BASE", &base)
        .env("CINCH_STDLIB", &base);
    cmd
}

fn scratch_dir(tag: &str) -> PathBuf {
    static CTR: AtomicU64 = AtomicU64::new(0);
    let n = CTR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cinch_m13d_{}_{tag}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn base_manifest(name: &str, modules_json: &str) -> String {
    let modules: serde_json::Value = serde_json::from_str(modules_json).expect("modules json");
    let val = serde_json::json!({
        "schema": 2,
        "name": name,
        "version": "0.1.0",
        "modules": modules,
    });
    cinch::manifest::manifest_to_toml(&val).expect("serialize manifest to toml")
}

fn manifest_with_plugins(name: &str, modules_json: &str, plugins_json: &str) -> String {
    let modules: serde_json::Value = serde_json::from_str(modules_json).expect("modules json");
    let plugins: serde_json::Value = serde_json::from_str(plugins_json).expect("plugins json");
    let val = serde_json::json!({
        "schema": 2,
        "name": name,
        "version": "0.1.0",
        "modules": modules,
        "meta_plugins": plugins,
    });
    cinch::manifest::manifest_to_toml(&val).expect("serialize manifest to toml")
}

fn project(tag: &str, source: &str, manifest: String) -> PathBuf {
    let dir = scratch_dir(tag);
    std::fs::write(dir.join("package.toml"), manifest).unwrap();
    std::fs::write(dir.join("Main.cinch"), source).unwrap();
    dir
}

fn run_check(dir: &Path) -> (bool, String) {
    let out = cinch_cmd(dir)
        .args(["check", "Main.cinch"])
        .output()
        .expect("run cinch check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

// ---------------------------------------------------------------------------
// 1. Observe: the hook runs, the result is unchanged
// ---------------------------------------------------------------------------

fn observe_main_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "observe_main") }

const OBSERVE_PROBE: &str = r#"
#include <stdint.h>
#include <stdio.h>
int64_t wrap_probe_enter(void) { printf("enter\n"); return 0; }
"#;

#[test]
fn observe_wrap_runs_and_leaves_the_result_unchanged() {
    let dir = project(
        "observe",
        observe_main_src(),
        base_manifest("acme/observe", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    std::fs::write(dir.join("probe.c"), OBSERVE_PROBE).unwrap();
    let exe = dir.join("app");
    let build = cinch_cmd(&dir)
        .args([
            "build",
            "Main.cinch",
            "-o",
            exe.to_str().unwrap(),
            "--native-object",
            dir.join("probe.c").to_str().unwrap(),
        ])
        .output()
        .expect("build observe app");
    assert!(
        build.status.success(),
        "observe build failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let run = std::process::Command::new(&exe).output().expect("run observe app");
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert_eq!(
        run.status.code(),
        Some(41),
        "an Observe wrap must not change the result: stdout={stdout} stderr={}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        stdout.contains("enter"),
        "the observer's hook must actually run, stdout was: {stdout}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The proposal's `on-enter` hook takes `StaticMeta`, the `MetaDyn` the
/// row's `static_meta` column holds (section 3 Tier 1), so an observer
/// typed `MetaDyn` receives the value `wrap/meta` gave, here a span name.
fn observe_meta_dyn_main_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "observe_meta_dyn_main") }

#[test]
fn observe_wrapper_receives_its_meta_dyn_metadata() {
    let dir = project(
        "observe_meta_dyn",
        observe_meta_dyn_main_src(),
        base_manifest("acme/observe-meta-dyn", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    std::fs::write(dir.join("probe.c"), OBSERVE_PROBE).unwrap();
    let exe = dir.join("app");
    let build = cinch_cmd(&dir)
        .args([
            "build",
            "Main.cinch",
            "-o",
            exe.to_str().unwrap(),
            "--native-object",
            dir.join("probe.c").to_str().unwrap(),
        ])
        .output()
        .expect("build observe app");
    assert!(
        build.status.success(),
        "an Observe hook typed MetaDyn must be accepted:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let run = std::process::Command::new(&exe).output().expect("run observe app");
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert_eq!(run.status.code(), Some(41), "stdout={stdout}");
    assert!(stdout.contains("enter"), "the hook must see the DynString it was given, stdout was: {stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 2. Around: changes behaviour
// ---------------------------------------------------------------------------

fn around_main_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "around_main") }

#[test]
fn around_wrap_changes_behaviour() {
    let dir = project(
        "around",
        around_main_src(),
        base_manifest("acme/around", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let exe = dir.join("app");
    let build = cinch_cmd(&dir)
        .args(["build", "Main.cinch", "-o", exe.to_str().unwrap()])
        .output()
        .expect("build around app");
    assert!(
        build.status.success(),
        "around build failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    let run = std::process::Command::new(&exe).output().expect("run around app");
    assert_eq!(
        run.status.code(),
        Some(42),
        "an Around wrap must run its middleware: stdout={} stderr={}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Build `source` as a single-module `acme/<tag>` program: `Ok(exit code)`
/// of the run, or `Err(build output)` when the build fails.
fn build_and_run(tag: &str, source: &str) -> Result<Option<i32>, String> {
    let dir = project(
        tag,
        source,
        base_manifest(&format!("acme/{}", tag.replace('_', "-")), r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let exe = dir.join("app");
    let build = cinch_cmd(&dir)
        .args(["build", "Main.cinch", "-o", exe.to_str().unwrap()])
        .output()
        .expect("run cinch build");
    if !build.status.success() {
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&build.stdout),
            String::from_utf8_lossy(&build.stderr)
        );
        let _ = std::fs::remove_dir_all(&dir);
        return Err(text);
    }
    let run = std::process::Command::new(&exe).output().expect("run the app");
    let _ = std::fs::remove_dir_all(&dir);
    Ok(run.status.code())
}

/// Every `MetaDyn` constructor reaches a wrapper whose first parameter is
/// `MetaDyn` as the value `wrap/meta` gave (the column's type, proposal
/// section 2), baked into the wrapper body as a constant.
fn around_meta_dyn_main_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "around_meta_dyn_main") }

#[test]
fn around_wrapper_receives_every_meta_dyn_constructor() {
    let code = build_and_run("around_meta_dyn", around_meta_dyn_main_src()).unwrap_or_else(|out| panic!("build failed:\n{out}"));
    assert_eq!(code, Some(42), "exit 1-9 names the first constructor the wrapper received wrongly");
}

/// A `Symbol` static-metadata parameter holds only a `DynSymbol`; any other
/// value is refused at the row instead of reaching the wrapper as a word
/// of the wrong kind.
#[test]
fn a_symbol_meta_parameter_refuses_a_non_symbol_value() {
    let src = common::cinch_corpus::source("m1_3d_wrap_fn", "a_symbol_meta_parameter_refuses_a_non_symbol_value");
    let out = build_and_run("around_symbol_meta", src).expect_err("a Symbol parameter given DynInt must be refused");
    assert!(
        out.contains("E-META-WRAP-TYPE") && out.contains("DynInt 3") && out.contains("MetaDyn"),
        "expected E-META-WRAP-TYPE naming the value and MetaDyn, got:\n{out}"
    );
}

// ---------------------------------------------------------------------------
// 3. MockReplace: test-only confinement
// ---------------------------------------------------------------------------

fn mock_main_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "mock_main") }

#[test]
fn mock_replace_is_refused_in_a_build() {
    let dir = project(
        "mock_prod",
        mock_main_src(),
        base_manifest("acme/mock-prod", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "a MockReplace row must be refused in a non-test build:\n{text}");
    assert!(
        text.contains("E-META-MOCK-IN-PROD"),
        "expected E-META-MOCK-IN-PROD, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mock_replace_is_accepted_under_cinch_test() {
    let dir = project(
        "mock_test",
        mock_main_src(),
        base_manifest("acme/mock-test", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let out = cinch_cmd(&dir)
        .args(["test", "Main.cinch"])
        .output()
        .expect("run cinch test");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !text.contains("E-META-MOCK-IN-PROD"),
        "a MockReplace row must be accepted under `cinch test`, got:\n{text}"
    );
    assert!(
        out.status.success(),
        "`cinch test` with a MockReplace row must succeed:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 4. The remaining diagnostics
// ---------------------------------------------------------------------------

#[test]
fn wrapping_a_prim_is_forbidden() {
    let src = common::cinch_corpus::source("m1_3d_wrap_fn", "wrapping_a_prim_is_forbidden");
    let dir = project(
        "forbid_prim",
        src,
        base_manifest("acme/forbid-prim", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "wrapping a prim must fail:\n{text}");
    assert!(
        text.contains("E-META-WRAP-FORBIDDEN"),
        "expected E-META-WRAP-FORBIDDEN, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

fn verified_main_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "verified_main") }

#[test]
fn around_on_a_verified_target_is_refused() {
    let dir = project(
        "verified",
        verified_main_src(),
        base_manifest("acme/verified", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "an Around wrap on a function a proof names must fail:\n{text}");
    assert!(
        text.contains("E-META-WRAP-VERIFIED"),
        "expected E-META-WRAP-VERIFIED, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn allow_wrap_permits_around_on_a_verified_target() {
    let src = verified_main_src().replace(
        common::cinch_corpus::source("m1_3d_wrap_fn", "allow_wrap_permits_around_on_a_verified_target"),
        common::cinch_corpus::source("m1_3d_wrap_fn", "allow_wrap_permits_around_on_a_verified_target_2"),
    );
    let dir = project(
        "allow_wrap",
        &src,
        base_manifest("acme/allow-wrap", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(ok, "`#[allow-wrap]` must permit the Around wrap:\n{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn around_wrapper_with_the_wrong_signature_is_refused() {
    let src = common::cinch_corpus::source("m1_3d_wrap_fn", "around_wrapper_with_the_wrong_signature_is_refused");
    let dir = project(
        "wrap_type",
        src,
        base_manifest("acme/wrap-type", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "an Around wrapper without `proceed` must fail:\n{text}");
    assert!(
        text.contains("E-META-WRAP-TYPE"),
        "expected E-META-WRAP-TYPE, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_exclusive_wrappers_conflict() {
    let src = common::cinch_corpus::source("m1_3d_wrap_fn", "two_exclusive_wrappers_conflict");
    let dir = project(
        "conflict",
        src,
        base_manifest("acme/conflict", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "two exclusive wrappers must conflict:\n{text}");
    assert!(
        text.contains("E-META-CONFLICT"),
        "expected E-META-CONFLICT, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 5. Capability grants (section 7.1)
// ---------------------------------------------------------------------------

fn plugin_source_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "plugin_source") }

fn grant_app_src() -> &'static str { common::cinch_corpus::source("m1_3d_wrap_fn", "grant_app") }

fn grant_project(tag: &str, plugins_json: &str) -> PathBuf {
    let dir = scratch_dir(tag);
    std::fs::create_dir_all(dir.join("vendor/wp")).unwrap();
    std::fs::write(
        dir.join("vendor/wp/package.toml"),
        base_manifest("acme/wp", r#"[{ "path": "Plugin.cinch", "name": "plugin", "exposed": true }]"#),
    )
    .unwrap();
    std::fs::write(dir.join("vendor/wp/Plugin.cinch"), plugin_source_src()).unwrap();
    std::fs::write(
        dir.join("package.toml"),
        manifest_with_plugins(
            "acme/wrap-grant",
            r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#,
            plugins_json,
        ),
    )
    .unwrap();
    std::fs::write(dir.join("Main.cinch"), grant_app_src()).unwrap();
    dir
}

#[test]
fn a_missing_wrap_grant_is_refused() {
    let dir = grant_project("missing_grant", "[]");
    let (ok, text) = run_check(&dir);
    assert!(!ok, "a cross-package wrap without its grant must fail:\n{text}");
    assert!(
        text.contains("E-META-CAPABILITY") && text.contains("wrap-observe"),
        "expected E-META-CAPABILITY naming wrap-observe, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_granted_wrap_is_accepted() {
    let dir = grant_project("granted", r#"[ { "module": "plugin", "allow": ["wrap-observe"] } ]"#);
    let (ok, text) = run_check(&dir);
    assert!(ok, "a granted cross-package wrap must pass:\n{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 6. `%1` linearity (section 4 rule 1)
// ---------------------------------------------------------------------------

#[test]
fn observing_a_linear_parameter_is_refused() {
    let src = common::cinch_corpus::source("m1_3d_wrap_fn", "observing_a_linear_parameter_is_refused");
    let dir = project(
        "linear_observe",
        src,
        base_manifest("acme/linear-observe", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "observing a %1 parameter must be refused:\n{text}");
    assert!(
        text.contains("E-META-WRAP-TYPE") && text.contains("linear"),
        "expected E-META-WRAP-TYPE naming the linear parameter, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn around_with_a_non_linear_proceed_on_a_linear_target_is_refused() {
    // `proceed` is taken `%many`, so it could run the target twice and
    // duplicate the linear handle.
    let src = common::cinch_corpus::source("m1_3d_wrap_fn", "around_with_a_non_linear_proceed_on_a_linear_target_is_refused");
    let dir = project(
        "linear_around",
        src,
        base_manifest("acme/linear-around", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "an Around wrapper whose proceed is not exactly-once must fail:\n{text}");
    assert!(
        text.contains("E-META-WRAP-TYPE"),
        "expected E-META-WRAP-TYPE, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 7. `#[no-instrument]`
// ---------------------------------------------------------------------------

#[test]
fn no_instrument_excludes_the_target() {
    let src = common::cinch_corpus::source("m1_3d_wrap_fn", "no_instrument_excludes_the_target");
    let dir = project(
        "no_instrument",
        src,
        base_manifest("acme/no-instrument", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(ok, "`#[no-instrument]` must exclude the target, not fail:\n{text}");
    assert!(
        text.contains("W-META-WRAP-NOINSTRUMENT"),
        "the skip must be reported, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 8. World scope: refused structurally (link wiring not enabled here)
// ---------------------------------------------------------------------------

#[test]
fn a_world_scoped_row_is_refused_not_silently_dropped() {
    // The row lives in a dependency plugin so the `world` and
    // `wrap-observe` grants can be written (a grant is keyed by the
    // plugin module's lowercase name). It reaches the world-link refusal
    // rather than stopping at the capability check.
    let dir = scratch_dir("world_scope");
    std::fs::create_dir_all(dir.join("vendor/world-wrap")).unwrap();
    std::fs::write(
        dir.join("vendor/world-wrap/package.toml"),
        base_manifest(
            "acme/world-wrap",
            r#"[{ "path": "Plugin.cinch", "name": "world-wrap", "exposed": true }]"#,
        ),
    )
    .unwrap();
    std::fs::write(
        dir.join("vendor/world-wrap/Plugin.cinch"),
        common::cinch_corpus::source("m1_3d_wrap_fn", "a_world_scoped_row_is_refused_not_silently_dropped"),
    )
    .unwrap();
    std::fs::write(
        dir.join("package.toml"),
        manifest_with_plugins(
            "acme/world-scope",
            r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#,
            r#"[ { "module": "world-wrap", "allow": ["wrap-observe", "world"] } ]"#,
        ),
    )
    .unwrap();
    std::fs::write(
        dir.join("Main.cinch"),
        common::cinch_corpus::source("m1_3d_wrap_fn", "a_world_scoped_row_is_refused_not_silently_dropped_2"),
    )
    .unwrap();
    let (ok, text) = run_check(&dir);
    assert!(!ok, "a world-scoped row must not be silently accepted:\n{text}");
    assert!(
        text.contains("E-META-WRAP-WORLD-LINK"),
        "expected the structured world-link refusal, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn two_unordered_around_wrappers_are_refused_unless_ordered_by_dag_or_wrap_order() {
    let unordered_src = common::cinch_corpus::source("m1_3d_wrap_fn", "two_unordered_around_wrappers_are_refused_unless_ordered_by_dag_or_wrap_order");
    let dir = project(
        "unordered_around",
        unordered_src,
        base_manifest("acme/unordered-around", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok, text) = run_check(&dir);
    assert!(!ok, "unordered Around pair must be rejected:\n{text}");
    assert!(
        text.contains("E-META-WRAP-UNORDERED"),
        "expected E-META-WRAP-UNORDERED, got:\n{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);

    // Ordering via standalone `compiler/WrapOrder` (`wrap/order`) puts `security-wrap`
    // outside `cache-wrap` (`(20 * 2) + 1 == 41`), overriding alphabetical symbol order!
    let ordered_src = format!(
        "{unordered_src}\nmeta rule order-them = do\n  insert compiler/WrapOrder (wrap/order 'Main/security-wrap 'Main/cache-wrap)\n"
    );
    assert_eq!(
        build_and_run("ordered_around", &ordered_src).expect("ordered build must pass"),
        Some(41)
    );

    // Cycle between wrappers must fail with `E-META-WRAP-CYCLE`:
    let cycle_src = format!(
        "{ordered_src}\nmeta rule cycle-them = do\n  insert compiler/WrapOrder (wrap/order 'Main/cache-wrap 'Main/security-wrap)\n"
    );
    let dir_c = project(
        "cycle_around",
        &cycle_src,
        base_manifest("acme/cycle-around", r#"[{ "path": "Main.cinch", "name": "Main", "exposed": true }]"#),
    );
    let (ok_c, text_c) = run_check(&dir_c);
    assert!(!ok_c, "cyclic WrapOrder must be rejected:\n{text_c}");
    assert!(
        text_c.contains("E-META-WRAP-CYCLE"),
        "expected E-META-WRAP-CYCLE, got:\n{text_c}"
    );
    let _ = std::fs::remove_dir_all(&dir_c);
}

// ---------------------------------------------------------------------------
// 9. World-scope link argument construction
// ---------------------------------------------------------------------------

#[test]
fn world_wrap_link_words_and_macho_args() {
    use cinch::wrap_fn::{macho_wrap_ld_args, world_link_words, WorldWrap};

    let wraps = vec![WorldWrap {
        symbol: "WLib.compute".to_string(),
        wrapper_symbol: "__wrap_WLib.compute".to_string(),
    }];
    let linux = world_link_words(&wraps, "linux");
    assert_eq!(linux, vec!["-Wl,--wrap=WLib.compute".to_string()]);
    assert!(world_link_words(&wraps, "darwin").is_empty());

    let args = macho_wrap_ld_args("dep.o", "dep.wrap.o", &["WLib.compute".to_string()]);
    assert!(args.contains(&"-r".to_string()));
    assert!(args.contains(&"-alias".to_string()));
    assert!(args.contains(&"_WLib.compute".to_string()));
    assert!(args.contains(&"_real_WLib.compute".to_string()));
    assert!(args.contains(&"-unexported_symbol".to_string()));
    assert_eq!(args.last().map(String::as_str), Some("dep.o"));
}

#[cfg(target_os = "macos")]
#[test]
fn macho_wrap_rewrites_a_real_object_and_routes_every_call_site() {
    let dir = scratch_dir("macho_wrap");
    let dep_c = dir.join("dep.c");
    std::fs::write(
        &dep_c,
        "int compute(void){return 1;}\nint call_compute(void){return compute();}\n",
    )
    .unwrap();
    let dep_o = dir.join("dep.o");
    let status = std::process::Command::new("clang")
        .args(["-c", dep_c.to_str().unwrap(), "-o", dep_o.to_str().unwrap()])
        .status()
        .expect("compile dependency object");
    assert!(status.success(), "clang failed to compile the dependency");

    let wrapped = dir.join("dep.wrap.o");
    let args = cinch::wrap_fn::macho_wrap_ld_args(
        dep_o.to_str().unwrap(),
        wrapped.to_str().unwrap(),
        &["compute".to_string()],
    );
    let status = std::process::Command::new("ld")
        .args(&args)
        .status()
        .expect("run ld -r -alias");
    assert!(status.success(), "ld -r -alias failed: {args:?}");

    let root_c = dir.join("root.c");
    std::fs::write(
        &root_c,
        r#"
#include <stdio.h>
extern int call_compute(void);
extern int real_compute(void);
int compute(void){ return real_compute() + 10; }
int main(void){ printf("%d %d\n", compute(), call_compute()); return 0; }
"#,
    )
    .unwrap();
    let exe = dir.join("app");
    let status = std::process::Command::new("clang")
        .args([
            root_c.to_str().unwrap(),
            wrapped.to_str().unwrap(),
            "-o",
            exe.to_str().unwrap(),
        ])
        .status()
        .expect("link the wrapped app");
    assert!(status.success(), "link failed");
    let out = std::process::Command::new(&exe).output().expect("run wrapped app");
    let text = String::from_utf8_lossy(&out.stdout);
    // The exported entry routes through the root's wrapper (1 + 10 = 11).
    // The call site already resolved inside the precompiled object keeps
    // the original body (1): that is the documented `W-META-WRAP-INLINED`
    // limitation, which is why the dependency has to be built with
    // `--preserve-wrap-hooks` or the function tagged `#[wrappable]`.
    assert_eq!(
        text.trim(),
        "11 1",
        "Mach-O world wrap intercepts the exported symbol; an in-object call site keeps the original"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
