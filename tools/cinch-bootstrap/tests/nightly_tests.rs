//! Port of tooling/tests/test_publish_nightly.py
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use cinch_bootstrap::json::{self, Json};
use cinch_bootstrap::nightly::{
    self, artifact_names, complete_artifacts, prepare, publish, select_run, validate_run,
    verify_distribution, GhError, GhRunner, SYSTEMS, WORKFLOW,
};
use cinch_bootstrap::sha256;
use cinch_bootstrap::sys::TempDir;

const REPO: &str = "iand675/cinch";

fn revision() -> String {
    "a".repeat(40)
}

fn build_run(run_id: i64, changes: &[(&str, Json)]) -> Json {
    let mut map = BTreeMap::new();
    map.insert("id".into(), Json::Int(run_id as i128));
    map.insert(
        "repository".into(),
        json::obj([("full_name", Json::Str(REPO.into()))]),
    );
    map.insert(
        "head_repository".into(),
        json::obj([("full_name", Json::Str(REPO.into()))]),
    );
    map.insert("head_branch".into(), Json::Str("main".into()));
    map.insert("path".into(), Json::Str(WORKFLOW.into()));
    map.insert("event".into(), Json::Str("push".into()));
    map.insert("status".into(), Json::Str("completed".into()));
    map.insert("conclusion".into(), Json::Str("success".into()));
    map.insert("head_sha".into(), Json::Str(revision()));
    map.insert("created_at".into(), Json::Str("2026-11-23T23:59:00Z".into()));
    for (k, v) in changes {
        map.insert((*k).to_string(), v.clone());
    }
    Json::Object(map)
}

fn write_distribution(directory: &Path, system: &str) {
    fs::create_dir_all(directory).unwrap();
    let binary = format!("cinch-{system}");
    let content = format!("checked {system}");
    let digest = sha256::digest(content.as_bytes());
    fs::write(directory.join(&binary), content.as_bytes()).unwrap();
    fs::write(
        directory.join(format!("{binary}.sha256")),
        format!("{digest}  {binary}\n"),
    )
    .unwrap();
    let receipt = json::obj([
        ("revision", Json::Str(revision())),
        ("system", Json::Str(system.into())),
        ("stage", Json::Int(3)),
        ("sha256", Json::Str(digest)),
        (
            "compiler_source_sha256",
            Json::Str(sha256::digest(system.as_bytes())),
        ),
    ]);
    fs::write(
        directory.join(format!("build-{system}.json")),
        receipt.to_pretty(),
    )
    .unwrap();
    fs::write(directory.join("README.md"), "compiler usage\n").unwrap();
}

struct MockGh {
    calls: Vec<Vec<String>>,
    handler: Box<dyn FnMut(&[String]) -> Result<String, GhError>>,
}

impl MockGh {
    fn new<F: FnMut(&[String]) -> Result<String, GhError> + 'static>(f: F) -> Self {
        Self {
            calls: Vec::new(),
            handler: Box::new(f),
        }
    }
}

impl GhRunner for MockGh {
    fn gh(&mut self, args: &[String]) -> Result<String, GhError> {
        self.calls.push(args.to_vec());
        (self.handler)(args)
    }
}

fn download_handler(corrupt_darwin: bool) -> impl FnMut(&[String]) -> Result<String, GhError> {
    move |args: &[String]| {
        assert_eq!(&args[..2], &["run", "download"]);
        assert_eq!(args[2], "42");
        let name_pos = args.iter().position(|a| a == "--name").unwrap();
        let dir_pos = args.iter().position(|a| a == "--dir").unwrap();
        let name = &args[name_pos + 1];
        let dest = Path::new(&args[dir_pos + 1]);
        let rev = revision();
        let system = SYSTEMS
            .iter()
            .find(|s| name == &format!("cinch-{s}-{rev}"))
            .unwrap();
        write_distribution(dest, system);
        if corrupt_darwin && *system == "aarch64-darwin" {
            fs::write(dest.join("cinch-aarch64-darwin"), b"corrupt").unwrap();
        }
        Ok(String::new())
    }
}

#[test]
fn test_run_must_be_successful_main_in_expected_repo_and_workflow() {
    validate_run(REPO, &build_run(42, &[])).unwrap();
    let bad_cases: Vec<(&str, Json)> = vec![
        ("head_branch", Json::Str("branch".into())),
        ("event", Json::Str("pull_request".into())),
        ("conclusion", Json::Str("failure".into())),
        ("status", Json::Str("in_progress".into())),
        (
            "head_repository",
            json::obj([("full_name", Json::Str("fork/cinch".into()))]),
        ),
        (
            "repository",
            json::obj([("full_name", Json::Str("other/cinch".into()))]),
        ),
        ("path", Json::Str("other.yml".into())),
        ("head_sha", Json::Str("invalid".into())),
        ("id", Json::Bool(true)),
    ];
    for (k, v) in bad_cases {
        assert!(
            validate_run(REPO, &build_run(42, &[(k, v)])).is_err(),
            "expected failure for {k}"
        );
    }
}

#[test]
fn test_selection_skips_incomplete_and_expired_sets() {
    let runs = vec![build_run(44, &[]), build_run(43, &[]), build_run(42, &[])];
    let mut client = MockGh::new(move |args| {
        let resource = &args[3];
        if resource.contains("workflow_runs") || resource.contains("ladder-cache.yml/runs") {
            Ok(json::obj([("workflow_runs", Json::Array(runs.clone()))]).to_canonical())
        } else if resource.contains("/runs/44/artifacts") {
            let names = artifact_names(&build_run(44, &[]));
            let arts: Vec<Json> = names[..2]
                .iter()
                .map(|n| json::obj([("name", Json::Str(n.clone())), ("expired", Json::Bool(false))]))
                .collect();
            Ok(json::obj([("artifacts", Json::Array(arts))]).to_canonical())
        } else if resource.contains("/runs/43/artifacts") {
            let names = artifact_names(&build_run(43, &[]));
            let arts: Vec<Json> = names
                .iter()
                .map(|n| json::obj([("name", Json::Str(n.clone())), ("expired", Json::Bool(true))]))
                .collect();
            Ok(json::obj([("artifacts", Json::Array(arts))]).to_canonical())
        } else {
            let names = artifact_names(&build_run(42, &[]));
            let arts: Vec<Json> = names
                .iter()
                .map(|n| json::obj([("name", Json::Str(n.clone())), ("expired", Json::Bool(false))]))
                .collect();
            Ok(json::obj([("artifacts", Json::Array(arts))]).to_canonical())
        }
    });
    let selected = select_run(&mut client, REPO, None).unwrap();
    assert_eq!(selected.get_i64("id"), Some(42));
}

#[test]
fn test_explicit_run_never_silently_falls_back() {
    let mut client = MockGh::new(|args| {
        let resource = &args[3];
        if resource.ends_with("/actions/runs/42") {
            Ok(build_run(42, &[]).to_canonical())
        } else if resource.contains("/artifacts") {
            Ok(json::obj([("artifacts", Json::Array(vec![]))]).to_canonical())
        } else {
            panic!("unexpected listing call: {args:?}");
        }
    });
    let err = select_run(&mut client, REPO, Some(42)).unwrap_err();
    assert!(err.contains("all three"), "{err}");
    assert!(!client.calls.iter().any(|c| c[3].contains("ladder-cache.yml")));
}

#[test]
fn test_no_complete_build_is_an_error() {
    let mut client = MockGh::new(|_| {
        Ok(json::obj([("workflow_runs", Json::Array(vec![]))]).to_canonical())
    });
    let err = select_run(&mut client, REPO, None).unwrap_err();
    assert!(err.contains("no successful main build"), "{err}");
}

#[test]
fn test_artifact_listing_is_paginated() {
    let names = artifact_names(&build_run(42, &[]));
    let mut client = MockGh::new(move |args| {
        let resource = &args[3];
        if resource.ends_with("&page=1") {
            let first = vec![
                json::obj([
                    ("name", Json::Str("unrelated".into())),
                    ("expired", Json::Bool(false)),
                ]);
                100
            ];
            Ok(json::obj([("artifacts", Json::Array(first))]).to_canonical())
        } else {
            assert!(resource.contains("page=2"));
            let last: Vec<Json> = names
                .iter()
                .map(|n| json::obj([("name", Json::Str(n.clone())), ("expired", Json::Bool(false))]))
                .collect();
            Ok(json::obj([("artifacts", Json::Array(last))]).to_canonical())
        }
    });
    assert!(complete_artifacts(&mut client, REPO, &build_run(42, &[])).unwrap());
    assert!(client.calls.last().unwrap()[3].contains("page=2"));
}

#[test]
fn test_duplicate_platform_artifacts_are_not_complete() {
    let names = artifact_names(&build_run(42, &[]));
    let mut rows: Vec<Json> = names
        .iter()
        .map(|n| json::obj([("name", Json::Str(n.clone())), ("expired", Json::Bool(false))]))
        .collect();
    rows.push(rows[0].clone());
    let mut client = MockGh::new(move |_| {
        Ok(json::obj([("artifacts", Json::Array(rows.clone()))]).to_canonical())
    });
    assert!(!complete_artifacts(&mut client, REPO, &build_run(42, &[])).unwrap());
}

#[test]
fn test_receipts_checksums_and_files_are_verified() {
    let temp = TempDir::new("nightly-verify-").unwrap();
    let root = temp.path().join("dist");
    let system = SYSTEMS[0];
    let rev = revision();
    write_distribution(&root, system);
    verify_distribution(&root, system, &rev).unwrap();

    let receipt = root.join(format!("build-{system}.json"));
    let original = json::parse(&fs::read_to_string(&receipt).unwrap()).unwrap();
    let bad_fields: Vec<(&str, Json)> = vec![
        ("revision", Json::Str("b".repeat(40))),
        ("system", Json::Str("aarch64-linux".into())),
        ("stage", Json::Int(2)),
        ("stage", Json::Bool(true)),
        ("sha256", Json::Str("0".repeat(64))),
        ("compiler_source_sha256", Json::Str("bad".into())),
    ];
    for (k, v) in bad_fields {
        let mut mutated = original.as_object().unwrap().clone();
        mutated.insert(k.into(), v);
        fs::write(&receipt, Json::Object(mutated).to_pretty()).unwrap();
        assert!(verify_distribution(&root, system, &rev).is_err());
    }
    fs::write(&receipt, original.to_pretty()).unwrap();
    let binary = root.join(format!("cinch-{system}"));
    fs::write(&binary, b"corrupted binary").unwrap();
    let err = verify_distribution(&root, system, &rev).unwrap_err();
    assert!(err.contains("checksum"), "{err}");

    fs::remove_file(&binary).unwrap();
    std::os::unix::fs::symlink(&receipt, &binary).unwrap();
    let err = verify_distribution(&root, system, &rev).unwrap_err();
    assert!(err.contains("non-regular"), "{err}");
}

#[test]
fn test_prepare_uses_source_build_identity_after_midnight() {
    let temp = TempDir::new("nightly-prepare-").unwrap();
    let mut client = MockGh::new(download_handler(false));
    let first = prepare(&mut client, REPO, &build_run(42, &[]), &temp.path().join("first")).unwrap();
    let second = prepare(&mut client, REPO, &build_run(42, &[]), &temp.path().join("second")).unwrap();
    assert_eq!(first, second);
    let rev = revision();
    assert_eq!(
        first.get_str("tag"),
        Some(format!("nightly-20261123-{}-42", &rev[..12]).as_str())
    );
    assert_eq!(
        first.get_str("title"),
        Some(format!("Cinch nightly 2026-11-23 ({})", &rev[..8]).as_str())
    );
    let notes = fs::read_to_string(temp.path().join("first/notes.md")).unwrap();
    assert!(notes.contains("/actions/runs/42"));
    assert!(notes.contains("curl --proto '=https' --tlsv1.2 -fsSL https://cinch.systems/install.sh | sh"));
    assert!(notes.contains("xattr -d com.apple.quarantine cinch-aarch64-darwin"));
    let release = temp.path().join("first/release");
    assert_eq!(fs::read_dir(&release).unwrap().count(), 11);
    assert_eq!(
        fs::read_to_string(release.join("SHA256SUMS"))
            .unwrap()
            .lines()
            .count(),
        3
    );
    let shifted = validate_run(
        REPO,
        &build_run(42, &[("created_at", Json::Str("2026-11-24T00:59:00+01:00".into()))]),
    )
    .unwrap();
    assert_eq!(shifted.iso(), "2026-11-23");
}

#[test]
fn test_no_release_mutation_before_every_distribution_is_verified() {
    let temp = TempDir::new("nightly-corrupt-").unwrap();
    let mut client = MockGh::new(download_handler(true));
    let work = temp.path().join("work");
    let err = prepare(&mut client, REPO, &build_run(42, &[]), &work).unwrap_err();
    assert!(err.contains("checksum"), "{err}");
    assert!(client.calls.iter().all(|c| c[0] == "run"));
    assert!(!work.join("release").exists());
}

#[test]
fn test_draft_resumes_and_public_release_is_unchanged() {
    let temp = TempDir::new("nightly-resume-").unwrap();
    let work = temp.path().join("work");
    let mut dl = MockGh::new(download_handler(false));
    let identity = prepare(&mut dl, REPO, &build_run(42, &[]), &work).unwrap();

    // Draft resumes with upload + edit
    let rev = revision();
    let existing_draft = json::obj([
        ("target_commitish", Json::Str(rev.clone())),
        ("draft", Json::Bool(true)),
    ]);
    let draft_clone = existing_draft.clone();
    let mut client = MockGh::new(move |args| {
        if args[0] == "api" {
            Ok(draft_clone.to_canonical())
        } else {
            Ok(String::new())
        }
    });
    publish(&mut client, REPO, &work, &identity).unwrap();
    let mutating: Vec<(&str, &str)> = client
        .calls
        .iter()
        .filter(|c| c[0] != "api")
        .map(|c| (c[0].as_str(), c[1].as_str()))
        .collect();
    assert_eq!(mutating, vec![("release", "upload"), ("release", "edit")]);

    // Already published public release with all assets -> no mutations
    let assets: Vec<Json> = fs::read_dir(work.join("release"))
        .unwrap()
        .map(|e| json::obj([("name", Json::Str(e.unwrap().file_name().to_string_lossy().into_owned()))]))
        .collect();
    let existing_pub = json::obj([
        ("target_commitish", Json::Str(rev.clone())),
        ("draft", Json::Bool(false)),
        ("assets", Json::Array(assets.clone())),
    ]);
    let pub_clone = existing_pub.clone();
    let mut client2 = MockGh::new(move |args| {
        if args[0] == "api" {
            Ok(pub_clone.to_canonical())
        } else {
            panic!("should not mutate existing public release");
        }
    });
    publish(&mut client2, REPO, &work, &identity).unwrap();

    // Wrong commitish or missing assets -> error without mutation
    for changed in [
        json::obj([
            ("target_commitish", Json::Str("b".repeat(40))),
            ("draft", Json::Bool(false)),
            ("assets", Json::Array(assets)),
        ]),
        json::obj([
            ("target_commitish", Json::Str(rev)),
            ("draft", Json::Bool(false)),
            ("assets", Json::Array(vec![])),
        ]),
    ] {
        let ch = changed.clone();
        let mut client3 = MockGh::new(move |args| {
            if args[0] == "api" {
                Ok(ch.to_canonical())
            } else {
                panic!("should not mutate on mismatch");
            }
        });
        assert!(publish(&mut client3, REPO, &work, &identity).is_err());
    }
}

#[test]
fn test_only_a_confirmed_404_creates_a_new_draft() {
    let temp = TempDir::new("nightly-404-").unwrap();
    let work = temp.path().join("work");
    let mut dl = MockGh::new(download_handler(false));
    let identity = prepare(&mut dl, REPO, &build_run(42, &[]), &work).unwrap();
    let rev = revision();

    for error_text in ["HTTP 503", "connection timeout", "(HTTP 404)"] {
        let err_s = error_text.to_string();
        let mut client = MockGh::new(move |args| {
            if args[0] == "api" {
                Err(GhError {
                    message: "gh failed".into(),
                    stderr: err_s.clone(),
                })
            } else {
                Ok(String::new())
            }
        });
        if error_text.contains("404") {
            publish(&mut client, REPO, &work, &identity).unwrap();
            let mutating: Vec<(&str, &str)> = client
                .calls
                .iter()
                .filter(|c| c[0] != "api")
                .map(|c| (c[0].as_str(), c[1].as_str()))
                .collect();
            assert_eq!(
                mutating,
                vec![
                    ("release", "create"),
                    ("release", "upload"),
                    ("release", "edit")
                ]
            );
            let create_call = client.calls.iter().find(|c| c[0] == "release" && c[1] == "create").unwrap();
            assert!(create_call.contains(&"--draft".to_string()));
            assert!(create_call.contains(&rev));
        } else {
            assert!(publish(&mut client, REPO, &work, &identity).is_err());
            assert!(client.calls.iter().all(|c| c[0] == "api"));
        }
    }
}

#[test]
fn test_validate_repo_slug() {
    assert!(nightly::validate_repo_slug("iand675/cinch"));
    assert!(!nightly::validate_repo_slug("invalid"));
    assert!(!nightly::validate_repo_slug("a/b/c"));
    assert!(!nightly::validate_repo_slug("/cinch"));
}

#[test]
fn test_collect_stage_link_objects_supports_per_module_and_legacy_shards() {
    let dir = TempDir::new("nightly-link-objs-").unwrap();
    let stage_mod = dir.path().join("stage3-mod");
    fs::create_dir_all(stage_mod.join("modules/Main")).unwrap();
    fs::create_dir_all(stage_mod.join("modules/Cinch.A/objects.bk1")).unwrap();
    let main_o = stage_mod.join("modules/Main/main.o");
    let a_o = stage_mod.join("modules/Cinch.A/objects.bk1/unit.shard0.o");
    fs::write(&main_o, b"main-obj").unwrap();
    fs::write(&a_o, b"a-obj").unwrap();
    fs::write(
        stage_mod.join("link-objects.json"),
        "{\"schema\":1,\"objects\":[\"modules/Main/main.o\",\"modules/Cinch.A/objects.bk1/unit.shard0.o\"]}\n",
    )
    .unwrap();
    let objs = nightly::collect_stage_link_objects(&stage_mod).unwrap();
    assert_eq!(objs, vec![main_o, a_o]);

    // Legacy fallback: compiler.shard*.o
    let stage_legacy = dir.path().join("stage3-legacy");
    fs::create_dir_all(&stage_legacy).unwrap();
    let s0 = stage_legacy.join("compiler.shard0.o");
    let s1 = stage_legacy.join("compiler.shard1.o");
    fs::write(&s0, b"0").unwrap();
    fs::write(&s1, b"1").unwrap();
    let legacy_objs = nightly::collect_stage_link_objects(&stage_legacy).unwrap();
    assert_eq!(legacy_objs, vec![s0, s1]);
}

#[test]
fn test_is_llvm_bitcode() {
    let dir = TempDir::new("nightly-bitcode-magic-").unwrap();
    let raw_bc = dir.path().join("raw.o");
    let wrap_bc = dir.path().join("wrap.o");
    let elf = dir.path().join("elf.o");
    let short = dir.path().join("short.o");
    fs::write(&raw_bc, [0x42, 0x43, 0xc0, 0xde, 0x01, 0x02]).unwrap();
    fs::write(&wrap_bc, [0xde, 0xc0, 0x17, 0x0b, 0x00, 0x00]).unwrap();
    fs::write(&elf, [0x7f, b'E', b'L', b'F', 0x02, 0x01]).unwrap();
    fs::write(&short, [0x42, 0x43]).unwrap();
    assert!(nightly::is_llvm_bitcode(&raw_bc).unwrap());
    assert!(nightly::is_llvm_bitcode(&wrap_bc).unwrap());
    assert!(!nightly::is_llvm_bitcode(&elf).unwrap());
    assert!(!nightly::is_llvm_bitcode(&short).unwrap());
}

#[cfg(target_os = "linux")]
#[test]
fn test_materialize_bitcode_objects_static_link() {
    use std::process::Command;

    let clang = std::env::var_os("CINCH_CLANG")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| cinch_bootstrap::sys::which("clang"));
    let lld = std::env::var_os("CINCH_LLD")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| {
            clang.as_deref().and_then(|c| {
                c.parent()
                    .map(|d| d.join("ld.lld"))
                    .filter(|p| p.is_file())
            })
        })
        .or_else(|| cinch_bootstrap::sys::which("ld.lld"));
    let gcc = Path::new("/usr/bin/gcc");
    let (Some(clang), Some(lld)) = (clang, lld) else {
        return;
    };
    if !gcc.is_file() {
        return;
    }

    let dir = TempDir::new("nightly-thinlto-link-").unwrap();
    let a_ll = dir.path().join("a.ll");
    let b_ll = dir.path().join("b.ll");
    let a_o = dir.path().join("a.o");
    let b_o = dir.path().join("b.o");
    let combined = dir.path().join("combined.o");
    let exe = dir.path().join("prog");

    fs::write(
        &a_ll,
        "@meta = internal constant i64 123\n\
         define linkonce_odr i64 @shared_fn(i64 %x) {\n  %r = add i64 %x, 10\n  ret i64 %r\n}\n\
         define i64 @helper(i64 %x) prefix i64 ptrtoint (ptr @meta to i64) {\n  %s = call i64 @shared_fn(i64 %x)\n  %r = add i64 %s, 27\n  ret i64 %r\n}\n",
    )
    .unwrap();
    fs::write(
        &b_ll,
        "declare i64 @helper(i64)\n\
         define linkonce_odr i64 @shared_fn(i64 %x) {\n  %r = add i64 %x, 10\n  ret i64 %r\n}\n\
         define i32 @main() {\n  %v = call i64 @helper(i64 5)\n  %r = trunc i64 %v to i32\n  ret i32 %r\n}\n",
    )
    .unwrap();

    for (ll, o) in [(&a_ll, &a_o), (&b_ll, &b_o)] {
        let status = Command::new(&clang)
            .args([
                "-O2",
                "-Wno-override-module",
                "-ffunction-sections",
                "-fdata-sections",
                "-flto=thin",
                "-c",
            ])
            .arg(ll)
            .arg("-o")
            .arg(o)
            .status()
            .unwrap();
        assert!(status.success());
        assert!(nightly::is_llvm_bitcode(o).unwrap());
    }

    nightly::materialize_bitcode_objects(&[a_o, b_o], &lld, &combined).unwrap();
    assert!(!nightly::is_llvm_bitcode(&combined).unwrap());

    let link = Command::new(gcc)
        .args(["-static", "-no-pie", "-Wl,--gc-sections"])
        .arg(&combined)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()
        .unwrap();
    assert!(link.success());

    let ph = Command::new("readelf")
        .args(["--program-headers"])
        .arg(&exe)
        .output()
        .unwrap();
    assert!(ph.status.success());
    assert!(!String::from_utf8_lossy(&ph.stdout).contains("INTERP"));

    let run = Command::new(&exe).status().unwrap();
    assert_eq!(run.code(), Some(42));
}
