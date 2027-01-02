//! Manifest-tracked gradual proof holes (`by todo` / `Proof.todo`).
//!
//! Every test routes through `common::source_frontend` / `common::drive_with_profile`
//! / `common::check` so it runs identically against BOTH the Rust seed and Stage 3.
mod common;

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;
use cinch::json_util::{parse_json, Json};
use common::source_frontend::{
    check_source_interfaces, check_sources, check_sources_profile, run_source,
};
use std::path::Path;

fn manifest_declared_assumptions(dir: &Path, entry_stem: &str) -> Vec<String> {
    let path = dir.join("build").join(format!("{entry_stem}.manifest.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read manifest {}: {e}", path.display()));
    let json = parse_json(&text).expect("parse manifest json");
    let assumptions = json.get("assumptions").expect("manifest.assumptions");
    let declared = assumptions
        .get("declared")
        .and_then(Json::as_arr)
        .expect("manifest.assumptions.declared array");
    declared
        .iter()
        .map(|v| v.as_str().expect("string declared assumption").to_string())
        .collect()
}

#[test]
fn proof_decl_by_todo_and_reason_compile_run_warn_and_record_manifest() {
    let src = common::cinch_corpus::source("gradual_todo", "proof_decl_by_todo_and_reason_compile_run_warn_and_record_manifest");
    let exit = run_source(src).expect("by todo proofs should compile and erase at runtime");
    assert_eq!(exit, 0);

    // Verify interface assumptions on the active frontend (seed or Stage 3).
    let ifaces = check_source_interfaces(src, "Main.cinch")
        .expect("check interfaces for by todo proofs");
    let main_iface = ifaces
        .iter()
        .find(|i| i.module == "Main")
        .expect("Main interface");
    assert!(
        main_iface
            .assumptions
            .declared
            .iter()
            .any(|a| a.starts_with("proof-todo Main.hole-plain:") && a.contains("x > 0")),
        "expected plain proof-todo assumption in Main.cinchif, got {:?}",
        main_iface.assumptions.declared
    );
    assert!(
        main_iface.assumptions.declared.iter().any(|a| {
            a.starts_with("proof-todo Main.hole-reason:")
                && a.contains("a < b")
                && a.contains("(prove ordering invariant later)")
        }),
        "expected reasoned proof-todo assumption in Main.cinchif, got {:?}",
        main_iface.assumptions.declared
    );

    // Verify build manifest also carries the declared assumptions on BOTH seed and Stage 3.
    let dir = common::project("gradual_todo_manifest", &[("Main.cinch", src)]);
    common::check(&dir, "Main.cinch").expect("check project");
    let declared = manifest_declared_assumptions(&dir, "Main");
    assert!(
        declared
            .iter()
            .any(|a| a.starts_with("proof-todo Main.hole-plain:") && a.contains("x > 0")),
        "expected plain proof-todo in manifest, got {declared:?}"
    );
    assert!(
        declared.iter().any(|a| {
            a.starts_with("proof-todo Main.hole-reason:")
                && a.contains("(prove ordering invariant later)")
        }),
        "expected reasoned proof-todo in manifest, got {declared:?}"
    );
    common::cleanup(&dir);

    // On the Rust seed, also directly inspect the structured compiler warning diagnostics.
    if common::external_frontend::configured()
        .expect("frontend selector")
        .is_none()
    {
        let prelude = cinch::driver::parse_prelude(&[]).expect("parse prelude");
        let user = cinch::driver::parse_source(
            src,
            "Main.cinch",
            &prelude.base,
            &std::collections::HashMap::new(),
        )
        .expect("parse");
        let mut hashes = std::collections::HashMap::new();
        let mut files = std::collections::HashMap::new();
        let mut fixities = prelude.fixities.clone();
        for (m, f) in &user.fixities {
            fixities.insert(m.clone(), f.clone());
        }
        for m in &user.modules {
            hashes.insert(m.name.text.clone(), cinch::interface::content_hash(src));
            files.insert(m.name.text.clone(), "Main.cinch".to_string());
        }
        let mut scx = cinch::check::StagingCx::default();
        scx.fixities = fixities;
        scx.files = files;
        scx.entry_modules = user.modules.iter().map(|m| m.name.text.clone()).collect();
        let (_, _, _, diags) = cinch::check::check_program_multi_full(
            &prelude.modules,
            &user.modules,
            &hashes,
            &scx,
            &[],
            &TargetProfile::native(),
        )
        .expect("seed check_program_multi_full");
        let todo_warnings: Vec<_> = diags
            .iter()
            .filter(|d| d.code == "proof-todo" && !d.informational)
            .collect();
        assert_eq!(todo_warnings.len(), 2, "expected 2 proof-todo warnings, got {diags:?}");
        assert!(
            todo_warnings
                .iter()
                .any(|d| d.message.contains("unfinished proof (`by todo`)") && d.message.contains("x > 0")),
            "unexpected warning messages: {todo_warnings:?}"
        );
        assert!(
            todo_warnings.iter().any(|d| {
                d.message.contains("unfinished proof (`by todo`)")
                    && d.message.contains("prove ordering invariant later")
            }),
            "unexpected warning messages: {todo_warnings:?}"
        );
    }
}

#[test]
fn forwarding_an_unfinished_proof_retains_its_source_obligation() {
    let source = common::cinch_corpus::source("gradual_todo", "forwarded_proof");
    let interfaces = check_source_interfaces(source, "Main.cinch").expect("check forwarded proof");
    let main = interfaces
        .iter()
        .find(|i| i.module == "Main")
        .expect("Main interface");
    // The Rust seed also lists the lemmas that forward the obligation.
    let original: Vec<_> = main
        .assumptions
        .declared
        .iter()
        .filter(|a| a.starts_with("proof-todo Main.pending:"))
        .collect();
    assert_eq!(original.len(), 1, "{:?}", main.assumptions.declared);
    assert!(original[0].contains("source obligation"), "{original:?}");
}

#[test]
fn fin_bound_and_refinement_witness_by_todo_run_cleanly() {
    let src = common::cinch_corpus::source("gradual_todo", "fin_bound_and_refinement_witness_by_todo_run_cleanly");
    let exit = run_source(src).expect("Fin and refinement by todo should compile and run");
    assert_eq!(exit, 0);

    let ifaces = check_source_interfaces(src, "Main.cinch").expect("check interfaces");
    let main_iface = ifaces.iter().find(|i| i.module == "Main").expect("Main iface");
    assert!(
        main_iface
            .assumptions
            .declared
            .iter()
            .any(|a| a.contains("Main.make-fin") && a.contains("caller guarantees i < n")),
        "missing make-fin todo assumption: {:?}",
        main_iface.assumptions.declared
    );
    assert!(
        main_iface
            .assumptions
            .declared
            .iter()
            .any(|a| a.contains("Main.make-pos") && a.contains("non-zero invariant")),
        "missing make-pos todo assumption: {:?}",
        main_iface.assumptions.declared
    );

    // Also verify `narrow ... with (by todo)` on the Rust seed (which parses `narrow`).
    if common::external_frontend::configured()
        .expect("frontend selector")
        .is_none()
    {
        let narrow_src = common::cinch_corpus::source("gradual_todo", "fin_bound_and_refinement_witness_by_todo_run_cleanly_2");
        let code = cinch::driver::run_source(narrow_src).expect("narrow with by todo");
        assert_eq!(code, 0);
        let (_, nifaces) = cinch::driver::check_sources_ifaces(narrow_src, "Main.cinch")
            .expect("narrow ifaces");
        let m = nifaces.iter().find(|i| i.module == "Main").expect("Main");
        assert!(
            m.assumptions
                .declared
                .iter()
                .any(|a| a.contains("Main.promote") && a.contains("assumed big")),
            "expected promote narrow todo assumption, got {:?}",
            m.assumptions.declared
        );
    }
}

#[test]
fn or_else_fallback_only_warns_and_records_when_needed() {
    // Case 1: `omega` succeeds -> NO `proof-todo` assumption and NO warning!
    let proved_src = common::cinch_corpus::source("gradual_todo", "or_else_fallback_only_warns_and_records_when_needed");
    let proved_ifaces =
        check_source_interfaces(proved_src, "Main.cinch").expect("omega <|> todo succeeds");
    let main_proved = proved_ifaces
        .iter()
        .find(|i| i.module == "Main")
        .expect("Main iface");
    assert!(
        !main_proved
            .assumptions
            .declared
            .iter()
            .any(|a| a.starts_with("proof-todo")),
        "omega succeeded, so NO proof-todo assumption should be recorded, got {:?}",
        main_proved.assumptions.declared
    );
    // Even under `--deny-todo`, `by omega <|> todo` MUST pass when `omega` discharges the goal!
    let strict_todo = TargetProfile {
        deny_todo: true,
        ..TargetProfile::native()
    };
    check_sources_profile(proved_src, "Main.cinch", &strict_todo)
        .expect("by omega <|> todo should pass --deny-todo when omega succeeds");

    // Case 2: `omega` fails -> `todo` catches it, warns, and records the assumption!
    let fallback_src = common::cinch_corpus::source("gradual_todo", "or_else_fallback_only_warns_and_records_when_needed_2");
    let fallback_ifaces =
        check_source_interfaces(fallback_src, "Main.cinch").expect("omega; todo fallback");
    let main_fb = fallback_ifaces
        .iter()
        .find(|i| i.module == "Main")
        .expect("Main iface");
    assert!(
        main_fb.assumptions.declared.iter().any(|a| {
            a.starts_with("proof-todo Main.gradual:")
                && a.contains("i < n")
                && a.contains("(needs caller precondition)")
        }),
        "expected fallback proof-todo assumption, got {:?}",
        main_fb.assumptions.declared
    );
}

#[test]
fn soundness_refuses_by_todo_in_non_prop_position() {
    for (label, body) in [
        ("int value", common::cinch_corpus::source("gradual_todo", "soundness_refuses_by_todo_in_non_prop_position_2")),
        ("unit value", common::cinch_corpus::source("gradual_todo", "soundness_refuses_by_todo_in_non_prop_position_3")),
        ("first-class value", common::cinch_corpus::source("gradual_todo", "soundness_refuses_by_todo_in_non_prop_position_4")),
    ] {
        let src = common::cinch_corpus::fill(&common::cinch_corpus::source("gradual_todo", "soundness_refuses_by_todo_in_non_prop_position"), &[("_n_body", &(body).to_string())]);
        let err = check_sources(&src, "Main.cinch")
            .expect_err(&format!("{label}: Proof.todo must be refused outside Prop"));
        assert!(
            err.contains("needs an expected proposition"),
            "{label}: expected 'needs an expected proposition', got {err}"
        );
    }
}

#[test]
fn strict_modes_hard_reject_by_todo() {
    // 1. Module-level `#[profile("jpl")]` hard-rejects `by todo`.
    let jpl_src = common::cinch_corpus::source("gradual_todo", "strict_modes_hard_reject_by_todo");
    let jpl_err = check_sources(jpl_src, "Main.cinch")
        .expect_err("by todo must be forbidden under #[profile(\"jpl\")]");
    assert!(
        jpl_err.contains("forbidden under the `jpl` profile"),
        "expected jpl rejection message, got {jpl_err}"
    );

    // 2. Module-level `#[deny-warnings]` hard-rejects `by todo`.
    let mod_deny_src = common::cinch_corpus::source("gradual_todo", "strict_modes_hard_reject_by_todo_2");
    let mod_deny_err = check_sources(mod_deny_src, "Main.cinch")
        .expect_err("by todo must be rejected under module #[deny-warnings]");
    assert!(
        mod_deny_err.contains("denied by `#[deny-warnings]`"),
        "expected deny-warnings rejection message, got {mod_deny_err}"
    );

    // 3. Per-definition `#[deny-warnings]` hard-rejects `by todo`.
    let fn_deny_src = common::cinch_corpus::source("gradual_todo", "strict_modes_hard_reject_by_todo_3");
    let fn_deny_err = check_sources(fn_deny_src, "Main.cinch")
        .expect_err("by todo must be rejected under definition #[deny-warnings]");
    assert!(
        fn_deny_err.contains("denied by `#[deny-warnings]`"),
        "expected per-definition deny-warnings rejection, got {fn_deny_err}"
    );

    // 4. `--deny-todo` profile/CLI flag hard-rejects `by todo` on BOTH seed and Stage 3.
    let plain_src = common::cinch_corpus::source("gradual_todo", "strict_modes_hard_reject_by_todo_4");
    let deny_profile = TargetProfile {
        deny_todo: true,
        ..TargetProfile::native()
    };
    let deny_err = check_sources_profile(plain_src, "Main.cinch", &deny_profile)
        .expect_err("by todo must be rejected under --deny-todo");
    assert!(
        deny_err.contains("forbidden by `--deny-todo`"),
        "expected --deny-todo rejection message, got {deny_err}"
    );

    // Also test via project directory + `drive_with_profile`.
    let dir = common::project("gradual_todo_deny_flag", &[("Main.cinch", plain_src)]);
    let drive_err = common::drive_with_profile(
        Mode::Check,
        StageMode::Refresh,
        &dir,
        "Main.cinch",
        None,
        &deny_profile,
    )
    .expect_err("drive_with_profile --deny-todo should reject");
    assert!(
        drive_err.contains("forbidden by `--deny-todo`"),
        "expected --deny-todo rejection from drive_with_profile, got {drive_err}"
    );
    common::cleanup(&dir);
}

#[test]
fn transitive_manifest_accounting_across_modules() {
    let lib_src = common::cinch_corpus::source("gradual_todo", "transitive_manifest_accounting_across_modules");
    let main_src = common::cinch_corpus::source("gradual_todo", "transitive_manifest_accounting_across_modules_2");
    let dir = common::project(
        "gradual_todo_transitive",
        &[("Lib.cinch", lib_src), ("Main.cinch", main_src)],
    );
    common::check(&dir, "Main.cinch").expect("multi-module project checks");

    let lib_iface = common::project_interface(&dir, "Main.cinch", "Lib");
    let main_iface = common::project_interface(&dir, "Main.cinch", "Main");
    assert!(
        lib_iface.assumptions.declared.iter().any(|a| {
            a.starts_with("proof-todo Lib.mk-index:")
                && a.contains("i < n")
                && a.contains("(upstream library invariant)")
        }),
        "Lib.cinchif should record its proof-todo assumption, got {:?}",
        lib_iface.assumptions.declared
    );
    assert!(
        !main_iface
            .assumptions
            .declared
            .iter()
            .any(|a| a.starts_with("proof-todo")),
        "Main.cinchif itself has no proof-todo, got {:?}",
        main_iface.assumptions.declared
    );

    // Main's build manifest MUST transitively include Lib's unfinished proof!
    let declared = manifest_declared_assumptions(&dir, "Main");
    assert!(
        declared.iter().any(|a| {
            a.starts_with("proof-todo Lib.mk-index:")
                && a.contains("i < n")
                && a.contains("(upstream library invariant)")
        }),
        "Main.manifest.json must transitively carry Lib's proof-todo, got {declared:?}"
    );
    let code = common::run(&dir, "Main.cinch");
    assert_eq!(code, 0);
    common::cleanup(&dir);
}

#[test]
fn ordinary_identifier_named_todo_still_works() {
    let src = common::cinch_corpus::source("gradual_todo", "ordinary_identifier_named_todo_still_works");
    let exit = run_source(src).expect("ordinary identifier `todo` must keep working");
    assert_eq!(exit, 0);

    let ifaces = check_source_interfaces(src, "Main.cinch").expect("check interfaces");
    let main_iface = ifaces.iter().find(|i| i.module == "Main").expect("Main iface");
    assert!(
        !main_iface
            .assumptions
            .declared
            .iter()
            .any(|a| a.starts_with("proof-todo")),
        "ordinary `todo` function must not record proof-todo assumptions: {:?}",
        main_iface.assumptions.declared
    );
}
