//! Fresh embedded-family base artifacts; never substitute pinned or shadow sources.
use std::{collections::{BTreeMap, BTreeSet}, env, fs, path::{Path, PathBuf}};
use crate::{bootstrap::{self, BootstrapContext}, bootstrap_interfaces::content_hash, bootstrap_objects::{self}, json::{self, Json}, sha256, sys, toml};
fn string(value: impl AsRef<Path>) -> Json { Json::Str(value.as_ref().to_string_lossy().into_owned()) }
fn hash(path: &Path) -> Result<Json, String> { sha256::file_hash(path).map(Json::Str).map_err(|e| format!("hash {}: {e}", path.display())) }
fn copy(source: &Path, destination: &Path) -> Result<(), String> { if let Some(parent) = destination.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; } fs::copy(source, destination).map(|_| ()).map_err(|e| format!("copy {} -> {}: {e}", source.display(), destination.display())) }
pub fn missing_list_object_variant(name: &str, code: i32, diagnostics: &str) -> bool {
    name == "list-string-O" && code == 5 && bootstrap_objects::requested_roots(diagnostics).get("units").and_then(Json::as_array).map_or(false, |units| units.iter().any(|unit| matches!(unit.get_str("symbol"), Some("data/list.is-empty" | "Data.List.is-empty")) && unit.get_str("classes") == Some("O")))
}

/// Resolve parallelism for `cinch-build-base-artifact` LLVM IR compilation:
/// explicit `--jobs`/`-j`, then `CINCH_BOOTSTRAP_JOBS`, then `CINCH_CARGO_JOBS`,
/// defaulting to `min(available_parallelism, 8)`.
pub fn resolve_jobs(flag: Option<i64>) -> Result<usize, String> {
    let parsed = match flag {
        Some(v) => Some(v),
        None => {
            let mut from_env = None;
            for var in ["CINCH_BOOTSTRAP_JOBS", "CINCH_CARGO_JOBS"] {
                if let Ok(raw) = env::var(var) {
                    let trimmed = raw.trim();
                    if !trimmed.is_empty() {
                        let v = trimmed
                            .parse::<i64>()
                            .map_err(|_| format!("{var} must be a positive integer"))?;
                        from_env = Some(v);
                        break;
                    }
                }
            }
            from_env
        }
    };
    let Some(jobs) = parsed else {
        return Ok(sys::cpu_count().clamp(1, 8));
    };
    if !(1..=256).contains(&jobs) {
        return Err("--jobs (or CINCH_BOOTSTRAP_JOBS / CINCH_CARGO_JOBS) must be between 1 and 256".into());
    }
    Ok(jobs as usize)
}

/// Resolve optional explicit shard count (`--shards` or `CINCH_BOOTSTRAP_SHARDS`).
/// Returns `0` when unspecified so `shard_ir::default_object_shards` sizes shards automatically.
pub fn resolve_shards(flag: Option<i64>) -> Result<usize, String> {
    let parsed = match flag {
        Some(v) => Some(v),
        None => match env::var("CINCH_BOOTSTRAP_SHARDS") {
            Ok(raw) if !raw.trim().is_empty() => Some(
                raw.trim()
                    .parse::<i64>()
                    .map_err(|_| "CINCH_BOOTSTRAP_SHARDS must be a positive integer")?,
            ),
            _ => None,
        },
    };
    let Some(shards) = parsed else {
        return Ok(0);
    };
    if !(1..=256).contains(&shards) {
        return Err("--shards (or CINCH_BOOTSTRAP_SHARDS) must be between 1 and 256".into());
    }
    Ok(shards as usize)
}

/// Build the `CINCH_CLANG` wrapper environment for parallel sharded `library.ll` compilation.
/// Returns an empty map when `ctx.jobs <= 1` (and no multi-shard override is set) or when
/// no sharding wrapper binary is available.
pub fn object_clang_environment(ctx: &BootstrapContext) -> BTreeMap<String, String> {
    let explicit_shards = ctx.shards > 1;
    if ctx.jobs <= 1 && !explicit_shards {
        return BTreeMap::new();
    }
    let (wrapper, self_wrapper) = if let Ok(exe) = env::current_exe() {
        let is_self_bin = exe
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|stem| stem == "cinch-build-base-artifact");
        if is_self_bin && sys::is_executable(&exe) {
            (Some(sys::resolve_path(&exe)), true)
        } else {
            (None, false)
        }
    } else {
        (None, false)
    };
    let wrapper = wrapper.or_else(|| {
        if let Ok(explicit) = env::var("CINCH_SHARD_IR_BIN") {
            let p = PathBuf::from(explicit.trim());
            if !p.as_os_str().is_empty() && sys::is_executable(&p) {
                return Some(sys::resolve_path(&p));
            }
        }
        if let Some(bin) = sys::find_sibling_bin("cinch-shard-ir") {
            return Some(sys::resolve_path(&bin));
        }
        let script = ctx.root.join("tooling/shard-ir.sh");
        if sys::is_executable(&script) {
            return Some(sys::resolve_path(&script));
        }
        None
    });
    let Some(wrapper) = wrapper else {
        return BTreeMap::new();
    };
    let mut real = env::var("CINCH_CLANG")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| sys::which("clang").map(|p| p.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "clang".into());
    if sys::resolve_path(Path::new(&real)) == wrapper {
        real = sys::which("clang")
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "clang".into());
    }
    let mut env_map = BTreeMap::new();
    env_map.insert("CINCH_CLANG".into(), wrapper.to_string_lossy().into_owned());
    env_map.insert("CINCH_CLANG_REAL".into(), real);
    env_map.insert("CINCH_BOOTSTRAP_JOBS".into(), ctx.jobs.max(1).to_string());
    env_map.insert("CINCH_SHARD_COMPILE_ONLY".into(), "1".into());
    env_map.insert("CINCH_SHARD_PARTITION".into(), "balanced".into());
    if explicit_shards {
        env_map.insert("CINCH_BOOTSTRAP_SHARDS".into(), ctx.shards.to_string());
    }
    if self_wrapper {
        env_map.insert("CINCH_BASE_ARTIFACT_CLANG_WRAPPER".into(), "1".into());
    }
    env_map
}

/// Build and admit a self-contained current-source epoch in a newly created directory.
pub fn build(ctx: &BootstrapContext, output: &Path, cargo_target: &Path) -> Result<PathBuf, String> {
    build_with_compiler(ctx, output, cargo_target, None)
}

/// Build and admit a current-source epoch, optionally reusing a prebuilt Seed compiler.
pub fn build_with_compiler(ctx: &BootstrapContext, output: &Path, cargo_target: &Path, prebuilt_compiler: Option<&Path>) -> Result<PathBuf, String> {
    let output = sys::resolve_path(output); let cargo_target = sys::resolve_path(cargo_target);
    if let Some(parent) = output.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    fs::create_dir(&output).map_err(|e| format!("new artifact directory {}: {e}", output.display()))?;
    let source_files = ctx.override_seed_sources.clone().map(Ok).unwrap_or_else(|| ctx.seed_sources(&ctx.root))?;
    let source_hash = bootstrap::source_hash(&source_files);
    let environment = BTreeMap::from([
        ("RUST_MIN_STACK".into(), "67108864".into()),
        ("CINCH_BASE".into(), output.join("base").to_string_lossy().into_owned()),
    ]);
    let mut emit_environment = environment.clone();
    emit_environment.extend(object_clang_environment(ctx));
    let mut commands = Vec::new();
    let mut execute = |command: Vec<String>, cwd: &Path, log: &Path, env_map: &BTreeMap<String, String>| -> Result<(), String> {
        commands.push(json::obj([("command", Json::Array(command.iter().cloned().map(Json::Str).collect())), ("cwd", string(cwd)), ("log", string(log))]));
        let code = ctx.run_cmd(&command, cwd, log, false, Some(env_map))?;
        if code != 0 { return Err(format!("artifact producer exited {code}: {}\n{}", command.join(" "), bootstrap::failure_evidence(&[log]))); } Ok(())
    };
    let seed = bootstrap::seed_source_root(&ctx.root);
    let arg = |path: &Path| path.to_string_lossy().into_owned();
    if let Some(compiler) = prebuilt_compiler {
        let compiler = sys::resolve_path(compiler);
        fs::write(output.join("compiler-build.log"), format!("prebuilt compiler: {}\n", compiler.display())).map_err(|e| e.to_string())?;
        copy(&compiler, &output.join("cinch"))?;
    } else {
        execute(vec!["cargo".into(), "build".into(), "--locked".into(), "--release".into(), "--bin".into(), "cinch".into(), "--target-dir".into(), arg(&cargo_target)], &seed, &output.join("compiler-build.log"), &environment)?;
        copy(&cargo_target.join("release/cinch"), &output.join("cinch"))?;
    }
    let package_path = bootstrap::base_library_root(&ctx.root).join("package.toml");
    let package = toml::parse(&fs::read_to_string(&package_path).map_err(|e| e.to_string())?).map_err(|e| e.0)?;
    let mut sources = BTreeMap::new();
    for module in package.get("modules").and_then(Json::as_array).ok_or("base package has no modules")? {
        let path = module.get_str("path").ok_or("base module has no path")?; let name = module.get_str("name").unwrap_or_else(|| path.strip_suffix(".cinch").unwrap_or(path));
        let relative = format!("base/{path}"); let destination = output.join(&relative);
        copy(&package_path.parent().unwrap().join(path), &destination)?;
        sources.insert(name.to_owned(), json::obj([("path", Json::Str(relative)), ("sha256", hash(&destination)?)]));
    }
    copy(&package_path, &output.join("base/package.toml"))?;
    let roots = output.join("roots.json");
    fs::write(&roots, bootstrap_objects::current_library_roots(&ctx.root)?).map_err(|e| e.to_string())?;
    let roots_doc = json::parse_unique(&fs::read_to_string(&roots).map_err(|e| e.to_string())?).map_err(|e| e.0)?;
    let base_mods: BTreeSet<String> = sources.keys().cloned().collect();
    let mut compiler_sources = BTreeMap::new();
    let comp_cinch_dir = ctx.root.join("compiler/cinch");
    if comp_cinch_dir.is_dir() {
        for path in sys::walk_files(&comp_cinch_dir).map_err(|e| format!("walk {}: {e}", comp_cinch_dir.display()))? {
            if path.extension().and_then(|s| s.to_str()) == Some("cinch") {
                if let Ok(bytes) = fs::read(&path) {
                    compiler_sources.insert(path.to_string_lossy().into_owned(), bytes);
                }
            }
        }
    }
    let comp_main = ctx.root.join("compiler/Main.cinch");
    if comp_main.is_file() {
        if let Ok(bytes) = fs::read(&comp_main) {
            compiler_sources.insert(comp_main.to_string_lossy().into_owned(), bytes);
        }
    }
    let compiler_sources = if !compiler_sources.is_empty()
        && ctx.root.join("packages/stdlib/package.toml").is_file()
    {
        crate::stdlib_closure::resolve_stdlib_closure(&ctx.root, &compiler_sources)?
    } else {
        compiler_sources
    };
    let library = output.join("library"); fs::create_dir(&library).map_err(|e| e.to_string())?;
    let entry = library.join("CinchBaseObject.cinch");
    let entry_bytes = bootstrap_objects::artifact_entry_for_roots(&roots_doc, &base_mods, &compiler_sources);
    fs::write(&entry, &entry_bytes).map_err(|e| e.to_string())?;
    emit_environment.entry("CINCH_CLANG".into()).or_insert_with(|| arg(&ctx.shard_ir_wrapper()));
    emit_environment.entry("CINCH_CLANG_REAL".into()).or_insert_with(|| {
        std::env::var("CINCH_CLANG")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| sys::which("clang").map(|p| p.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "clang".into())
    });
    emit_environment
        .entry("CINCH_BOOTSTRAP_JOBS".into())
        .or_insert_with(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).to_string());
    emit_environment.insert("CINCH_SHARD_ARCHIVE".into(), "1".into());
    // Keep portable prebuilt `library.a` members as standard native `.o` files so GNU ld,
    // lld, ld64, debug (-O0/-O1), release (-O2), and external test linkers all accept it
    // without requiring `-flto=thin`. ThinLTO release builds still link native archives cleanly.
    emit_environment.insert("CINCH_THINLTO".into(), "0".into());
    execute(vec![arg(&output.join("cinch")), "emit-object".into(), arg(&entry), "--object-roots".into(), arg(&roots), "--interface-package-only".into(), "--interface-package-private".into(), "CinchBaseObject".into(), "--opt-level".into(), "2".into(), "-o".into(), arg(&output.join("library.a"))], &library, &output.join("object-build.log"), &emit_environment)?;
    let current = ctx.override_seed_sources.clone().map(Ok).unwrap_or_else(|| ctx.seed_sources(&ctx.root))?;
    if bootstrap::source_hash(&current) != source_hash { return Err("compiler/base sources changed during the artifact build".into()); }
    let metadata = bootstrap_objects::packed_provider_metadata(&output.join("library.cpk"), &package)?;
    let runtime_sources = source_files.into_iter().filter(|(name, _)| name.starts_with("compiler/runtime/")).collect();
    let runtime_authority = crate::runtime_build::build_native_runtime(
        &ctx.root, &runtime_sources, &metadata, &output.join("libcinchruntime.a"),
    )?;
    let mut retained: BTreeSet<String> = ["cinch", "libcinchruntime.a", "library.a", "library.ll", "library.cpk", "base/package.toml", "roots.json", "library/CinchBaseObject.cinch", "compiler-build.log", "runtime-build.log", "object-build.log"].into_iter().map(str::to_owned).collect();
    for row in sources.values() { retained.insert(row.get_str("path").unwrap().into()); }
    let mut artifacts = BTreeMap::new(); for name in retained { artifacts.insert(name.clone(), hash(&output.join(name))?); }
    let receipt = json::obj([("schema", Json::Int(1)), ("kind", Json::Str("current-base-artifact".into())), ("host", ctx.host.clone()), ("target", metadata.get("target").cloned().ok_or("metadata has no target")?), ("runtime_abi", metadata.get("runtime_abi").cloned().ok_or("metadata has no runtime ABI")?), ("producer", json::obj([("compiler_sha256", artifacts["cinch"].clone()), ("source_sha256", Json::Str(source_hash.clone())), ("mode", Json::Str("fresh-embedded".into())), ("commands", Json::Array(commands)), ("builder_script_sha256", Json::Str(sha256::digest(include_bytes!("base_artifact.rs"))))])), ("runtime", json::obj([("runtime_abi", metadata.get("runtime_abi").unwrap().clone()), ("sha256", artifacts["libcinchruntime.a"].clone()), ("source_sha256", Json::Str(bootstrap::source_hash(&runtime_sources)))])), ("sources", Json::Object(sources.clone())), ("artifacts", Json::Object(artifacts))]);
    let mut receipt = receipt;
    receipt.as_object_mut().expect("provider receipt").get_mut("runtime")
        .and_then(Json::as_object_mut).expect("provider runtime")
        .insert("build".into(), runtime_authority.receipt().to_json());
    let path = output.join("provider.json"); bootstrap::write_json(&path, &receipt)?; bootstrap_objects::artifact_provider(ctx, &path)?;
    let string = sources
        .get("data/string")
        .or_else(|| sources.get("Data.String"))
        .ok_or("base has no data/string (or Data.String)")?;
    let string_bytes = fs::read(output.join(string.get_str("path").unwrap())).map_err(|e| e.to_string())?;
    bootstrap::write_json(&output.join("source-proof.json"), &json::obj([("compiler_source_sha256", Json::Str(source_hash)), ("string_sha256", string.get("sha256").unwrap().clone()), ("string_source_hash", Json::Str(content_hash(&string_bytes))), ("provider_receipt_sha256", hash(&path)?), ("source_shadow_used", Json::Bool(false))]))?;
    Ok(path)
}

pub fn cli(args: &[String]) -> Result<(), String> {
    let mut output = None;
    let mut cargo_target = None;
    let mut compiler = None;
    let mut jobs_flag: Option<i64> = None;
    let mut shards_flag: Option<i64> = None;
    let mut iter = args.iter();
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--output" => output = Some(PathBuf::from(iter.next().ok_or("--output requires a path")?)),
            "--cargo-target" => cargo_target = Some(PathBuf::from(iter.next().ok_or("--cargo-target requires a path")?)),
            "--compiler" => compiler = Some(PathBuf::from(iter.next().ok_or("--compiler requires a path")?)),
            "-j" | "--jobs" => {
                let raw = iter.next().ok_or("--jobs requires a positive integer")?;
                jobs_flag = Some(raw.parse::<i64>().map_err(|_| "--jobs must be a positive integer")?);
            }
            "--shards" => {
                let raw = iter.next().ok_or("--shards requires a positive integer")?;
                shards_flag = Some(raw.parse::<i64>().map_err(|_| "--shards must be a positive integer")?);
            }
            s if s.starts_with("--jobs=") => {
                let raw = &s["--jobs=".len()..];
                jobs_flag = Some(raw.parse::<i64>().map_err(|_| "--jobs must be a positive integer")?);
            }
            s if s.starts_with("-j") && s.len() > 2 => {
                let raw = &s[2..];
                jobs_flag = Some(raw.parse::<i64>().map_err(|_| "--jobs must be a positive integer")?);
            }
            s if s.starts_with("--shards=") => {
                let raw = &s["--shards=".len()..];
                shards_flag = Some(raw.parse::<i64>().map_err(|_| "--shards must be a positive integer")?);
            }
            "--help" | "-h" => {
                println!("Build an admitted fresh embedded current-base artifact\nUsage: build-base-artifact --output NEW_DIRECTORY [--cargo-target DIRECTORY] [--compiler PATH] [--jobs N] [--shards N]");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {flag}")),
        }
    }
    let cargo_target = match cargo_target { Some(p) => p, None if compiler.is_some() => PathBuf::from("."), None => return Err("--cargo-target is required".into()) };
    let mut ctx = BootstrapContext::from_env();
    ctx.jobs = resolve_jobs(jobs_flag)?;
    ctx.shards = resolve_shards(shards_flag)?;
    let path = build_with_compiler(&ctx, &output.ok_or("--output is required")?, &cargo_target, compiler.as_deref())?;
    println!("{}", path.display());
    Ok(())
}

#[derive(Debug)]
pub struct Stage3Artifacts {
    pub compiler: PathBuf,
    pub interfaces: PathBuf,
    pub objects: PathBuf,
    pub runtime: PathBuf,
    pub hashes: BTreeMap<PathBuf, String>,
}

/// Admit the exact source/provider epoch and every byte consumed by Stage3 tests.
pub fn stage3_artifacts(ctx: &BootstrapContext) -> Result<Stage3Artifacts, String> {
    let stage = ctx.build.join("stage3");
    let receipt = bootstrap::read_json(&stage.join("stage.json"));
    let inputs = receipt.get("inputs").ok_or("Stage3 frontend tests require the current checked compiler and library")?;
    let provider = inputs.get("library_provider").ok_or("Stage3 receipt has no library provider")?;
    let objects = stage.join("base-objects.json");
    let configuration = bootstrap::read_json(&objects);
    let selected = selected_provider(ctx, &configuration, provider)?;
    let library_matches = if provider.get_str("kind") == Some("current-base-artifact") {
        if ctx.library_artifact.is_none() {
            return Err("this Stage3 requires its explicit --library-artifact receipt".into());
        }
        provider == &ctx.runtime_provider()?.identity
    } else {
        ctx.library_artifact.is_none()
            && provider.get("producer") == Some(&bootstrap::read_json(&ctx.root.join("compiler/pins/library-provider.lock.json")))
            && provider.get("roots_sha256") == Some(&hash(&ctx.root.join("compiler/pins/library-object-roots.json"))?)
    };
    if inputs.get_str("source_sha256") != Some(bootstrap::source_hash(&ctx.compiler_sources(selected.runtime_artifact())?).as_str())
        || inputs.get_i64("built_by_stage") != Some(2)
        || inputs.get_i64("protocol") != Some(bootstrap::PROTOCOL)
        || inputs.get("host") != Some(&ctx.host)
        || !bootstrap::cached(&stage, inputs)
        || !library_matches
    {
        return Err("Stage3 frontend tests require the current checked compiler and library".into());
    }
    let compiler = stage.join("cinch");
    let interfaces = stage.join("base.cpk");
    let object = PathBuf::from(configuration.get_str("object").ok_or("Stage3 configuration has no object")?);
    let metadata = PathBuf::from(configuration.get_str("metadata").ok_or("Stage3 configuration has no metadata")?);
    let runtime = selected.runtime_archive().to_path_buf();
    let mut hashes = BTreeMap::new();
    for (name, digest) in provider.get("artifacts").and_then(Json::as_object).ok_or("Stage3 provider has no artifact digests")? {
        hashes.insert(runtime.parent().unwrap().join(name), digest.as_str().ok_or("invalid Stage3 artifact digest")?.to_owned());
    }
    for (path, digest) in [
        (ctx.build.join("stage2/cinch"), inputs.get_str("builder_sha256")),
        (compiler.clone(), receipt.get_str("executable_sha256")),
        (interfaces.clone(), inputs.get_str("interface_set_sha256")),
        (objects.clone(), inputs.get_str("object_configuration_sha256")),
        (object, configuration.get_str("object_sha256")),
        (metadata, configuration.get_str("metadata_sha256")),
        (runtime.clone(), inputs.get_str("runtime_archive_sha256")),
    ] {
        hashes.insert(path, digest.ok_or("Stage3 receipt has an incomplete digest set")?.to_owned());
    }
    for (key, path) in [("interface_package_sha256", &interfaces), ("packed_object_configuration_sha256", &objects)] {
        if let Some(digest) = inputs.get_str(key) { hashes.insert(path.clone(), digest.into()); }
    }
    if inputs.get_str("builder_sha256") != receipt.get_str("executable_sha256")
        || hashes.iter().any(|(path, digest)| sha256::file_hash(path).ok().as_deref() != Some(digest.as_str()))
    {
        return Err("Stage3 frontend test artifacts changed".into());
    }
    Ok(Stage3Artifacts { compiler, interfaces, objects, runtime, hashes })
}

pub struct AdmittedSelectedProvider {
    provider: crate::bootstrap::ProviderInfo,
    runtime_artifact: Option<crate::runtime_build::RuntimeArtifactAuthority>,
}

impl AdmittedSelectedProvider {
    pub fn provider(&self) -> &crate::bootstrap::ProviderInfo { &self.provider }
    pub fn runtime_archive(&self) -> &Path { &self.provider.runtime }
    pub fn identity(&self) -> &Json { &self.provider.identity }
    pub fn configuration(&self) -> &Json { &self.provider.configuration }
    pub fn runtime_artifact(&self) -> Option<&crate::runtime_build::RuntimeArtifactAuthority> {
        self.runtime_artifact.as_ref()
    }
}

/// Re-admit the immutable producer named by a selected stage, not today's source epoch.
/// Configuration metadata may be the stage's byte-identical packed-package copy.
pub fn selected_provider(
    ctx: &BootstrapContext,
    configuration: &Json,
    identity: &Json,
) -> Result<AdmittedSelectedProvider, String> {
    let object = PathBuf::from(configuration.get_str("object").ok_or("selected configuration has no object")?);
    let directory = object.parent().ok_or("selected object has no provider directory")?;
    let provider = match identity.get_str("kind") {
        Some("current-base-artifact") => {
            let receipt = ctx.library_artifact.clone().unwrap_or_else(|| directory.join("provider.json"));
            bootstrap_objects::selected_artifact_provider(ctx, &receipt, identity)?
        }
        None => bootstrap_objects::selected_pinned_provider(directory, identity)?,
        Some(_) => return Err("unsupported selected provider kind".into()),
    };
    let metadata = configuration.get_str("metadata").ok_or("selected configuration has no metadata")?;
    let mut expected = provider.configuration.clone();
    expected.as_object_mut().ok_or("invalid provider configuration")?
        .insert("metadata".into(), Json::Str(metadata.into()));
    if let Some(archive) = configuration.get_str("runtime_archive") {
        if Path::new(archive) != provider.runtime {
            return Err("runtime archive selection differs from the admitted producer".into());
        }
        expected.as_object_mut().expect("provider configuration")
            .insert("runtime_archive".into(), Json::Str(archive.into()));
    }
    if *configuration != expected
        || sha256::file_hash(Path::new(metadata)).ok().as_deref() != expected.get_str("metadata_sha256")
    {
        return Err("object configuration differs from the selected provider epoch".into());
    }
    let runtime_artifact = crate::runtime_build::validate_selected_provider_runtime(
        &provider.identity, &provider.configuration, &provider.runtime,
    )?;
    Ok(AdmittedSelectedProvider { provider, runtime_artifact })
}

#[derive(Debug, PartialEq, Eq)]
pub struct LibraryIr {
    pub path: PathBuf,
    pub sha256: String,
}

/// Authenticate provider LLVM against both its retained receipt and packed object ABI.
pub fn library_ir(provider: &crate::bootstrap::ProviderInfo) -> Result<LibraryIr, String> {
    library_ir_bytes(provider).map(|(ir, _)| ir)
}

pub(crate) fn library_ir_bytes(provider: &crate::bootstrap::ProviderInfo) -> Result<(LibraryIr, Vec<u8>), String> {
    let directory = provider.object.parent().ok_or("invalid provider object path")?;
    let path = sys::resolve_path(&directory.join("library.ll"));
    let expected = provider.identity.get("artifacts").and_then(|a| a.get_str("library.ll"))
        .filter(|digest| sys::is_hex_len(digest, 64)).ok_or("selected provider has no valid LLVM digest")?;
    let bytes = fs::read(&path).map_err(|e| format!("read selected library LLVM {}: {e}", path.display()))?;
    if sha256::digest(&bytes) != expected {
        return Err("selected library LLVM differs from its receipt".into());
    }
    let package = fs::read(&provider.interface_package).map_err(|e| format!("read selected provider package: {e}"))?;
    let metadata = crate::pack_interfaces::PackedInterfaces::parse(&package)?.metadata()?;
    if metadata.get_str("ir_content_hash") != Some(content_hash(&bytes).as_str()) {
        return Err("selected library LLVM differs from its object ABI".into());
    }
    Ok((LibraryIr { path, sha256: expected.into() }, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn resolve_jobs_respects_flag_env_and_bounds() {
        let _guard = ENV_LOCK.lock().unwrap();
        let saved_boot = env::var_os("CINCH_BOOTSTRAP_JOBS");
        let saved_cargo = env::var_os("CINCH_CARGO_JOBS");
        env::remove_var("CINCH_BOOTSTRAP_JOBS");
        env::remove_var("CINCH_CARGO_JOBS");

        assert_eq!(resolve_jobs(Some(4)).unwrap(), 4);
        assert!(resolve_jobs(Some(0)).is_err());
        assert!(resolve_jobs(Some(300)).is_err());
        assert_eq!(resolve_jobs(None).unwrap(), sys::cpu_count().clamp(1, 8));

        env::set_var("CINCH_CARGO_JOBS", "6");
        assert_eq!(resolve_jobs(None).unwrap(), 6);
        assert_eq!(resolve_jobs(Some(3)).unwrap(), 3);

        env::set_var("CINCH_BOOTSTRAP_JOBS", "5");
        assert_eq!(resolve_jobs(None).unwrap(), 5);

        match saved_boot {
            Some(v) => env::set_var("CINCH_BOOTSTRAP_JOBS", v),
            None => env::remove_var("CINCH_BOOTSTRAP_JOBS"),
        }
        match saved_cargo {
            Some(v) => env::set_var("CINCH_CARGO_JOBS", v),
            None => env::remove_var("CINCH_CARGO_JOBS"),
        }
    }

    #[test]
    fn resolve_shards_respects_flag_env_and_auto_default() {
        let _guard = ENV_LOCK.lock().unwrap();
        let saved = env::var_os("CINCH_BOOTSTRAP_SHARDS");
        env::remove_var("CINCH_BOOTSTRAP_SHARDS");

        assert_eq!(resolve_shards(None).unwrap(), 0);
        assert_eq!(resolve_shards(Some(8)).unwrap(), 8);
        assert!(resolve_shards(Some(0)).is_err());

        env::set_var("CINCH_BOOTSTRAP_SHARDS", "12");
        assert_eq!(resolve_shards(None).unwrap(), 12);
        assert_eq!(resolve_shards(Some(4)).unwrap(), 4);

        match saved {
            Some(v) => env::set_var("CINCH_BOOTSTRAP_SHARDS", v),
            None => env::remove_var("CINCH_BOOTSTRAP_SHARDS"),
        }
    }

    #[test]
    fn object_clang_environment_enables_compile_only_sharding_when_parallel() {
        let _guard = ENV_LOCK.lock().unwrap();
        let saved_bin = env::var_os("CINCH_SHARD_IR_BIN");
        let saved_clang = env::var_os("CINCH_CLANG");
        let temp = sys::TempDir::new("base-art-env-").unwrap();
        let fake_wrapper = temp.path().join("fake-shard-ir");
        fs::write(&fake_wrapper, "#!/bin/sh\nexit 0\n").unwrap();
        sys::set_mode(&fake_wrapper, 0o755).unwrap();
        env::set_var("CINCH_SHARD_IR_BIN", &fake_wrapper);
        env::set_var("CINCH_CLANG", "/usr/bin/custom-clang");

        let mut ctx = BootstrapContext::from_env();
        ctx.jobs = 1;
        ctx.shards = 0;
        assert!(object_clang_environment(&ctx).is_empty());

        ctx.jobs = 4;
        let env_map = object_clang_environment(&ctx);
        assert_eq!(
            env_map.get("CINCH_CLANG").map(String::as_str),
            Some(sys::resolve_path(&fake_wrapper).to_string_lossy().as_ref())
        );
        assert_eq!(
            env_map.get("CINCH_CLANG_REAL").map(String::as_str),
            Some("/usr/bin/custom-clang")
        );
        assert_eq!(env_map.get("CINCH_BOOTSTRAP_JOBS").map(String::as_str), Some("4"));
        assert_eq!(env_map.get("CINCH_SHARD_COMPILE_ONLY").map(String::as_str), Some("1"));
        assert_eq!(env_map.get("CINCH_SHARD_PARTITION").map(String::as_str), Some("balanced"));
        assert!(!env_map.contains_key("CINCH_BOOTSTRAP_SHARDS"));

        ctx.shards = 10;
        let env_map = object_clang_environment(&ctx);
        assert_eq!(env_map.get("CINCH_BOOTSTRAP_SHARDS").map(String::as_str), Some("10"));

        match saved_bin {
            Some(v) => env::set_var("CINCH_SHARD_IR_BIN", v),
            None => env::remove_var("CINCH_SHARD_IR_BIN"),
        }
        match saved_clang {
            Some(v) => env::set_var("CINCH_CLANG", v),
            None => env::remove_var("CINCH_CLANG"),
        }
    }
}
