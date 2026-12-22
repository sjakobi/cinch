//! Port of tooling/tests/test_run_stage_targets.py, test_build_slots.py,
//! and Stage 3 wrapper/status tests from test_verify_bootstrap.py.
#[path = "../../../seed/tests/common/corpus_expect.rs"]
mod corpus_expect;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

use cinch_bootstrap::bootstrap::BootstrapContext;
use cinch_bootstrap::build_slots;
use cinch_bootstrap::json::{self, Json};
use cinch_bootstrap::sha256;
use cinch_bootstrap::stage_targets::{
    compile_client_with_runner, parse_cargo_test_output, published_stage3_status,
    selected_stage_inputs, target_artifacts_match, TargetRow,
};
use cinch_bootstrap::sys::TempDir;

static SLOT_ENV_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn test_child_output_cannot_hide_a_successful_test() {
    let text = "test first ... child output\nok\n\
                test second ... ok\n\
                test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n";
    let row = parse_cargo_test_output("fixture", 0, text);
    assert_eq!(
        row,
        TargetRow {
            target: "fixture".into(),
            exit: 0,
            passed: 2,
            failed: vec![],
            failed_count: 0,
            standalone_invocations: None,
            selected_invocations: None,
        }
    );
}

#[test]
fn test_child_output_cannot_hide_a_failed_test() {
    let text = "test failed_case ... child output\nFAILED\n\
                test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n";
    let row = parse_cargo_test_output("fixture", 101, text);
    assert_eq!(
        row,
        TargetRow {
            target: "fixture".into(),
            exit: 101,
            passed: 0,
            failed: vec![],
            failed_count: 1,
            standalone_invocations: None,
            selected_invocations: None,
        }
    );
}

#[test]
fn test_aborted_runs_keep_exit_status_and_partial_counts() {
    let text = "test first ... ok\nprocess aborted\n";
    let row = parse_cargo_test_output("fixture", 101, text);
    assert_eq!(
        row,
        TargetRow {
            target: "fixture".into(),
            exit: 101,
            passed: 1,
            failed: vec![],
            failed_count: 0,
            standalone_invocations: None,
            selected_invocations: None,
        }
    );
}

#[test]
fn test_existing_failure_names_are_preserved() {
    let text = "test failed_case ... FAILED\n\
                test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;\n";
    let row = parse_cargo_test_output("fixture", 101, text);
    assert_eq!(row.failed, vec!["failed_case".to_string()]);
    assert_eq!(row.failed_count, 1);
}

#[test]
fn test_reused_target_checks_package_bytes_and_absolute_paths() {
    let temp = TempDir::new("target-reuse-").unwrap();
    let output = temp.path();
    let names = ["objects.json", "library.o", "library.cpk"];
    let mut sha_map = BTreeMap::new();
    for name in names {
        let p = output.join(name);
        fs::write(&p, name).unwrap();
        sha_map.insert(name.to_string(), Json::Str(sha256::file_hash(&p).unwrap()));
    }
    let resolved = fs::canonicalize(output).unwrap();
    let record = json::obj([
        ("directory", Json::Str(resolved.to_string_lossy().into_owned())),
        ("sha256", Json::Object(sha_map.clone())),
    ]);
    assert!(target_artifacts_match(output, &record));

    let moved = json::obj([
        ("directory", Json::Str("moved".into())),
        ("sha256", Json::Object(sha_map)),
    ]);
    assert!(!target_artifacts_match(output, &moved));

    fs::write(output.join("library.cpk"), "a different producer interface").unwrap();
    assert!(!target_artifacts_match(output, &record));
    fs::remove_file(output.join("library.cpk")).unwrap();
    assert!(!target_artifacts_match(output, &record));
}

#[test]
fn test_later_stages_use_recorded_inputs_even_when_lane_pin_changes() {
    let temp = TempDir::new("stage-inputs-").unwrap();
    let dir = temp.path();
    let compiler = dir.join("cinch");
    let manifest = dir.join("base.cpk");
    let objects = dir.join("base-objects.json");
    let library = dir.join("library.o");
    let metadata = dir.join("library.abi.json");
    let runtime = dir.join("libcinchruntime.a");
    for p in [&compiler, &manifest, &library, &metadata, &runtime] {
        fs::write(p, p.file_name().unwrap().to_string_lossy().as_bytes()).unwrap();
    }
    let obj_doc = json::obj([
        ("object", Json::Str(library.to_string_lossy().into_owned())),
        ("metadata", Json::Str(metadata.to_string_lossy().into_owned())),
        ("object_sha256", Json::Str(sha256::file_hash(&library).unwrap())),
        ("metadata_sha256", Json::Str(sha256::file_hash(&metadata).unwrap())),
    ]);
    fs::write(&objects, obj_doc.to_pretty()).unwrap();
    let inputs = json::obj([
        ("interface_set_sha256", Json::Str(sha256::file_hash(&manifest).unwrap())),
        ("object_configuration_sha256", Json::Str(sha256::file_hash(&objects).unwrap())),
        ("runtime_archive_sha256", Json::Str(sha256::file_hash(&runtime).unwrap())),
    ]);
    let receipt = json::obj([
        ("status", Json::Str("built".into())),
        ("inputs", inputs),
        ("executable_sha256", Json::Str(sha256::file_hash(&compiler).unwrap())),
    ]);
    fs::write(dir.join("stage.json"), receipt.to_pretty()).unwrap();

    let mut ctx = BootstrapContext::from_env();
    ctx.provider_hook = Some(Arc::new(|| panic!("must not call runtime_provider for stage 3")));
    let got = selected_stage_inputs(&ctx, 3, dir, &compiler).unwrap();
    assert_eq!(got.0, fs::read(&manifest).unwrap());
    assert_eq!(got.1, fs::read(&objects).unwrap());
    assert_eq!(got.2, library);
    assert_eq!(got.3, runtime);

    fs::write(&library, b"a different generation").unwrap();
    let err = selected_stage_inputs(&ctx, 3, dir, &compiler).unwrap_err();
    assert!(err.contains("differs from its receipt"), "{err}");
}

#[test]
fn test_stage3_wrapper_passes_selected_interfaces_and_packed_abi() {
    for manifest in ["stage/base.cpk", "fixture/custom.json"] {
        let args: Vec<String> = [
            "--check-types",
            "--interfaces",
            manifest,
            "Main.cinch",
            "out",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        let mut seen = Vec::new();
        let code = compile_client_with_runner(
            "cinch",
            "stage/base-objects.json",
            "runtime.a",
            &args,
            false,
            |cmd, _| {
                seen = cmd.to_vec();
                Ok(0)
            },
        )
        .unwrap();
        assert_eq!(code, 0);
        let mut expected = vec!["cinch".to_string()];
        expected.extend(args);
        assert_eq!(seen, expected);
    }

    for mode in ["--emit-ir", "--emit-object"] {
        let args: Vec<String> = [
            mode,
            "--interfaces",
            "stage/base.cpk",
            "--objects",
            "stage/base-objects.json",
            "Main.cinch",
            "out",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
        let mut seen = Vec::new();
        let code = compile_client_with_runner(
            "cinch",
            "stage/base-objects.json",
            "runtime.a",
            &args,
            false,
            |cmd, _| {
                seen = cmd.to_vec();
                Ok(0)
            },
        )
        .unwrap();
        assert_eq!(code, 0);
        let mut expected = vec!["cinch".to_string()];
        expected.extend(args);
        assert_eq!(seen, expected);
    }
}

#[test]
fn test_stage3_counts_reviewed_rust_assertions_only_on_exact_test_source() {
    let temp = TempDir::new("stage3-status-").unwrap();
    let root = temp.path();
    let manifest = root.join("base-interfaces.json");
    fs::write(&manifest, "checked interfaces").unwrap();
    let source = root.join("mixed.rs");
    fs::write(&source, "reviewed mixed test source").unwrap();
    let log = root.join("mixed.log");
    fs::write(
        &log,
        "test portable_case ... ok\ntest native_case ... ok\n\
         test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n",
    )
    .unwrap();
    let receipt = root.join("invocations/mixed/case.json");
    fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    fs::write(
        &receipt,
        json::obj([
            ("test", Json::Str("portable_case".into())),
            (
                "invocation",
                json::obj([
                    ("compiler", Json::Str(root.join("frontend").to_string_lossy().into_owned())),
                    ("interfaces", Json::Str(manifest.to_string_lossy().into_owned())),
                ]),
            ),
        ])
        .to_canonical(),
    )
    .unwrap();

    let mut row = json::obj([
        ("name", Json::Str("mixed".into())),
        ("status", Json::Str("passed".into())),
        ("source", Json::Str(source.to_string_lossy().into_owned())),
        ("exit_code", Json::Int(0)),
        ("log", Json::Str(log.to_string_lossy().into_owned())),
        ("log_sha256", Json::Str(sha256::file_hash(&log).unwrap())),
        (
            "invocation_receipts",
            json::obj([("case.json", Json::Str(sha256::file_hash(&receipt).unwrap()))]),
        ),
    ]);
    let iface_hash = sha256::file_hash(&manifest).unwrap();
    let mut review = json::obj([(
        "mixed",
        json::obj([
            ("source_sha256", Json::Str(sha256::file_hash(&source).unwrap())),
            (
                "cases",
                json::obj([("native_case", Json::Str("direct Rust API assertion".into()))]),
            ),
        ]),
    )]);
    assert_eq!(
        published_stage3_status(&row, root, &iface_hash, None, "frontend").0,
        "recheck"
    );
    assert_eq!(
        published_stage3_status(&row, root, &iface_hash, Some(&review), "frontend").0,
        "verified"
    );

    let mut log_content = fs::read_to_string(&log).unwrap();
    log_content.push_str("skipping native_case: missing toolchain\n");
    fs::write(&log, &log_content).unwrap();
    row.as_object_mut()
        .unwrap()
        .insert("log_sha256".into(), Json::Str(sha256::file_hash(&log).unwrap()));
    review
        .as_object_mut()
        .unwrap()
        .get_mut("mixed")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .insert("require_no_skips".into(), Json::Bool(true));
    assert_eq!(
        published_stage3_status(&row, root, &iface_hash, Some(&review), "frontend").0,
        "recheck"
    );
    review
        .as_object_mut()
        .unwrap()
        .get_mut("mixed")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("require_no_skips");
    fs::write(&source, "changed test source").unwrap();
    assert_eq!(
        published_stage3_status(&row, root, &iface_hash, Some(&review), "frontend").0,
        "recheck"
    );
}

#[test]
fn test_build_slots_admission_order() {
    let _env_guard = SLOT_ENV_LOCK.lock().unwrap();
    let temp = TempDir::new("build-slots-").unwrap();
    env::set_var("CINCH_BUILD_SLOTS_DIR", temp.path());
    env::set_var("CINCH_BUILD_SLOTS", "1");

    let polling_pair = Arc::new((Mutex::new(false), Condvar::new()));
    let resume_pair = Arc::new((Mutex::new(false), Condvar::new()));
    let next_started = Arc::new((Mutex::new(false), Condvar::new()));
    let order = Arc::new(Mutex::new(Vec::<String>::new()));

    let first_guard = build_slots::acquire_slot("running target", Duration::from_millis(10)).unwrap();

    let p1 = Arc::clone(&polling_pair);
    let r1 = Arc::clone(&resume_pair);
    let o1 = Arc::clone(&order);
    let lane = thread::spawn(move || {
        let _g = build_slots::acquire_slot_with_hook("waiting lane", Duration::from_millis(10), |_| {
            {
                let mut f = p1.0.lock().unwrap();
                *f = true;
                p1.1.notify_all();
            }
            let mut r = r1.0.lock().unwrap();
            while !*r {
                r = r1.1.wait(r).unwrap();
            }
        })
        .unwrap();
        o1.lock().unwrap().push("waiting lane".into());
    });

    // Wait until waiting lane is polling while holding admission.lock
    {
        let mut f = polling_pair.0.lock().unwrap();
        while !*f {
            f = polling_pair.1.wait(f).unwrap();
        }
    }
    drop(first_guard);

    let ns = Arc::clone(&next_started);
    let o2 = Arc::clone(&order);
    let next_target = thread::spawn(move || {
        {
            let mut f = ns.0.lock().unwrap();
            *f = true;
            ns.1.notify_all();
        }
        let _g = build_slots::acquire_slot("next target", Duration::from_millis(10)).unwrap();
        o2.lock().unwrap().push("next target".into());
    });

    {
        let mut f = next_started.0.lock().unwrap();
        while !*f {
            f = next_started.1.wait(f).unwrap();
        }
    }
    // Give next_target a moment to block on admission.lock
    thread::sleep(Duration::from_millis(30));
    assert!(order.lock().unwrap().is_empty());

    // Release waiting lane from sleep hook
    {
        let mut r = resume_pair.0.lock().unwrap();
        *r = true;
        resume_pair.1.notify_all();
    }

    lane.join().unwrap();
    next_target.join().unwrap();
    assert_eq!(
        *order.lock().unwrap(),
        vec!["waiting lane".to_string(), "next target".to_string()]
    );
    assert!(build_slots::status().unwrap().is_empty());
    let _ = Path::new(temp.path());
    env::remove_var("CINCH_BUILD_SLOTS_DIR");
    env::remove_var("CINCH_BUILD_SLOTS");
}

#[test]
fn packed_contracts_create_module_directories_under_the_output_root() {
    use cinch_bootstrap::pack_interfaces::{canonical, pack_refs, PackedInterfaces};

    let temp = TempDir::new("cinch-contract-output-").unwrap();
    let root = temp.path().join("contracts");
    for name in ["data/core", "../outside"] {
        let doc = json::obj([
            ("module", Json::Str(name.into())),
            ("exports", json::obj([("values", Json::Array(vec![]))])),
            ("schema", Json::Int(12)),
        ]);
        let data = pack_refs(&[(name, "1", &doc)], None).unwrap();
        let result = PackedInterfaces::parse(&data).unwrap().write_documents(&root);
        if name == "data/core" {
            result.unwrap();
            assert_eq!(fs::read(root.join("data/core.cinchif")).unwrap(), canonical(&doc));
        } else {
            assert!(result.unwrap_err().contains("invalid interface module path"));
            assert!(!temp.path().join("outside.cinchif").exists());
        }
    }
}

#[test]
fn every_corpus_expectation_is_valid() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../seed/tests/cinch");
    let mut declared = 0;
    let mut errors = Vec::new();
    for path in corpus_expect::cases(&root) {
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        match corpus_expect::parse_expect(&text) {
            Ok(expect) => declared += usize::from(expect.is_some()),
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    assert!(declared > 0, "no `-- expect:` lines under {}", root.display());
}
