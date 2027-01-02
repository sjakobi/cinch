//! Tests for cross-lane shared cache, reusable PGO profiles, N-1 Stage 3 seed resolution,
//! fast-fail Stage 3 IR divergence detection, and conflict-free roots merging.
use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;

use cinch_bootstrap::bootstrap::{self, BootstrapContext, ProviderInfo, PROTOCOL};
use cinch_bootstrap::json::{self, Json};
use cinch_bootstrap::pack_interfaces;
use cinch_bootstrap::pgo;
use cinch_bootstrap::roots_merge;
use cinch_bootstrap::sha256;
use cinch_bootstrap::sys::{self, TempDir};

#[test]
fn profiles_travel_between_lanes_but_training_paths_do_not() {
    let dir = TempDir::new("pgo-lanes-").unwrap();
    let mut ctx = BootstrapContext::from_env();
    ctx.shared_cache = Some(dir.path().join("shared"));
    let setup = |ctx: &mut BootstrapContext, lane: &str| {
        ctx.root = dir.path().join(lane);
        for name in pgo::TOOLKIT {
            let file = ctx.root.join(format!("packages/stdlib/{name}.cinch"));
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, name).unwrap();
        }
        let (path, hash) = ctx.pgo_workload("seed").unwrap();
        assert!(fs::read_to_string(&path).unwrap().contains(ctx.root.to_str().unwrap()));
        (path, hash)
    };
    let (a, first) = setup(&mut ctx, "build-a");
    let (b, second) = setup(&mut ctx, "build-b");
    assert_ne!(a, b);
    assert_eq!(first, second);
    let src = ctx.root.join(format!("packages/stdlib/{}.cinch", pgo::TOOLKIT[0]));
    fs::write(src, "changed workload").unwrap();
    let local = ctx.pgo_workload("seed").unwrap().1;
    assert_ne!(first, local);

    ctx.override_library_snapshot = Some(dir.path().join("build-a"));
    ctx.override_library_lock = Some(Json::Null);
    let (manifest, pinned) = ctx.pgo_workload("cinch").unwrap();
    assert_eq!(pinned, first);
    assert_eq!(manifest, a);
    ctx.library_artifact = Some(dir.path().join("checkout-provider.json"));
    assert_eq!(ctx.pgo_workload("cinch").unwrap().1, local);
}

#[test]
fn pgo_load_latest_reuses_newest_valid_profile_and_retains_recent_profiles() {
    let dir = TempDir::new("pgo-reuse-").unwrap();
    let pgo_root = dir.path().join("pgo");
    let raw = dir.path().join("sample.profdata");
    fs::write(&raw, b"prof-1").unwrap();
    let rec1 = pgo::store(
        &pgo_root,
        "1111111111111111111111111111111111111111111111111111111111111111",
        "cinch",
        "workload-abc",
        "ir-1",
        &raw,
        "stage2",
        "llvm-profdata 20",
        Some(10.0),
        2.0,
    )
    .unwrap();
    assert_eq!(rec1.get_str("family"), Some("cinch"));

    // Store a second profile for a different source hash; both should stay retained (keep=4).
    fs::write(&raw, b"prof-2").unwrap();
    let rec2 = pgo::store(
        &pgo_root,
        "2222222222222222222222222222222222222222222222222222222222222222",
        "cinch",
        "workload-abc",
        "ir-2",
        &raw,
        "stage2",
        "llvm-profdata 20",
        Some(10.0),
        2.0,
    )
    .unwrap();
    assert!(pgo::load(
        &pgo_root,
        "1111111111111111111111111111111111111111111111111111111111111111",
        "cinch",
        "workload-abc",
        "llvm-profdata 20",
    )
    .is_some());

    let latest = pgo::load_latest(&pgo_root, "cinch", "workload-abc", "llvm-profdata 20").unwrap();
    assert_eq!(
        latest.get_str("profdata_sha256"),
        rec2.get_str("profdata_sha256")
    );
    // Different workload or tool version must never reuse.
    assert!(pgo::load_latest(&pgo_root, "cinch", "other-workload", "llvm-profdata 20").is_none());
    assert!(pgo::load_latest(&pgo_root, "cinch", "workload-abc", "llvm-profdata 19").is_none());
}

#[test]
fn shared_cache_publishes_and_hydrates_stage0_and_stage3_seed_across_lanes() {
    let dir = TempDir::new("shared-cache-lanes-").unwrap();
    let shared = dir.path().join("shared-cache");
    let lane_a_build = dir.path().join("lane-a-build");
    let lane_b_build = dir.path().join("lane-b-build");

    let repo_root = sys::find_repo_root();
    let mut ctx_a = BootstrapContext::from_env();
    ctx_a.root = repo_root.clone();
    ctx_a.build = lane_a_build.clone();
    ctx_a.shared_cache = Some(shared.clone());

    // Populate a verified stage0 + seed-sources in lane A and publish.
    let lock = ctx_a.seed_inputs().unwrap();
    let snapshot_id = sha256::digest(lock.to_python_default().as_bytes());
    fs::create_dir_all(lane_a_build.join("seed-sources").join(&snapshot_id)).unwrap();
    fs::write(
        lane_a_build.join("seed-sources").join(&snapshot_id).join("marker"),
        b"seed-tree",
    )
    .unwrap();
    let stage0_dir = lane_a_build.join("stage0");
    fs::create_dir_all(&stage0_dir).unwrap();
    let stage0_bin = stage0_dir.join("cinch");
    fs::write(&stage0_bin, b"#!/bin/sh\nexit 0\n").unwrap();
    sys::set_mode(&stage0_bin, 0o755).unwrap();
    let stage0_inputs = json::obj([
        ("protocol", Json::Int(PROTOCOL as i128)),
        ("host", ctx_a.host.clone()),
        ("seed", lock.clone()),
    ]);
    bootstrap::record_build(&stage0_dir, &stage0_inputs, 0, &stage0_dir.join("build.log")).unwrap();

    // Publish pins + a verified stage3 binary from lane A.
    let stage3_dir = lane_a_build.join("stage3");
    fs::create_dir_all(&stage3_dir).unwrap();
    let stage3_bin = stage3_dir.join("cinch");
    fs::write(&stage3_bin, b"#!/bin/sh\nexit 0\n").unwrap();
    sys::set_mode(&stage3_bin, 0o755).unwrap();
    ctx_a.publish_to_shared_cache().unwrap();
    ctx_a.publish_stage3_seed(&stage3_dir).unwrap();

    // Fresh lane B hydrates stage0 + resolves `--seed-stage3 auto` from the shared cache.
    let mut ctx_b = BootstrapContext::from_env();
    ctx_b.root = repo_root;
    ctx_b.build = lane_b_build.clone();
    ctx_b.shared_cache = Some(shared.clone());
    ctx_b.hydrate_from_shared_cache().unwrap();

    assert!(bootstrap::cached(&lane_b_build.join("stage0"), &stage0_inputs));
    assert!(lane_b_build
        .join("seed-sources")
        .join(&snapshot_id)
        .join("marker")
        .is_file());
    let resolved_seed = ctx_b.resolve_seed_stage3("auto").unwrap();
    assert!(resolved_seed.starts_with(&shared));
    assert!(sys::is_executable(&resolved_seed));
}

#[test]
fn stage3_fails_fast_before_clang_link_when_ir_diverges_from_stage2() {
    let dir = TempDir::new("fast-fail-ir-").unwrap();
    let build = dir.path().join("build");
    let provider_dir = dir.path().join("provider");
    fs::create_dir_all(&provider_dir).unwrap();

    let runtime = provider_dir.join("libcinchruntime.a");
    let object = provider_dir.join("library.o");
    let pkg = provider_dir.join("library.cpk");
    fs::write(&runtime, b"rt").unwrap();
    fs::write(&object, b"obj").unwrap();
    let base_meta = json::obj([
        ("units", Json::Array(Vec::new())),
        ("constructors", json::obj([])),
        ("dictionaries", json::obj([])),
        ("method_families", Json::Array(Vec::new())),
        ("interfaces", Json::Array(Vec::new())),
    ]);
    let pkg_bytes = pack_interfaces::pack(&[], Some(&base_meta)).unwrap();
    pack_interfaces::publish(&pkg, &pkg_bytes).unwrap();
    let pkg_sha = sha256::digest(&pkg_bytes);

    let provider = ProviderInfo {
        runtime: runtime.clone(),
        object: object.clone(),
        configuration: json::obj([
            ("schema", Json::Int(1)),
            ("target", Json::Str("x86_64-unknown-linux-gnu".into())),
            ("object", Json::Str(object.to_string_lossy().into_owned())),
            ("metadata", Json::Str(pkg.to_string_lossy().into_owned())),
            ("object_sha256", Json::Str(sha256::file_hash(&object).unwrap())),
            ("metadata_sha256", Json::Str(pkg_sha.clone())),
        ]),
        identity: json::obj([(
            "artifacts",
            json::obj([("library.cpk", Json::Str(pkg_sha))]),
        )]),
        interface_package: pkg,
    };

    let stage2_dir = build.join("stage2");
    let stage3_dir = build.join("stage3");
    fs::create_dir_all(&stage2_dir).unwrap();
    // Record stage-2's expected Main IR digest in stage2/modules.json.
    cinch_bootstrap::module_build::write_modules_manifest(
        &stage2_dir.join("modules.json"),
        &sha256::digest(b"define i64 @main() { ret i64 0 }\n"),
        &BTreeMap::new(),
    )
    .unwrap();
    fs::write(stage2_dir.join("compiler.ll.cpk"), b"cpk-stage2").unwrap();

    // Fake builder script that emits a divergent main.ll when invoked by module_build.
    let builder = dir.path().join("builder.sh");
    fs::write(
        &builder,
        "#!/bin/sh\n\
         # Last arg is output .ll path\n\
         for last; do true; done\n\
         printf 'define i64 @main() { ret i64 1 }\\n' > \"$last\"\n\
         exit 0\n",
    )
    .unwrap();
    sys::set_mode(&builder, 0o755).unwrap();

    // Fake clang that allows provider-stub.o and --version, and records if main.ll link runs.
    let link_marker = dir.path().join("clang-linked-main");
    let fake_clang = dir.path().join("fake-clang.sh");
    fs::write(
        &fake_clang,
        format!(
            "#!/bin/sh\n\
             if [ \"$1\" = \"--version\" ]; then echo 'clang fake 1.0'; exit 0; fi\n\
             out=''\n\
             prev=''\n\
             for a in \"$@\"; do\n\
               if [ \"$prev\" = \"-o\" ]; then out=\"$a\"; fi\n\
               if [ \"$a\" = \"main.ll\" ]; then touch '{}'; exit 99; fi\n\
               prev=\"$a\"\n\
             done\n\
             if [ -n \"$out\" ]; then printf 'stub' > \"$out\"; fi\n\
             exit 0\n",
            link_marker.display()
        ),
    )
    .unwrap();
    sys::set_mode(&fake_clang, 0o755).unwrap();

    std::env::set_var("CINCH_CLANG", &fake_clang);
    let mut ctx = BootstrapContext::from_env();
    ctx.build = build;
    ctx.pgo = false;
    ctx.jobs = 1;
    ctx.provider_hook = Some(Arc::new(move || Ok(provider.clone())));

    let mut files = BTreeMap::new();
    files.insert("Main.cinch".into(), b"main: Int\nmain = 0\n".to_vec());

    let res = ctx.build_self_checked(
        &builder,
        &files,
        &stage3_dir,
        2,
        None,
        Some(false),
        2,
        false,
        None,
        None,
        Some(bootstrap::PreviousStage::Compare(&stage2_dir)),
    );
    std::env::remove_var("CINCH_CLANG");
    let err = res.unwrap_err();
    assert!(err.contains("detected before clang link"), "{err}");
    assert!(
        !link_marker.exists(),
        "clang link must never run after stage-3 IR divergence"
    );
}

#[test]
fn roots_merge_files_and_add_roots_roundtrip() {
    let dir = TempDir::new("roots-merge-").unwrap();
    let base = dir.path().join("base.json");
    let ours = dir.path().join("ours.json");
    let theirs = dir.path().join("theirs.json");
    let extra = dir.path().join("requested.json");

    fs::write(
        &base,
        "{\n  \"dictionaries\": [],\n  \"methods\": [],\n  \"schema\": 1,\n  \"units\": [\n    {\"classes\": \"R\", \"symbol\": \"A.base\"}\n  ]\n}\n",
    )
    .unwrap();
    fs::write(
        &ours,
        "{\n  \"dictionaries\": [],\n  \"methods\": [],\n  \"schema\": 1,\n  \"units\": [\n    {\"classes\": \"R\", \"symbol\": \"A.base\"},\n    {\"classes\": \"O\", \"symbol\": \"B.ours\"}\n  ]\n}\n",
    )
    .unwrap();
    fs::write(
        &theirs,
        "{\n  \"dictionaries\": [],\n  \"methods\": [],\n  \"schema\": 1,\n  \"units\": [\n    {\"classes\": \"R\", \"symbol\": \"A.base\"},\n    {\"classes\": \"T\", \"symbol\": \"A.theirs\"}\n  ]\n}\n",
    )
    .unwrap();

    roots_merge::merge_roots_files(&base, &ours, &theirs).unwrap();
    let merged = json::parse(&fs::read_to_string(&ours).unwrap()).unwrap();
    assert_eq!(merged.get("units").unwrap().as_array().unwrap().len(), 3);

    fs::write(
        &extra,
        "{\"schema\": 1, \"units\": [{\"classes\": \"O\", \"symbol\": \"B.ours\"}, {\"classes\": \"R\", \"symbol\": \"C.new\"}], \"dictionaries\": [], \"methods\": []}\n",
    )
    .unwrap();
    let added = roots_merge::add_roots_file(&ours, &extra).unwrap();
    assert_eq!(added, 1);
    let updated = json::parse(&fs::read_to_string(&ours).unwrap()).unwrap();
    assert_eq!(updated.get("units").unwrap().as_array().unwrap().len(), 4);
}

#[test]
fn stale_non_pinned_roots_are_pruned_and_target_stub_is_keyed() {
    let dir = TempDir::new("stale-roots-prune-").unwrap();
    let repo_root = dir.path().join("repo");
    let shared_cache = dir.path().join("shared-cache");
    let pass_out = dir.path().join("pass-out");
    let provider_dir = dir.path().join("provider");
    fs::create_dir_all(repo_root.join("compiler/pins")).unwrap();
    fs::create_dir_all(&shared_cache).unwrap();
    fs::create_dir_all(&provider_dir).unwrap();

    // Pinned roots contain one valid pinned root for ModA.
    let pinned_doc = json::obj([
        ("schema", Json::Int(1)),
        (
            "modules",
            json::obj([(
                "ModA",
                Json::Array(vec![json::obj([
                    ("symbol", Json::Str("ModA.keep".into())),
                    ("classes", Json::Str("[]".into())),
                ])]),
            )]),
        ),
    ]);
    fs::write(
        repo_root.join("compiler/pins/module-object-roots.json"),
        format!("{}\n", pinned_doc.to_pretty()),
    )
    .unwrap();

    // Shared roots carry a stale non-pinned root for ModA and a deleted module ModDeleted.
    let shared_doc = json::obj([
        ("schema", Json::Int(1)),
        (
            "modules",
            json::obj([
                (
                    "ModA",
                    Json::Array(vec![json::obj([
                        ("symbol", Json::Str("ModA.deleted_fn".into())),
                        ("classes", Json::Str("[]".into())),
                    ])]),
                ),
                (
                    "ModDeleted",
                    Json::Array(vec![json::obj([
                        ("symbol", Json::Str("ModDeleted.f".into())),
                        ("classes", Json::Str("[]".into())),
                    ])]),
                ),
            ]),
        ),
    ]);
    let shared_roots_path = shared_cache.join("module-roots.json");
    fs::write(&shared_roots_path, format!("{}\n", shared_doc.to_pretty())).unwrap();

    // Build a valid base provider + fake clang.
    let runtime = provider_dir.join("libcinchruntime.a");
    let object = provider_dir.join("library.o");
    let pkg = provider_dir.join("library.cpk");
    fs::write(&runtime, b"rt").unwrap();
    fs::write(&object, b"obj").unwrap();
    let base_meta = json::obj([
        ("units", Json::Array(Vec::new())),
        ("constructors", json::obj([])),
        ("dictionaries", json::obj([])),
        ("method_families", Json::Array(Vec::new())),
        ("interfaces", Json::Array(Vec::new())),
    ]);
    let pkg_bytes = pack_interfaces::pack(&[], Some(&base_meta)).unwrap();
    pack_interfaces::publish(&pkg, &pkg_bytes).unwrap();
    let pkg_sha = sha256::digest(&pkg_bytes);

    let fake_clang = dir.path().join("fake-clang.sh");
    fs::write(
        &fake_clang,
        "#!/bin/sh\n\
         if [ \"$1\" = \"--version\" ]; then echo 'clang fake 20.0'; exit 0; fi\n\
         out=''\n\
         prev=''\n\
         for a in \"$@\"; do\n\
           if [ \"$prev\" = \"-o\" ]; then out=\"$a\"; fi\n\
           prev=\"$a\"\n\
         done\n\
         if [ -n \"$out\" ]; then printf 'fake-out' > \"$out\"; fi\n\
         exit 0\n",
    )
    .unwrap();
    sys::set_mode(&fake_clang, 0o755).unwrap();

    let make_provider = |target: &str| ProviderInfo {
        runtime: runtime.clone(),
        object: object.clone(),
        configuration: json::obj([
            ("schema", Json::Int(1)),
            ("target", Json::Str(target.into())),
            ("object", Json::Str(object.to_string_lossy().into_owned())),
            ("metadata", Json::Str(pkg.to_string_lossy().into_owned())),
            ("object_sha256", Json::Str(sha256::file_hash(&object).unwrap())),
            ("metadata_sha256", Json::Str(pkg_sha.clone())),
        ]),
        identity: json::obj([(
            "artifacts",
            json::obj([("library.cpk", Json::Str(pkg_sha.clone()))]),
        )]),
        interface_package: pkg.clone(),
    };

    // Target-keyed provider stub verification: distinct targets yield distinct stub filenames.
    let base_x86 = cinch_bootstrap::module_build::Base::from_provider(
        &make_provider("x86_64-unknown-linux-gnu"),
        &pass_out,
        fake_clang.to_str().unwrap(),
    )
    .unwrap();
    let base_arm = cinch_bootstrap::module_build::Base::from_provider(
        &make_provider("aarch64-apple-darwin"),
        &pass_out,
        fake_clang.to_str().unwrap(),
    )
    .unwrap();
    assert_ne!(
        base_x86.stub.file_name(),
        base_arm.stub.file_name(),
        "provider stubs for distinct target triples must not collide"
    );

    // Pre-pack a valid schema-10 layer.cpk for ModA that the fake compiler copies out.
    let moda_iface = json::obj([
        ("schema", Json::Int(10)),
        ("module", Json::Str("ModA".into())),
        ("runtime_abi", Json::Int(10)),
        ("source_hash", Json::Str("src-a".into())),
        ("imports", Json::Array(Vec::new())),
        (
            "exports",
            json::obj([
                ("values", Json::Array(Vec::new())),
                ("types", Json::Array(Vec::new())),
                ("signatures", Json::Array(Vec::new())),
                ("instances", Json::Array(Vec::new())),
                ("fixities", Json::Array(Vec::new())),
                ("reexports", Json::Array(Vec::new())),
            ]),
        ),
        (
            "abi",
            json::obj([
                ("convention", Json::Str("uniform-word, curried apply stub".into())),
                ("symbols", Json::Array(Vec::new())),
                ("layouts", Json::Array(Vec::new())),
            ]),
        ),
    ]);
    let moda_meta = json::obj([
        ("units", Json::Array(Vec::new())),
        (
            "facts",
            json::obj([
                ("constructors", json::obj([])),
                ("dictionaries", json::obj([])),
                ("method_families", Json::Array(Vec::new())),
            ]),
        ),
    ]);
    let moda_cpk = dir.path().join("moda.cpk");
    let moda_bytes = pack_interfaces::pack(
        &[("ModA".into(), "iface-ModA".into(), moda_iface)],
        Some(&moda_meta),
    )
    .unwrap();
    fs::write(&moda_cpk, &moda_bytes).unwrap();

    // Fake compiler: refuses ModA if roots.json mentions ModA.deleted_fn; succeeds once pruned.
    let fake_compiler = dir.path().join("fake-cinch.sh");
    fs::write(
        &fake_compiler,
        format!(
            "#!/bin/sh\n\
             if [ \"$1\" = \"--emit-object\" ]; then\n\
               roots=''\n\
               prev=''\n\
               for a in \"$@\"; do\n\
                 if [ \"$prev\" = \"--object-roots\" ]; then roots=\"$a\"; fi\n\
                 prev=\"$a\"\n\
               done\n\
               if [ -n \"$roots\" ] && grep -q 'ModA.deleted_fn' \"$roots\"; then\n\
                 echo 'error: unknown root symbol ModA.deleted_fn' >&2\n\
                 exit 1\n\
               fi\n\
               printf 'define i64 @\"ModA.keep\"() {{\\n  ret i64 42\\n}}\\n' > unit.ll\n\
               cp '{}' layer.cpk\n\
               exit 0\n\
             fi\n\
             for last; do true; done\n\
             printf 'define i64 @main() {{\\n  ret i64 0\\n}}\\n' > \"$last\"\n\
             exit 0\n",
            moda_cpk.display()
        ),
    )
    .unwrap();
    sys::set_mode(&fake_compiler, 0o755).unwrap();

    let mut ctx = BootstrapContext::from_env();
    ctx.root = repo_root;
    ctx.build = dir.path().join("build");
    ctx.shared_cache = Some(shared_cache.clone());
    ctx.jobs = 1;

    let graph = cinch_bootstrap::module_build::module_graph(BTreeMap::from([
        ("ModA.cinch".into(), b"module ModA where\n  keep = 42\n".to_vec()),
        ("Main.cinch".into(), b"import mod-a\nmain: Int\nmain = keep\n".to_vec()),
    ]))
    .unwrap();
    let obj_cache = Arc::new(
        cinch_bootstrap::shard_ir::ObjectCache::new(
            shared_cache.join("shard-cache"),
            fake_clang.to_str().unwrap(),
        )
        .unwrap(),
    );
    let out_bin = pass_out.join("cinch");
    let opts = cinch_bootstrap::module_build::PassOptions {
        jobs: 1,
        opt: 1,
        keep: false,
        publish_interfaces: false,
        clang: fake_clang.to_string_lossy().into_owned(),
        clang_flags: Vec::new(),
        output_bin: Some(out_bin.clone()),
        prebuilt_stage: None,
        extra_roots: Vec::new(),
        compare_modules: None,
        compare_main_ir: None,
        target_triple: None,
        skip_link: false,
        link_flags: Vec::new(),
    };
    let env_map: BTreeMap<String, String> = std::env::vars().collect();
    let summary = cinch_bootstrap::module_build::run_pass(
        &ctx,
        &fake_compiler,
        &pass_out,
        &env_map,
        &base_x86,
        &graph,
        obj_cache,
        Some(&shared_cache),
        &opts,
    )
    .expect("pass should prune stale root and succeed on retry");

    assert_eq!(summary.compiled, 1);
    assert!(out_bin.is_file());
    assert!(
        summary.frontend_usage.max_rss_bytes > 0,
        "frontend ProcUsage should capture real subprocess RSS"
    );
    assert!(
        summary.link_usage.max_rss_bytes > 0,
        "link ProcUsage should capture real subprocess RSS"
    );

    // Verify stale root was pruned from both local discovered-roots.json and shared module-roots.json.
    let local_text = fs::read_to_string(pass_out.join("discovered-roots.json")).unwrap();
    assert!(!local_text.contains("ModA.deleted_fn"), "{local_text}");
    assert!(!local_text.contains("ModDeleted"), "{local_text}");
    assert!(local_text.contains("ModA.keep"), "{local_text}");

    let shared_text = fs::read_to_string(&shared_roots_path).unwrap();
    assert!(!shared_text.contains("ModA.deleted_fn"), "{shared_text}");
    assert!(shared_text.contains("ModA.keep"), "{shared_text}");
}

#[test]
fn legacy_training_uses_the_migrated_content_for_the_profile_key() {
    let dir = TempDir::new("pgo-migration-").unwrap();
    let mut ctx = BootstrapContext::from_env();
    ctx.root = dir.path().join("checkout");
    ctx.build = dir.path().join("build");
    ctx.shared_cache = Some(dir.path().join("shared"));
    ctx.override_library_snapshot = Some(ctx.root.clone());
    ctx.override_library_lock = Some(json::obj([(
        "revision",
        Json::Str("7237ff5e06d7a302b7eae4e3134f988bcdb3df22".into()),
    )]));
    let library = ctx.root.join("packages/stdlib");
    let original = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/stdlib");
    for name in pgo::TOOLKIT {
        let path = library.join(format!("{name}.cinch"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(original.join(format!("{name}.cinch")), path).unwrap();
    }
    let before = pgo::workload_source(&ctx.root).unwrap();
    let (manifest, key) = ctx.pgo_workload("cinch").unwrap();
    assert_ne!(key, before.1);
    assert_eq!(pgo::workload_source(&ctx.root).unwrap(), before);
    let contents = fs::read_to_string(manifest).unwrap();
    for row in contents.lines().skip(1) {
        let (file, digest) = row.split_once('\t').unwrap();
        assert_eq!(sha256::file_hash(std::path::Path::new(file)).unwrap(), digest);
    }
    let migrated = ctx.build.join("pgo-workload/text/lex.cinch");
    let lexer = fs::read_to_string(&migrated).unwrap();
    assert_eq!(lexer.matches("#[diverges]").count() + 6,
        fs::read_to_string(library.join("text/lex.cinch")).unwrap().matches("#[diverges]").count());
    // The fingerprint is independent of the directory containing the copies.
    ctx.build = dir.path().join("other");
    assert_eq!(ctx.pgo_workload("cinch").unwrap().1, key);
}
