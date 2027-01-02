//! Admission and independently resealed tamper cases from test_current_base_artifact.py.
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};
use cinch_bootstrap::{bootstrap::{self, BootstrapContext, ProviderInfo}, bootstrap_interfaces::{content_hash, interface_hash}, bootstrap_objects::{self, ARTIFACT_ENTRY}, json::{self, Json}, pack_interfaces::pack, sha256, sys::{self, TempDir}};

fn doc(text: &str) -> Json { json::parse(text).unwrap() }
fn set(value: &mut Json, key: &str, v: Json) { value.as_object_mut().unwrap().insert(key.into(), v); }
fn text(s: impl Into<String>) -> Json { Json::Str(s.into()) }
/// The artifact root the builder writes when the base has `data/string`.
fn entry_source() -> Vec<u8> { [b"import data/string as BaseM0\n\n", ARTIFACT_ENTRY].concat() }
struct Fixture { _temp: TempDir, ctx: BootstrapContext, directory: PathBuf, metadata: Json, receipt: Json }
impl Fixture {
    fn new() -> Self {
        let temp = TempDir::new("current-base-contract-").unwrap();
        let base = temp.path().canonicalize().unwrap();
        let root = base.join("checkout");
        let directory = base.join("artifact");
        fs::create_dir_all(root.join("compiler/pins")).unwrap();
        fs::create_dir_all(root.join("packages/stdlib/data")).unwrap();
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            root.join("packages/stdlib/package.toml"),
            "modules = [{ name = \"data/string\", path = \"data/string.cinch\" }]\n",
        )
        .unwrap();
        let source = b"-- | Retain the exact construction source identity.\nmodule data/string\n";
        fs::write(root.join("packages/stdlib/data/string.cinch"), source).unwrap();
        let lock = json::obj([("schema", Json::Int(1)), ("runtime_abi", Json::Int(10)), ("revision", text("a".repeat(40))), ("source_sha256", text("b".repeat(64)))]);
        bootstrap::write_json(&root.join("compiler/pins/library-provider.lock.json"), &lock).unwrap();
        fs::create_dir_all(root.join("compiler/cinch")).unwrap();
        fs::write(root.join("compiler/cinch/runtime-abi.cinch"), bootstrap::runtime_abi_source(10).unwrap()).unwrap();
        bootstrap::write_json(&root.join("compiler/pins/library-object-roots.json"), &doc(r#"{"schema":1,"units":[]}"#)).unwrap();
        let entry = entry_source();
        let template = doc(include_str!("fixtures/checked-interface.json"));
        let mut interfaces = Vec::new();
        for (module, raw) in [("data/string", source.as_slice()), ("CinchBaseObject", entry.as_slice())] {
            let mut interface = template.clone();
            set(&mut interface, "module", text(module));
            set(&mut interface, "runtime_abi", Json::Int(10));
            set(&mut interface, "source_hash", text(content_hash(raw)));
            set(&mut interface, "imports", Json::Array(vec![]));
            for values in interface.as_object_mut().unwrap().get_mut("exports").unwrap().as_object_mut().unwrap().values_mut() { *values = Json::Array(vec![]); }
            set(&mut interface, "abi", doc(r#"{"convention":"uniform-word, curried apply stub","symbols":[],"layouts":[]}"#));
            interfaces.push(json::obj([("module", text(module)), ("iface_hash", text(interface_hash(&interface).unwrap())), ("interface", interface)]));
        }
        let mut metadata = doc(r#"{"schema":1,"runtime_abi":10,"target":"x86_64-unknown-linux-gnu","word_size":64,"endian":"little","reclaim":true,"self_describing":true,"units":[{"symbol":"data/string.repeat"},{"symbol":"data/string.concat-all"}]}"#);
        set(&mut metadata, "interfaces", Json::Array(interfaces));
        set(&mut metadata, "object_content_hash", text(content_hash(b"object")));
        set(&mut metadata, "ir_content_hash", text(content_hash(b"LLVM")));
        let files: Vec<(&str, Vec<u8>)> = vec![("cinch", b"producer".to_vec()), ("library.o", b"object".to_vec()), ("library.ll", b"LLVM".to_vec()), ("libcinchruntime.a", b"matching runtime".to_vec()), ("base/data/string.cinch", source.to_vec()), ("base/package.toml", fs::read(root.join("packages/stdlib/package.toml")).unwrap()), ("roots.json", fs::read(root.join("compiler/pins/library-object-roots.json")).unwrap()), ("library/CinchBaseObject.cinch", entry.clone())];
        for (name, raw) in files { let path = directory.join(name); fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, raw).unwrap(); }
        sys::set_mode(&directory.join("cinch"), 0o755).unwrap();
        let mut receipt = doc(r#"{"schema":1,"kind":"current-base-artifact","host":{"machine":"x86_64","system":"Linux"},"target":"x86_64-unknown-linux-gnu","runtime_abi":10,"producer":{"mode":"fresh-embedded"},"runtime":{"runtime_abi":10},"sources":{"data/string":{"path":"base/data/string.cinch"}}}"#);
        set(receipt.as_object_mut().unwrap().get_mut("producer").unwrap(), "source_sha256", text("a".repeat(64)));
        set(receipt.as_object_mut().unwrap().get_mut("runtime").unwrap(), "source_sha256", text("b".repeat(64)));
        let mut ctx = BootstrapContext::from_env();
        ctx.root = root; ctx.build = base.join("build"); ctx.host = receipt.get("host").unwrap().clone();
        let mut result = Self { _temp: temp, ctx, directory, metadata, receipt };
        result.seal(true); result
    }
    fn package(&self) -> Vec<(String, String, Json)> {
        let row = &self.metadata.get("interfaces").unwrap().as_array().unwrap()[0];
        vec![("data/string".into(), row.get_str("iface_hash").unwrap().into(), row.get("interface").unwrap().clone())]
    }
    fn seal(&mut self, repack: bool) {
        if repack { fs::write(self.directory.join("library.cpk"), pack(&self.package(), Some(&self.metadata)).unwrap()).unwrap(); }
        fn collect(root: &Path, dir: &Path, artifacts: &mut BTreeMap<String, Json>) {
            for row in fs::read_dir(dir).unwrap() { let path = row.unwrap().path(); if path.is_dir() { collect(root, &path, artifacts); } else if path.file_name().unwrap() != "provider.json" { artifacts.insert(path.strip_prefix(root).unwrap().to_str().unwrap().into(), text(sha256::file_hash(&path).unwrap())); } }
        }
        let mut artifacts = BTreeMap::new(); collect(&self.directory, &self.directory, &mut artifacts);
        set(self.receipt.as_object_mut().unwrap().get_mut("producer").unwrap(), "compiler_sha256", artifacts["cinch"].clone());
        set(self.receipt.as_object_mut().unwrap().get_mut("runtime").unwrap(), "sha256", artifacts["libcinchruntime.a"].clone());
        let source = self.receipt.as_object_mut().unwrap().get_mut("sources").unwrap().as_object_mut().unwrap().get_mut("data/string").unwrap();
        set(source, "sha256", artifacts["base/data/string.cinch"].clone());
        set(&mut self.receipt, "artifacts", Json::Object(artifacts)); self.write_receipt();
    }
    fn write_receipt(&self) { bootstrap::write_json(&self.directory.join("provider.json"), &self.receipt).unwrap(); }
    fn admit(&self) -> Result<ProviderInfo, String> { bootstrap_objects::artifact_provider(&self.ctx, &self.directory.join("provider.json")) }
    fn rejected(&self, reason: &str) { let error = self.admit().err().expect("artifact must be refused"); assert!(error.contains(reason), "expected {reason:?}: {error}"); }
}

#[test]
fn test_current_bytes_and_checked_interfaces_are_admitted() {
    let f = Fixture::new(); let provider = f.admit().unwrap();
    assert_eq!(provider.runtime, f.directory.join("libcinchruntime.a"));
    assert_eq!(provider.identity.get("sources"), f.receipt.get("sources"));
    assert_eq!(provider.configuration.get_str("object_sha256"), Some(sha256::file_hash(&provider.object).unwrap().as_str()));
}
#[test]
fn test_producer_package_is_bound_to_checked_public_interfaces() {
    let mut f = Fixture::new(); assert_eq!(f.admit().unwrap().interface_package, f.directory.join("library.cpk"));
    let rows = f.package(); let mut metadata = f.metadata.clone();
    let embedded = metadata.as_object_mut().unwrap().remove("interfaces").unwrap();
    let entries = embedded.as_array().unwrap();
    let refs: Vec<Json> = entries.iter().map(|row| { let mut r = row.clone(); r.as_object_mut().unwrap().remove("interface"); r }).collect();
    set(&mut metadata, "interface_refs", Json::Array(refs));
    set(&mut metadata, "private_interfaces", Json::Array(vec![entries[1].clone()]));
    set(&mut metadata.as_object_mut().unwrap().get_mut("interface_refs").unwrap().as_array_mut().unwrap()[0], "iface_hash", text("wrong"));
    fs::write(f.directory.join("library.cpk"), pack(&rows, Some(&metadata)).unwrap()).unwrap(); f.seal(false); f.rejected("invalid receipt or checked metadata");
}
#[test]
fn test_changed_object_runtime_and_interface_bytes_are_rejected() {
    let f = Fixture::new();
    for name in ["library.o", "libcinchruntime.a", "library.cpk"] { let path = f.directory.join(name); let original = fs::read(&path).unwrap(); fs::write(&path, b"different payload").unwrap(); f.rejected("digest mismatch"); fs::write(path, original).unwrap(); }
}
#[test]
fn test_requested_representation_must_be_present_in_actual_metadata() {
    for (kind, demand, reason) in [("units", r#"{"symbol":"Data.List.is-empty","classes":"O"}"#, "unit"), ("dictionaries", r#"{"symbol":"Data.List.FromList_List","classes":"O"}"#, "dictionary"), ("methods", r#"{"class":"Category.Foldable.Foldable","slot":2,"own":"O"}"#, "method")] {
        let mut f = Fixture::new(); let roots = json::obj([("schema", Json::Int(1)), (kind, Json::Array(vec![doc(demand)]))]);
        bootstrap::write_json(&f.ctx.root.join("compiler/pins/library-object-roots.json"), &roots).unwrap(); bootstrap::write_json(&f.directory.join("roots.json"), &roots).unwrap(); f.seal(true); f.rejected(&format!("{reason} specialization is absent"));
    }
}
#[test]
fn test_resealed_incompatible_abi_and_ownership_modes_are_rejected() {
    for (field, value) in [("schema", Json::Bool(true)), ("runtime_abi", Json::Int(9)), ("target", text("other")), ("word_size", Json::Int(32)), ("endian", text("big")), ("reclaim", Json::Bool(false)), ("self_describing", Json::Bool(false))] { let mut f = Fixture::new(); set(&mut f.metadata, field, value); f.seal(true); f.rejected("incompatible object ABI"); }
}
#[test]
fn test_host_runtime_identity_and_boolean_receipt_schema_are_rejected() {
    for (field, value) in [("host", doc(r#"{"machine":"other","system":"Linux"}"#)), ("runtime_abi", Json::Int(9)), ("schema", Json::Bool(true))] { let mut f = Fixture::new(); set(&mut f.receipt, field, value); f.seal(true); assert!(f.admit().is_err()); }
    let mut f = Fixture::new(); set(f.receipt.as_object_mut().unwrap().get_mut("runtime").unwrap(), "runtime_abi", Json::Int(9)); f.seal(true); f.rejected("runtime identity");
}
#[test]
fn test_resealed_object_cannot_disagree_with_its_metadata() { let mut f = Fixture::new(); fs::write(f.directory.join("library.o"), b"different code").unwrap(); f.seal(true); f.rejected("object differs"); }
#[test]
fn test_old_source_cannot_claim_the_current_base_epoch() { let f = Fixture::new(); fs::write(f.ctx.root.join("packages/stdlib/data/string.cinch"), b"new current implementation").unwrap(); f.rejected("differs from current sources"); }
#[test]
fn test_missing_body_and_forged_interface_hash_are_rejected() {
    let mut f = Fixture::new(); set(&mut f.metadata, "units", Json::Array(vec![])); f.seal(true); f.rejected("bodies are absent");
    let mut f = Fixture::new(); set(&mut f.metadata.as_object_mut().unwrap().get_mut("interfaces").unwrap().as_array_mut().unwrap()[0], "iface_hash", text("0")); f.seal(true);
    let error = f.admit().err().unwrap(); assert!(error.contains("interface manifest") || error.contains("interface hash"), "{error}");
}
#[test]
fn test_missing_and_escaping_artifact_paths_are_rejected() {
    let mut f = Fixture::new(); set(f.receipt.as_object_mut().unwrap().get_mut("artifacts").unwrap(), "../outside", text("a".repeat(64))); f.write_receipt(); f.rejected("invalid artifact path");
    f.receipt.as_object_mut().unwrap().get_mut("artifacts").unwrap().as_object_mut().unwrap().remove("../outside");
    f.receipt.as_object_mut().unwrap().get_mut("artifacts").unwrap().as_object_mut().unwrap().remove("library.o"); f.write_receipt(); f.rejected("required artifact");
}
#[test]
fn test_explicit_selection_never_falls_back_to_a_pin() {
    let mut f = Fixture::new(); f.ctx.library_artifact = Some(f.directory.join("missing.json"));
    let error = f.ctx.runtime_provider().err().expect("explicit missing artifact must fail before attempting any pin build"); assert!(error.contains("explicit library artifact"), "{error}");
}
#[test]
fn test_duplicate_fields_and_unretained_interfaces_are_rejected() {
    let mut f = Fixture::new(); let path = f.directory.join("provider.json"); let original = fs::read_to_string(&path).unwrap();
    fs::write(&path, original.replacen("\"schema\": 1", "\"schema\": 1, \"schema\": 1", 1)).unwrap(); f.rejected("duplicate");
    f.receipt.as_object_mut().unwrap().get_mut("artifacts").unwrap().as_object_mut().unwrap().remove("library.cpk"); f.write_receipt(); f.rejected("required artifact bytes");
}

#[test]
fn test_named_variant_limit_keeps_its_actual_emission_phase() {
    use cinch_bootstrap::base_artifact::missing_list_object_variant as classify;
    let text = "bootstrap.runtime-ir:7:74: checked external variant is absent from the runtime object: i.Data$2eList$2eis$2dempty [O]\n";
    assert!(classify("list-string-O", 5, text));
    assert!(!classify("list-string-O", 4, text));
    assert!(!classify("concrete-string", 5, text));
    assert!(!classify("list-string-O", 5, &text.replace("[O]", "[R]")));
}

#[test]
fn test_builder_uses_fresh_embedded_producer_without_source_shadow() {
    use std::process::Command;
    use std::sync::{Arc, Mutex};
    let mut f = Fixture::new();
    let real_root = sys::find_repo_root();
    let host_triple = String::from_utf8(
        Command::new("rustc").arg("-vV").output().unwrap().stdout,
    )
    .unwrap()
    .lines()
    .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
    .expect("rustc -vV host triple");
    set(&mut f.metadata, "target", text(&host_triple));
    f.ctx.host = BootstrapContext::from_env().host;
    let output = f.directory.join("new-artifact");
    let cargo = f.directory.join("cargo");
    let commands = Arc::new(Mutex::new(Vec::new()));
    let captured = commands.clone();
    let metadata = f.metadata.clone();
    let rows = f.package();
    let built_output = output.clone();
    let mut seed_sources = BTreeMap::from([(
        "compiler/src/driver.rs".into(),
        b"embedded producer source".to_vec(),
    )]);
    let rt_root = real_root.join("seed/runtime");
    for path in sys::walk_files(&rt_root.join("src")).unwrap() {
        let rel = path.strip_prefix(&rt_root).unwrap().to_string_lossy().replace('\\', "/");
        seed_sources.insert(format!("compiler/runtime/{rel}"), fs::read(&path).unwrap());
    }
    for name in ["Cargo.toml", "Cargo.lock", "build.rs", "abi_source_manifest.rs"] {
        let p = rt_root.join(name);
        if p.is_file() {
            seed_sources.insert(format!("compiler/runtime/{name}"), fs::read(&p).unwrap());
        }
    }
    f.ctx.override_seed_sources = Some(seed_sources);
    f.ctx.run_hook = Some(Arc::new(move |command, _cwd, log, _append, env| {
        assert_eq!(env.unwrap().get("RUST_MIN_STACK").map(String::as_str), Some("67108864"));
        captured.lock().unwrap().push(command.to_vec());
        fs::write(log, b"successful producer output\n").unwrap();
        if command[0] == "cargo" {
            let target = PathBuf::from(&command[command.iter().position(|a| a == "--target-dir").unwrap() + 1]).join("release");
            fs::create_dir_all(&target).unwrap();
            let binary = target.join(if command.iter().any(|a| a == "--bin") { "cinch" } else { "libcinchruntime.a" });
            fs::write(&binary, b"fresh producer").unwrap();
            sys::set_mode(&binary, 0o755).unwrap();
        } else {
            assert_eq!(command[1], "emit-object");
            let entry = PathBuf::from(&command[2]);
            assert_eq!(fs::read(&entry).unwrap(), entry_source());
            assert!(!entry.parent().unwrap().join("data/string.cinch").exists());
            assert!(command.iter().any(|a| a == "--interface-package-only"));
            assert_eq!(command[command.iter().position(|a| a == "--interface-package-private").unwrap() + 1], "CinchBaseObject");
            fs::write(built_output.join("library.a"), b"object").unwrap();
            fs::write(built_output.join("library.ll"), b"LLVM").unwrap();
            fs::write(built_output.join("library.cpk"), pack(&rows, Some(&metadata)).unwrap()).unwrap();
        }
        Ok(0)
    }));
    let receipt = cinch_bootstrap::base_artifact::build(&f.ctx, &output, &cargo).unwrap();
    let provider = bootstrap_objects::artifact_provider(&f.ctx, &receipt).unwrap();
    assert_eq!(commands.lock().unwrap().len(), 2);
    assert_eq!(provider.identity.get("producer").unwrap().get_str("mode"), Some("fresh-embedded"));
    assert_eq!(provider.interface_package, output.join("library.cpk"));
    assert_eq!(fs::read(output.join("base/data/string.cinch")).unwrap(), fs::read(f.ctx.root.join("packages/stdlib/data/string.cinch")).unwrap());
    let proof = bootstrap::read_json(&output.join("source-proof.json"));
    assert_eq!(proof.get_bool("source_shadow_used"), Some(false));
    assert_eq!(proof.get_str("provider_receipt_sha256"), Some(sha256::file_hash(&receipt).unwrap().as_str()));
}

fn stage_family(f: &mut Fixture) {
    let provider = f.admit().unwrap();
    let stage = f.ctx.build.join("stage3");
    fs::create_dir_all(&stage).unwrap();
    fs::create_dir_all(f.ctx.build.join("stage2")).unwrap();
    for path in [stage.join("cinch"), f.ctx.build.join("stage2/cinch")] {
        fs::write(&path, b"same self-built compiler").unwrap();
        sys::set_mode(&path, 0o755).unwrap();
    }
    let package = stage.join("base.cpk");
    fs::copy(&provider.interface_package, &package).unwrap();
    let mut configuration = provider.configuration.clone();
    set(&mut configuration, "metadata", text(package.to_str().unwrap()));
    set(&mut configuration, "metadata_sha256", text(sha256::file_hash(&package).unwrap()));
    bootstrap::write_json(&stage.join("base-objects.json"), &configuration).unwrap();
    f.ctx.frozen_sources = Some(BTreeMap::from([("Main.cinch".into(), b"frozen compiler source".to_vec())]));
    let inputs = json::obj([
        ("source_sha256", text(bootstrap::source_hash(f.ctx.frozen_sources.as_ref().unwrap()))),
        ("built_by_stage", Json::Int(2)),
        ("protocol", Json::Int(bootstrap::PROTOCOL.into())),
        ("host", f.ctx.host.clone()),
        ("library_provider", provider.identity),
        ("builder_sha256", text(sha256::file_hash(&f.ctx.build.join("stage2/cinch")).unwrap())),
        ("interface_set_sha256", text(sha256::file_hash(&package).unwrap())),
        ("object_configuration_sha256", text(sha256::file_hash(&stage.join("base-objects.json")).unwrap())),
        ("runtime_archive_sha256", text(sha256::file_hash(&provider.runtime).unwrap())),
    ]);
    let mut artifacts = BTreeMap::new();
    for name in bootstrap::required_artifacts(&inputs) {
        let path = stage.join(name);
        if !path.exists() { fs::write(&path, b"retained stage output").unwrap(); }
        artifacts.insert(name.to_owned(), text(sha256::file_hash(&path).unwrap()));
    }
    bootstrap::write_json(&stage.join("stage.json"), &json::obj([
        ("status", text("built")),
        ("inputs", inputs),
        ("executable_sha256", text(sha256::file_hash(&stage.join("cinch")).unwrap())),
        ("artifacts", Json::Object(artifacts)),
    ])).unwrap();
    f.ctx.library_artifact = Some(f.directory.join("provider.json"));
}

#[test]
fn test_default_provider_and_stage3_selection_remain_explicit() {
    use cinch_bootstrap::base_artifact::stage3_artifacts;
    let mut f = Fixture::new(); stage_family(&mut f);
    f.ctx.library_artifact = None;
    let error = stage3_artifacts(&f.ctx).unwrap_err();
    assert!(error.contains("explicit --library-artifact"), "{error}");
    // A normal pinned epoch is still selectable without opting into an explicit receipt.
    let receipt_path = f.ctx.build.join("stage3/stage.json");
    let mut receipt = bootstrap::read_json(&receipt_path);
    let pinned_inputs = json::obj([
        ("protocol", Json::Int(3)),
        ("host", f.ctx.host.clone()),
        ("producer", bootstrap::read_json(&f.ctx.root.join("compiler/pins/library-provider.lock.json"))),
        ("roots_sha256", text(sha256::file_hash(&f.ctx.root.join("compiler/pins/library-object-roots.json")).unwrap())),
        ("entry_sha256", text(sha256::digest(bootstrap_objects::ENTRY))),
    ]);
    let mut identity = pinned_inputs.clone();
    set(&mut identity, "artifacts", f.receipt.get("artifacts").unwrap().clone());
    bootstrap::write_json(&f.directory.join("provider.json"), &json::obj([
        ("status", text("built")),
        ("inputs", pinned_inputs),
        ("artifacts", f.receipt.get("artifacts").unwrap().clone()),
    ])).unwrap();
    set(receipt.as_object_mut().unwrap().get_mut("inputs").unwrap(), "library_provider", identity);
    bootstrap::write_json(&receipt_path, &receipt).unwrap();
    assert!(stage3_artifacts(&f.ctx).is_ok());
    f.ctx.library_artifact = Some(f.directory.join("provider.json"));
    assert!(stage3_artifacts(&f.ctx).unwrap_err().contains("current checked compiler and library"));
}

#[test]
fn test_stage3_verifier_accepts_the_exact_explicit_library_epoch() {
    use cinch_bootstrap::base_artifact::stage3_artifacts;
    let mut f = Fixture::new(); stage_family(&mut f);
    let selected = stage3_artifacts(&f.ctx).unwrap();
    assert_eq!(selected.compiler, f.ctx.build.join("stage3/cinch"));
    assert_eq!(selected.runtime, f.directory.join("libcinchruntime.a"));
    assert_eq!(selected.interfaces, f.ctx.build.join("stage3/base.cpk"));
    assert_eq!(selected.objects, f.ctx.build.join("stage3/base-objects.json"));
    assert_eq!(selected.hashes[&f.directory.join("library.o")], sha256::file_hash(&f.directory.join("library.o")).unwrap());
    // Independently mutate every byte boundary used by the verifier; none may pass.
    for path in selected.hashes.keys() {
        let original = fs::read(path).unwrap();
        fs::write(path, b"tampered after selection").unwrap();
        assert!(stage3_artifacts(&f.ctx).is_err(), "tampering admitted: {}", path.display());
        fs::write(path, original).unwrap();
    }
    f.ctx.frozen_sources.as_mut().unwrap().insert("Main.cinch".into(), b"changed compiler".to_vec());
    assert!(stage3_artifacts(&f.ctx).unwrap_err().contains("current checked compiler and library"));
}

#[test]
fn selected_epoch_re_admits_retained_sources_without_rebinding_to_the_checkout() {
    let mut f = Fixture::new();
    stage_family(&mut f);
    let stage = f.ctx.build.join("stage3");
    let original = f.admit().unwrap().identity;
    fs::write(f.ctx.root.join("packages/stdlib/data/string.cinch"), b"a later source epoch").unwrap();
    fs::write(f.ctx.root.join("compiler/pins/library-object-roots.json"), b"later roots").unwrap();
    assert!(f.admit().is_err(), "current-source admission must still reject stale bytes");
    let selected = cinch_bootstrap::base_artifact::selected_provider(
        &f.ctx, &bootstrap::read_json(&stage.join("base-objects.json")), &original,
    ).unwrap();
    assert_eq!(selected.identity(), &original);
    assert_eq!(selected.provider().object, f.directory.join("library.o"));
}

#[test]
fn selected_library_ir_is_bound_to_stage_configuration_and_provider_receipt() {
    let mut f = Fixture::new();
    stage_family(&mut f);
    let stage = f.ctx.build.join("stage3");
    let ir = cinch_bootstrap::stage_targets::selected_library_ir(
        &f.ctx, &stage.join("base-objects.json"), Some(&stage.join("stage.json")),
    ).unwrap();
    assert!(ir.path.is_absolute());
    assert_eq!(ir.path, f.directory.join("library.ll"));
    assert_eq!(ir.sha256, sha256::file_hash(&ir.path).unwrap());
    fs::write(&ir.path, b"unadmitted provider LLVM").unwrap();
    let error = cinch_bootstrap::stage_targets::selected_library_ir(
        &f.ctx, &stage.join("base-objects.json"), Some(&stage.join("stage.json")),
    ).unwrap_err();
    assert!(error.contains("digest mismatch"), "{error}");
}

#[test]
fn selected_library_ir_rejects_resealed_provider_epoch_and_configuration_tampering() {
    for boundary in ["source-fingerprint", "producer-commands", "target-configuration"] {
        let mut f = Fixture::new();
        stage_family(&mut f);
        let stage = f.ctx.build.join("stage3");
        let objects = stage.join("base-objects.json");
        if boundary == "target-configuration" {
            let mut configuration = bootstrap::read_json(&objects);
            set(&mut configuration, "target", text("powerpc64-unknown-linux-gnu"));
            bootstrap::write_json(&objects, &configuration).unwrap();
            let mut receipt = bootstrap::read_json(&stage.join("stage.json"));
            set(receipt.as_object_mut().unwrap().get_mut("inputs").unwrap(),
                "object_configuration_sha256", text(sha256::file_hash(&objects).unwrap()));
            bootstrap::write_json(&stage.join("stage.json"), &receipt).unwrap();
        } else {
            let producer = f.receipt.as_object_mut().unwrap().get_mut("producer").unwrap();
            if boundary == "source-fingerprint" {
                set(producer, "source_sha256", text("c".repeat(64)));
            } else {
                set(producer, "commands", Json::Array(vec![text("a different producer build")]));
            }
            f.write_receipt();
        }
        let error = cinch_bootstrap::stage_targets::selected_library_ir(
            &f.ctx, &objects, Some(&stage.join("stage.json")),
        ).unwrap_err();
        assert!(error.contains("selected") || error.contains("configuration"), "{boundary}: {error}");
    }
}

#[test]
fn selected_library_ir_requires_a_lowercase_receipt_digest_and_packed_abi_match() {
    let f = Fixture::new();
    let mut provider = f.admit().unwrap();
    let artifacts = provider.identity.as_object_mut().unwrap().get_mut("artifacts").unwrap();
    set(artifacts, "library.ll", text(sha256::file_hash(&f.directory.join("library.ll")).unwrap().to_uppercase()));
    assert!(cinch_bootstrap::base_artifact::library_ir(&provider).unwrap_err().contains("valid LLVM digest"));
    let mut provider = f.admit().unwrap();
    fs::write(f.directory.join("library.ll"), b"resealed LLVM without matching ABI").unwrap();
    let artifacts = provider.identity.as_object_mut().unwrap().get_mut("artifacts").unwrap();
    set(artifacts, "library.ll", text(sha256::file_hash(&f.directory.join("library.ll")).unwrap()));
    assert!(cinch_bootstrap::base_artifact::library_ir(&provider).unwrap_err().contains("object ABI"));
}

#[test]
fn runner_exports_only_receipt_admitted_library_ir_and_forwards_explicit_receipt() {
    let mut f = Fixture::new();
    stage_family(&mut f);
    let out = f.ctx.build.join("selected-tests");
    fs::create_dir_all(&out).unwrap();
    let environment = cinch_bootstrap::stage_targets::setup_target_env(&f.ctx, 3, &out, &f.ctx.root, None).unwrap();
    assert_eq!(environment["CINCH_TEST_LIBRARY_IR"], f.directory.join("library.ll").to_str().unwrap());
    assert_eq!(environment["CINCH_TEST_LIBRARY_IR_SHA256"], sha256::file_hash(&f.directory.join("library.ll")).unwrap());
    let wrapper = fs::read_to_string(out.join("frontend")).unwrap();
    assert!(wrapper.contains("--stage-receipt"));
    assert!(wrapper.contains("--library-artifact"));
    assert!(wrapper.contains(f.directory.join("provider.json").to_str().unwrap()));
}

#[test]
fn selected_pinned_provider_keeps_its_recorded_epoch_and_llvm_authority() {
    let f = Fixture::new();
    let provider = f.admit().unwrap();
    let inputs = json::obj([
        ("protocol", Json::Int(3)),
        ("host", f.ctx.host.clone()),
        ("producer", bootstrap::read_json(&f.ctx.root.join("compiler/pins/library-provider.lock.json"))),
        ("roots_sha256", text(sha256::file_hash(&f.directory.join("roots.json")).unwrap())),
        ("entry_sha256", text(sha256::digest(bootstrap_objects::ENTRY))),
    ]);
    let mut identity = inputs.clone();
    set(&mut identity, "artifacts", provider.identity.get("artifacts").unwrap().clone());
    bootstrap::write_json(&f.directory.join("provider.json"), &json::obj([
        ("status", text("built")), ("inputs", inputs),
        ("artifacts", identity.get("artifacts").unwrap().clone()),
    ])).unwrap();
    let selected = cinch_bootstrap::base_artifact::selected_provider(&f.ctx, &provider.configuration, &identity).unwrap();
    assert_eq!(selected.identity(), &identity);
    assert_eq!(cinch_bootstrap::base_artifact::library_ir(selected.provider()).unwrap().sha256, sha256::digest(b"LLVM"));
}

#[test]
fn current_only_method_demands_are_bound_to_the_artifact() {
    let mut f = Fixture::new();
    let pins = f.ctx.root.join("compiler/pins");
    let pinned = fs::read(pins.join("library-object-roots.json")).unwrap();
    let extra = doc(r#"{"schema":1,"methods":[{"class":"Example.C","slot":3,"own":"TT"}]}"#);
    bootstrap::write_json(&pins.join("current-library-object-roots.json"), &extra).unwrap();
    f.rejected("requested object roots differ");
    let merged = bootstrap_objects::current_library_roots(&f.ctx.root).unwrap();
    assert_eq!(fs::read(pins.join("library-object-roots.json")).unwrap(), pinned);
    fs::write(f.directory.join("roots.json"), merged).unwrap();
    f.seal(true);
    f.rejected("method specialization is absent");
}
