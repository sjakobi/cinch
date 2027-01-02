//! One native runtime producer and its retained build record.
//! The record is data. Executable authority is minted only by the actual build
//! below or by the existing authenticated selected-provider admission.
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}, process::Command,
    sync::{Arc, Mutex, LazyLock, atomic::{AtomicU64, Ordering}}};
use crate::{bootstrap, json::{self, Json}, sha256, sys};

use crate::bootstrap::runtime_abi_manifest as source_manifest;

pub const RUNTIME_BUILD_RECEIPT_SCHEMA: &str = "cinch-runtime-build@1";
// The semantic ABI remains the shared fourteen-source pin. This private guard
// additionally fixes Cargo/module wiring and every compiled runtime input.
const AUDITED_BUILD_INPUTS: &str = "0da833201ba081c893d06a606c02df5fbf4d86eeaf759b94a5c3723628b0b728";
const RECIPE: &str = "cinch-native-runtime-controlled-release@1";

#[derive(Clone, Debug)]
pub struct RuntimeBuildReceipt { document: Json }
impl RuntimeBuildReceipt {
    pub fn from_json(document: &Json) -> Result<Self, String> {
        if document.get_str("schema") != Some(RUNTIME_BUILD_RECEIPT_SCHEMA)
            || document.get_str("recipe") != Some(RECIPE) {
            return Err("unsupported native runtime build record".into());
        }
        for field in ["implementation_sha256", "source_sha256", "build_inputs_sha256", "archive_sha256"] {
            if !sys::is_hex_len(document.get_str(field).unwrap_or(""), 64) {
                return Err(format!("runtime build record has no exact {field}"));
            }
        }
        let profile = document.get("profile").ok_or("runtime build record has no selected profile")?;
        selected_profile(profile)?;
        let host = document.get("host").ok_or("runtime build record has no actual production host")?;
        if host.get_str("machine").is_none() || host.get_str("system").is_none() {
            return Err("runtime build record has malformed actual production host".into());
        }
        for field in ["inputs", "toolchain", "environment", "target_cfg"] {
            if document.get(field).and_then(Json::as_object).is_none() {
                return Err(format!("runtime build record has no {field}"));
            }
        }
        if document.get("command").and_then(Json::as_array).is_none()
            || document.get_str("archive_path").is_none()
            || document.get_str("log_path").is_none() {
            return Err("runtime build record has no actual command/output paths".into());
        }
        validate_recipe(document)?;
        Ok(Self { document: document.clone() })
    }
    pub fn to_json(&self) -> Json { self.document.clone() }
    pub fn profile(&self) -> &Json { self.document.get("profile").expect("validated profile") }
    pub fn host(&self) -> &Json { self.document.get("host").expect("validated host") }
    pub fn runtime_abi(&self) -> u32 { self.profile().get_u64("runtime_abi").expect("validated ABI") as u32 }
    pub fn target(&self) -> &str { self.profile().get_str("target").expect("validated target") }
    pub fn target_cfg(&self, key: &str) -> Option<&str> {
        self.document.get("target_cfg")?.get_str(key)
    }
    pub fn implementation_sha256(&self) -> &str { self.document.get_str("implementation_sha256").expect("validated implementation") }
    pub fn source_sha256(&self) -> &str { self.document.get_str("source_sha256").expect("validated source") }
    pub fn archive_sha256(&self) -> &str { self.document.get_str("archive_sha256").expect("validated archive") }
    pub fn archive_path(&self) -> &Path { Path::new(self.document.get_str("archive_path").expect("validated archive path")) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeArtifactOrigin { FreshBuild, AuthenticatedProvider }

struct ArtifactInner { receipt: RuntimeBuildReceipt, origin: RuntimeArtifactOrigin }
/// A genuine production origin, not a physical span or a lifetime witness.
/// No public constructor accepts a record, hash, path or caller-supplied JSON.
#[derive(Clone)]
pub struct RuntimeArtifactAuthority { inner: Arc<ArtifactInner> }
impl RuntimeArtifactAuthority {
    pub fn receipt(&self) -> &RuntimeBuildReceipt { &self.inner.receipt }
    pub fn origin(&self) -> RuntimeArtifactOrigin { self.inner.origin }
    /// Compare the already captured canonical compiler snapshot, not another
    /// filesystem read or a declaration's self-asserted source digest.
    pub fn matches_compiler_inputs(&self, compiler_sources: &BTreeMap<String, Vec<u8>>,
        abi: u32, host: &Json) -> bool {
        if self.receipt().runtime_abi() != abi || self.receipt().host() != host
            || self.physical_identity().is_none() { return false; }
        let prefix = format!("{}/runtime/", bootstrap::SEED_TREE);
        let source = bootstrap::source_hash_iter(compiler_sources.iter()
            .filter(|(name, _)| name.starts_with(&prefix))
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice())));
        source == self.receipt().source_sha256()
    }
    pub fn archive_path(&self) -> &Path { self.receipt().archive_path() }
    pub fn verify_unchanged(&self) -> Result<(), String> {
        if sha256::file_hash(self.archive_path()).map_err(|error| error.to_string())?
            != self.receipt().archive_sha256() {
            return Err("selected runtime archive changed after its genuine production/admission".into());
        }
        Ok(())
    }
    pub fn physical_identity(&self) -> Option<(u32, &str, &str, &str)> {
        let receipt = self.receipt();
        let hex = b"0123456789abcdef";
        let implementation = receipt.implementation_sha256().as_bytes();
        let audit_matches = implementation.len() == 64 && implementation.iter().enumerate().all(|(index, byte)| {
            let shift = if index % 2 == 0 { 4 } else { 0 };
            *byte == hex[((source_manifest::AUDITED_PHYSICAL_PIN[index / 2] >> shift) & 15) as usize]
        });
        if !audit_matches
            || receipt.document.get_str("build_inputs_sha256") != Some(AUDITED_BUILD_INPUTS)
            || receipt.target_cfg("target_pointer_width") != Some("64")
            || receipt.target_cfg("target_endian") != Some("little")
            || receipt.profile().get_bool("reclaim") != Some(true)
            || receipt.profile().get_bool("self_describing") != Some(true)
            || self.verify_unchanged().is_err() { return None; }
        Some((receipt.runtime_abi(), receipt.archive_sha256(), receipt.source_sha256(), receipt.target()))
    }
}

/// Called only inside the existing selected-provider private constructor after
/// its complete retained-identity, target, artifact and object admission.
pub(crate) fn validate_selected_provider_runtime(identity: &Json, configuration: &Json,
    archive: &Path) -> Result<Option<RuntimeArtifactAuthority>, String> {
    let Some(runtime) = identity.get("runtime") else { return Ok(None); };
    let Some(build) = runtime.get("build") else { return Ok(None); };
    let mut receipt = RuntimeBuildReceipt::from_json(build)?;
    if runtime.get_u64("runtime_abi") != Some(receipt.runtime_abi() as u64)
        || identity.get("host") != Some(receipt.host())
        || runtime.get_str("sha256") != Some(receipt.archive_sha256())
        || runtime.get_str("source_sha256") != Some(receipt.source_sha256())
        || configuration.get_str("target") != Some(receipt.target()) {
        return Err("actual runtime build differs from the authenticated selected producer epoch".into());
    }
    // The selected provider owns the actual location. An old build's pathname
    // is provenance only and must never redirect this admission.
    receipt.document.as_object_mut().expect("validated document").insert("archive_path".into(), path_json(archive));
    let authority = RuntimeArtifactAuthority { inner: Arc::new(ArtifactInner {
        receipt, origin: RuntimeArtifactOrigin::AuthenticatedProvider }) };
    authority.verify_unchanged()?;
    Ok(Some(authority))
}

fn path_json(path: &Path) -> Json { Json::Str(path.to_string_lossy().into_owned()) }
fn selected_profile(metadata: &Json) -> Result<Json, String> {
    let mut selected = BTreeMap::new();
    for key in ["runtime_abi", "target", "word_size", "endian", "reclaim", "self_describing"] {
        selected.insert(key.into(), metadata.get(key).cloned().ok_or_else(|| format!("actual runtime profile has no {key}"))?);
    }
    if selected["runtime_abi"].as_u64().filter(|abi| *abi <= u32::MAX as u64).is_none()
        || selected["target"].as_str().filter(|target| !target.is_empty()).is_none()
        || selected["word_size"].as_u64().is_none()
        || selected["endian"].as_str().is_none()
        || selected["reclaim"].as_bool().is_none()
        || selected["self_describing"].as_bool().is_none() {
        return Err("actual runtime profile has malformed canonical ABI fields".into());
    }
    Ok(Json::Object(selected))
}

fn validate_recipe(document: &Json) -> Result<(), String> {
    let command = document.get("command").and_then(Json::as_array).ok_or("runtime build has no command")?;
    let profile = document.get("profile").ok_or("runtime build has no profile")?;
    if command.len() != 11
        || command[1].as_str() != Some("build")
        || command[2].as_str() != Some("--locked")
        || command[3].as_str() != Some("--offline")
        || command[4].as_str() != Some("--release")
        || command[5].as_str() != Some("--manifest-path")
        || command[7].as_str() != Some("--target")
        || command[8].as_str() != profile.get_str("target")
        || command[9].as_str() != Some("--target-dir") {
        return Err("runtime build does not use the audited closed native recipe".into());
    }
    let environment = document.get("environment").and_then(Json::as_object).ok_or("runtime build has no environment")?;
    if environment.get("RUSTFLAGS").and_then(Json::as_str) != Some("")
        || environment.get("CARGO_ENCODED_RUSTFLAGS").and_then(Json::as_str) != Some("")
        || environment.keys().any(|key| !matches!(key.as_str(),
            "PATH" | "RUSTC" | "RUSTFLAGS" | "CARGO_ENCODED_RUSTFLAGS" | "CARGO_HOME" | "HOME" | "SDKROOT")) {
        return Err("runtime build has unknown semantic flags, wrappers or Cargo configuration".into());
    }
    Ok(())
}

fn output(command: &mut Command) -> Result<String, String> {
    let result = command.output().map_err(|error| error.to_string())?;
    if !result.status.success() { return Err(String::from_utf8_lossy(&result.stderr).into_owned()); }
    String::from_utf8(result.stdout).map_err(|error| error.to_string())
}

struct Scratch(PathBuf);
impl Drop for Scratch { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
fn scratch() -> Result<Scratch, String> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    loop {
        let path = std::env::temp_dir().join(format!("cinch-runtime-{}-{}", std::process::id(), SERIAL.fetch_add(1, Ordering::Relaxed)));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(Scratch(path)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
}

fn file_hashes(files: &BTreeMap<String, Vec<u8>>) -> Json {
    Json::Object(files.iter().map(|(name, bytes)| (name.clone(), Json::Str(sha256::digest(bytes)))).collect())
}

/// Build the actual captured runtime once under a closed, native recipe. No
/// inherited wrapper, Cargo home/config, RUSTFLAGS or package build dependency
/// can silently change the semantic build domain. The profile is the actual
/// selected compiler metadata, not a reconstructed host layout.
pub fn build_native_runtime(_repo: &Path, runtime_sources: &BTreeMap<String, Vec<u8>>,
    actual_metadata: &Json, archive_output: &Path) -> Result<RuntimeArtifactAuthority, String> {
    let archive_output = sys::resolve_path(archive_output);
    let archive_output = archive_output.as_path();
    let profile = selected_profile(actual_metadata)?;
    let source_hash = bootstrap::source_hash(runtime_sources);
    let prefix = format!("{}/runtime/", bootstrap::SEED_TREE);
    let compiled_prefix = format!("{prefix}src/");
    let is_compiled = |name: &str| name.starts_with(&compiled_prefix)
        || matches!(name.strip_prefix(&prefix), Some("Cargo.toml" | "Cargo.lock" | "build.rs"));
    if !runtime_sources.keys().any(|name| is_compiled(name))
        || runtime_sources.keys().any(|name| !name.starts_with(&prefix)) {
        return Err("actual runtime production requires its complete canonical source snapshot".into());
    }
    let build_inputs = bootstrap::source_hash_iter(runtime_sources.iter()
        .filter(|(name, _)| is_compiled(name)).map(|(name, bytes)| (name.as_str(), bytes.as_slice())));
    let mut implementation = sha256::Sha256::new();
    source_manifest::feed(profile.get_u64("runtime_abi").expect("validated ABI") as u32,
        |source| runtime_sources.get(&format!("{}/{}", bootstrap::SEED_TREE,
            source.relative_path.strip_prefix("seed/").expect("canonical runtime path")))
            .ok_or_else(|| format!("actual runtime snapshot omits {}", source.relative_path)),
        |bytes| implementation.update(bytes))?;
    let implementation = implementation.hexdigest();
    let rustc_command = sys::which("rustc").ok_or("actual runtime production has no rustc")?;
    let sysroot = PathBuf::from(output(Command::new(&rustc_command).args(["--print", "sysroot"]))?.trim());
    let rustc = sysroot.join("bin/rustc");
    let cargo = sysroot.join("bin/cargo");
    if !sys::is_executable(&rustc) || !sys::is_executable(&cargo) {
        return Err("runtime producer requires the actual selected toolchain binaries, not a wrapper".into());
    }
    let rustc_version = output(Command::new(&rustc).arg("-vV"))?;
    let cargo_version = output(Command::new(&cargo).arg("-vV"))?;
    let target = profile.get_str("target").expect("validated target");
    if rustc_version.lines().find_map(|line| line.strip_prefix("host: ")) != Some(target) {
        return Err("physical runtime producer does not support a foreign toolchain/profile".into());
    }
    let mut environment = BTreeMap::new();
    environment.insert("PATH".to_owned(), format!("{}:/usr/bin:/bin", sysroot.join("bin").display()));
    environment.insert("RUSTC".to_owned(), rustc.to_string_lossy().into_owned());
    environment.insert("RUSTFLAGS".to_owned(), String::new());
    environment.insert("CARGO_ENCODED_RUSTFLAGS".to_owned(), String::new());
    if cfg!(target_os = "macos") {
        let sdk = output(Command::new("/usr/bin/xcrun").args(["--sdk", "macosx", "--show-sdk-path"])
            .env_clear().env("PATH", "/usr/bin:/bin"))?;
        let sdk = sdk.trim();
        if std::env::var("SDKROOT").ok().is_some_and(|selected| selected != sdk) {
            return Err("runtime producer cannot authorize an arbitrary selected SDK".into());
        }
        environment.insert("SDKROOT".into(), sdk.into());
    }
    let cfg_text = output(Command::new(&rustc).env_clear().envs(&environment)
        .args(["--print", "cfg", "--target", target, "-Copt-level=3",
            "-Cdebug-assertions=off", "-Coverflow-checks=off"]))?;
    let mut cfg = BTreeMap::new();
    for line in cfg_text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            if key != "target_feature" {
                let value = Json::Str(value.trim_matches('"').to_owned());
                match cfg.entry(key.to_owned()) {
                    std::collections::btree_map::Entry::Vacant(entry) => { entry.insert(value); }
                    std::collections::btree_map::Entry::Occupied(mut entry) => {
                        match entry.get_mut() {
                            Json::Array(values) => values.push(value),
                            previous => { let first = std::mem::replace(previous, Json::Null);
                                *previous = Json::Array(vec![first, value]); }
                        }
                    }
                }
            }
        }
    }
    cfg.insert("target_features".into(), Json::Array(cfg_text.lines().filter_map(|line|
        line.strip_prefix("target_feature=\"").and_then(|value| value.strip_suffix('"')).map(|value| Json::Str(value.into()))).collect()));
    if cfg.get("target_pointer_width").and_then(Json::as_str).and_then(|bits| bits.parse::<u64>().ok())
        != profile.get_u64("word_size")
        || cfg.get("target_endian").and_then(Json::as_str) != profile.get_str("endian") {
        return Err("actual runtime compiler target does not implement the selected word/endian ABI".into());
    }
    let mut toolchain_files = BTreeMap::new();
    for path in [rustc.clone(), cargo.clone()] {
        toolchain_files.insert(path.to_string_lossy().into_owned(), Json::Str(sha256::file_hash(&path).map_err(|error| error.to_string())?));
    }
    for directory in [sysroot.join("lib"), sysroot.join("lib/rustlib").join(target).join("lib")] {
        for entry in fs::read_dir(&directory).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_file() { toolchain_files.insert(path.to_string_lossy().into_owned(),
                Json::Str(sha256::file_hash(&path).map_err(|error| error.to_string())?)); }
        }
    }
    let toolchain = json::obj([("rustc_version", Json::Str(rustc_version)), ("cargo_version", Json::Str(cargo_version)),
        ("sysroot", path_json(&sysroot)), ("files", Json::Object(toolchain_files))]);
    let input_identity = json::obj([("source", Json::Str(source_hash.clone())), ("profile", profile.clone()),
        ("toolchain", toolchain.clone()), ("environment", Json::Object(environment.iter().map(|(key,value)| (key.clone(),Json::Str(value.clone()))).collect()))]);
    let cache_key = sha256::digest(input_identity.to_canonical().as_bytes());
    static CACHE: LazyLock<Mutex<Option<(String, RuntimeArtifactAuthority)>>> = LazyLock::new(|| Mutex::new(None));
    let mut cache = CACHE.lock().map_err(|_| "runtime production cache poisoned")?;
    let parent = archive_output.parent().ok_or("runtime archive output has no parent")?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let log_path = parent.join("runtime-build.log");
    if let Some((key, previous)) = cache.as_ref() {
        if key == &cache_key && previous.verify_unchanged().is_ok() {
            if previous.archive_path() == archive_output { return Ok(previous.clone()); }
            fs::copy(previous.archive_path(), archive_output).map_err(|error| error.to_string())?;
            let old_log = Path::new(previous.receipt().document.get_str("log_path").expect("validated log"));
            fs::copy(old_log, &log_path).map_err(|error| error.to_string())?;
            let mut receipt = previous.receipt().clone();
            let document = receipt.document.as_object_mut().expect("validated record");
            document.insert("archive_path".into(), path_json(archive_output));
            document.insert("log_path".into(), path_json(&log_path));
            let authority = RuntimeArtifactAuthority { inner: Arc::new(ArtifactInner {
                receipt, origin: previous.origin() }) };
            *cache = Some((cache_key, authority.clone()));
            return Ok(authority);
        }
    }
    let scratch = scratch()?;
    let snapshot = scratch.0.join("runtime");
    for (name, bytes) in runtime_sources {
        let relative = name.strip_prefix(&prefix).ok_or("non-runtime input in runtime snapshot")?;
        if Path::new(relative).components().any(|part| !matches!(part, std::path::Component::Normal(_))) {
            return Err("runtime snapshot has a noncanonical path".into());
        }
        let path = snapshot.join(relative);
        fs::create_dir_all(path.parent().expect("snapshot child")).map_err(|error| error.to_string())?;
        fs::write(path, bytes).map_err(|error| error.to_string())?;
    }
    let cargo_home = scratch.0.join("cargo-home");
    fs::create_dir(&cargo_home).map_err(|error| error.to_string())?;
    environment.insert("CARGO_HOME".into(), cargo_home.to_string_lossy().into_owned());
    environment.insert("HOME".into(), scratch.0.to_string_lossy().into_owned());
    let target_dir = scratch.0.join("target");
    let command = vec![cargo.to_string_lossy().into_owned(), "build".into(), "--locked".into(), "--offline".into(),
        "--release".into(), "--manifest-path".into(), snapshot.join("Cargo.toml").to_string_lossy().into_owned(),
        "--target".into(), target.into(), "--target-dir".into(), target_dir.to_string_lossy().into_owned()];
    let log = fs::File::create(&log_path).map_err(|error| error.to_string())?;
    let status = Command::new(&cargo).args(&command[1..]).current_dir(&snapshot).env_clear().envs(&environment)
        .stdout(log.try_clone().map_err(|error| error.to_string())?).stderr(log)
        .status().map_err(|error| error.to_string())?;
    if !status.success() {
        let detail = fs::read_to_string(&log_path)
            .ok()
            .map(|text| {
                let lines: Vec<&str> = text.lines().collect();
                let start = lines.len().saturating_sub(40);
                format!("\n{}", lines[start..].join("\n"))
            })
            .unwrap_or_default();
        return Err(format!("actual native runtime build failed: {}; {}{}", status, log_path.display(), detail));
    }
    let produced = target_dir.join(target).join("release/libcinchruntime.a");
    let mut header = [0u8; 8];
    { use std::io::Read; fs::File::open(&produced).map_err(|error| error.to_string())?.read_exact(&mut header).map_err(|error| error.to_string())?; }
    if &header != b"!<arch>\n" { return Err("actual runtime output is not a self-contained regular archive".into()); }
    for (name, bytes) in runtime_sources {
        let relative = name.strip_prefix(&prefix).expect("validated runtime input");
        if fs::read(snapshot.join(relative)).map_err(|error| error.to_string())? != *bytes {
            return Err("runtime build modified a captured semantic/binding input".into());
        }
    }
    fs::copy(&produced, archive_output).map_err(|error| error.to_string())?;
    let archive_hash = sha256::file_hash(archive_output).map_err(|error| error.to_string())?;
    let receipt = RuntimeBuildReceipt::from_json(&json::obj([
        ("schema", Json::Str(RUNTIME_BUILD_RECEIPT_SCHEMA.into())), ("recipe", Json::Str(RECIPE.into())),
        ("host", sys::host_json()),
        ("implementation_sha256", Json::Str(implementation)), ("source_sha256", Json::Str(source_hash)),
        ("build_inputs_sha256", Json::Str(build_inputs)), ("inputs", file_hashes(runtime_sources)),
        ("profile", profile), ("target_cfg", Json::Object(cfg)), ("toolchain", toolchain),
        ("command", Json::Array(command.into_iter().map(Json::Str).collect())),
        ("environment", Json::Object(environment.into_iter().map(|(key,value)| (key,Json::Str(value))).collect())),
        ("archive_path", path_json(archive_output)), ("archive_sha256", Json::Str(archive_hash)),
        ("log_path", path_json(&log_path)),
    ]))?;
    let authority = RuntimeArtifactAuthority { inner: Arc::new(ArtifactInner {
        receipt, origin: RuntimeArtifactOrigin::FreshBuild }) };
    *cache = Some((cache_key, authority.clone()));
    Ok(authority)
}
