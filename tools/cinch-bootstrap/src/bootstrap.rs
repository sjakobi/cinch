//! Build explicit compiler stages without letting a later stage call the seed
//! (1:1 port of tooling/bootstrap.py).
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::bootstrap_interfaces::{interface_hash, read_contract, validate_contract, verify_dependencies};
use crate::bootstrap_objects;
use crate::build_slots;
use crate::json::{self, Json};
use crate::pack_interfaces::{self, PackedInterfaces};
use crate::pgo;
use crate::sha256;
use crate::shard_ir;
use crate::stdlib_closure;
use crate::sys::{self, flock_file, LOCK_EX, LOCK_NB, LOCK_SH};
use crate::toml;

#[path = "../../../seed/runtime/abi_source_manifest.rs"]
pub mod runtime_abi_manifest;

pub const TOOLKIT: &[&str] = &["text/lex", "text/scan", "text/parse", "text/json", "text/builder", "text/string-builder"];
pub const COMPILER_PRELUDE: &[&str] = &["data/array", "data/bytes/word", "text/fnv"];
pub const PROTOCOL: i64 = 4;
pub const RUNTIME_ABIS: &[i64] = &[5, 6, 7, 8, 9, 10];
pub const DEFAULT_STABLE_SHARDS: usize = 24;
pub const DEV_SHARDS: usize = 48;
const LEGACY_TERMINATION_PIN: &str = "7237ff5e06d7a302b7eae4e3134f988bcdb3df22";
pub const PGO_DEFAULT: bool = true;
pub const PGO_MISMATCH_WARN_THRESHOLD: u64 = 200;

pub const NATIVE_BUILD_SCRIPT: &str = "compiler/build.rs";
pub const NATIVE_GRAMMAR: &str = "tooling/tree-sitter-cinch";
pub const SEED_TREE: &str = "compiler";
pub const SEED_WORKING_TREE: &str = "seed";
/// Where the base library lives. A revision from before it moved here keeps
/// it at `<seed>/prelude`, and a pinned stage 0 or library provider can be one.
pub const BASE_LIBRARY_TREE: &str = "packages/stdlib";
pub const NATIVE_GRAMMAR_INPUTS: &[&str] = &["grammar.js", "tree-sitter.json", "src/scanner.c"];
pub const NATIVE_GRAMMAR_BINDINGS: &[&str] =
    &["Cargo.toml", "bindings/rust/build.rs", "bindings/rust/lib.rs"];
pub const PIN_KEYED: &[&str] = &["stage0", "seed-sources", "library-sources", "library-provider"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderInfo {
    pub runtime: PathBuf,
    pub object: PathBuf,
    pub configuration: Json,
    pub identity: Json,
    pub interface_package: PathBuf,
}

type RunHook = Arc<
    dyn Fn(&[String], &Path, &Path, bool, Option<&BTreeMap<String, String>>) -> Result<i32, String>
        + Send
        + Sync,
>;
type ProviderHook = Arc<dyn Fn() -> Result<ProviderInfo, String> + Send + Sync>;

#[derive(Clone)]
pub struct BootstrapContext {
    pub root: PathBuf,
    pub build: PathBuf,
    pub host: Json,
    pub library_artifact: Option<PathBuf>,
    pub jobs: usize,
    pub shards: usize,
    pub stable_shards: bool,
    pub pgo: bool,
    pub pgo_seed: bool,
    pub pgo_reuse: bool,
    pub shared_cache: Option<PathBuf>,
    pub seed_stage3: Option<PathBuf>,
    pub frozen_sources: Option<BTreeMap<String, Vec<u8>>>,
    pub link_shards: Arc<Mutex<LinkShardCache>>,
    // Optional hooks for unit testing
    pub run_hook: Option<RunHook>,
    pub provider_hook: Option<ProviderHook>,
    pub override_library_snapshot: Option<PathBuf>,
    pub override_library_lock: Option<Json>,
    pub override_seed_runtime: Option<PathBuf>,
    pub override_build_seed: Option<PathBuf>,
    pub override_seed_inputs: Option<Json>,
    pub override_seed_sources: Option<BTreeMap<String, Vec<u8>>>,
}

#[derive(Default)]
pub struct LinkShardCache {
    pub key: Option<(PathBuf, String, usize, bool)>,
    pub files: Vec<(PathBuf, String)>,
}

/// A preceding build of the same sources can supply specialization requests
/// even when a different seed means its generated IR may legitimately differ.
#[derive(Clone, Copy)]
pub enum PreviousStage<'a> {
    RootsOnly(&'a Path),
    Compare(&'a Path),
}

impl BootstrapContext {
    pub fn from_env() -> Self {
        let root = sys::find_repo_root();
        let build = match env::var("CINCH_BOOTSTRAP_BUILD") {
            Ok(val) if !val.is_empty() => sys::resolve_path(Path::new(&val)),
            _ => root.join("build/bootstrap"),
        };
        Self {
            root,
            build,
            host: sys::host_json(),
            library_artifact: None,
            jobs: 1,
            shards: 1,
            stable_shards: false,
            pgo: false,
            pgo_seed: false,
            pgo_reuse: false,
            shared_cache: None,
            seed_stage3: None,
            frozen_sources: None,
            link_shards: Arc::new(Mutex::new(LinkShardCache::default())),
            run_hook: None,
            provider_hook: None,
            override_library_snapshot: None,
            override_library_lock: None,
            override_seed_runtime: None,
            override_build_seed: None,
            override_seed_inputs: None,
            override_seed_sources: None,
        }
    }

    pub fn pgo_dir(&self) -> PathBuf {
        match &self.shared_cache {
            Some(cache) => cache.join("pgo"),
            None => self.build.join("pgo"),
        }
    }

    pub fn shard_cache_dir(&self) -> PathBuf {
        match &self.shared_cache {
            Some(cache) => cache.join("shard-cache"),
            None => self.build.join("shard-cache"),
        }
    }

    pub fn host_cache_key(&self) -> String {
        let system = self.host.get_str("system").unwrap_or("unknown");
        let machine = self.host.get_str("machine").unwrap_or("unknown");
        format!("{system}-{machine}")
    }

    pub fn git_root(&self) -> PathBuf {
        let marker = self.root.join(".jj/repo");
        if marker.is_file() {
            if let Ok(raw) = fs::read_to_string(&marker) {
                let target = PathBuf::from(raw.trim());
                let resolved = if target.is_absolute() {
                    sys::resolve_path(&target)
                } else {
                    sys::resolve_path(&self.root.join(".jj").join(target))
                };
                if let Some(p1) = resolved.parent() {
                    if let Some(p2) = p1.parent() {
                        return p2.to_path_buf();
                    }
                }
            }
        }
        self.root.clone()
    }

    pub fn native_source_archive(&self, revision: &str) -> Result<Vec<u8>, String> {
        if let Ok(supplied) = env::var("CINCH_SOURCE_ARCHIVES") {
            if !supplied.is_empty() {
                let archive = Path::new(&supplied).join(format!("{revision}.tar"));
                if !archive.is_file() {
                    return Err(format!(
                        "CINCH_SOURCE_ARCHIVES has no archive for the pinned revision: {}",
                        archive.display()
                    ));
                }
                return fs::read(&archive).map_err(|e| format!("read {}: {e}", archive.display()));
            }
        }
        let where_dir = self.git_root();
        let has_seed = Command::new("git")
            .args(["ls-tree", "--name-only", revision, "--", SEED_WORKING_TREE])
            .current_dir(&where_dir)
            .output()
            .map_err(|e| format!("git ls-tree: {e}"))?;
        if !has_seed.status.success() {
            return Err("git ls-tree failed".into());
        }
        let tree = if !String::from_utf8_lossy(&has_seed.stdout).trim().is_empty() {
            SEED_WORKING_TREE
        } else {
            SEED_TREE
        };
        let mut paths = vec![tree.to_string()];
        let has_base = Command::new("git")
            .args(["ls-tree", "--name-only", revision, "--", BASE_LIBRARY_TREE])
            .current_dir(&where_dir)
            .output()
            .map_err(|e| format!("git ls-tree base library: {e}"))?;
        if !has_base.status.success() {
            return Err("git ls-tree base library failed".into());
        }
        if !has_base.stdout.is_empty() {
            paths.push(BASE_LIBRARY_TREE.into());
        }
        let manifest = Command::new("git")
            .args(["show", &format!("{revision}:{tree}/Cargo.toml")])
            .current_dir(&where_dir).output()
            .map_err(|e| format!("git show native manifest: {e}"))?;
        if !manifest.status.success() { return Err("git show native manifest failed".into()); }
        if seed_uses_bootstrap_library(&manifest.stdout)? {
            paths.push("tools/cinch-bootstrap".into());
        }
        let build_script = Command::new("git")
            .args([
                "ls-tree",
                "--name-only",
                revision,
                "--",
                &format!("{tree}/build.rs"),
            ])
            .current_dir(&where_dir)
            .output()
            .map_err(|e| format!("git ls-tree build.rs: {e}"))?;
        if !build_script.status.success() {
            return Err("git ls-tree build.rs failed".into());
        }
        if !build_script.stdout.is_empty() {
            let manifest = format!("{NATIVE_GRAMMAR}/Cargo.toml");
            let has_binding = Command::new("git")
                .args(["ls-tree", "--name-only", revision, "--", &manifest])
                .current_dir(&where_dir)
                .output()
                .map_err(|e| format!("git ls-tree grammar: {e}"))?;
            for &part in NATIVE_GRAMMAR_INPUTS {
                paths.push(format!("{NATIVE_GRAMMAR}/{part}"));
            }
            if !has_binding.stdout.is_empty() {
                for &part in NATIVE_GRAMMAR_BINDINGS {
                    paths.push(format!("{NATIVE_GRAMMAR}/{part}"));
                }
            }
        }
        let out = Command::new("git")
            .arg("archive")
            .arg(revision)
            .args(&paths)
            .current_dir(&where_dir)
            .output()
            .map_err(|e| format!("git archive: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "git archive failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        Ok(out.stdout)
    }

    pub fn seed_sources(&self, directory: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
        if let Some(ref over) = self.override_seed_sources {
            return Ok(over.clone());
        }
        collect_seed_sources(directory)
    }

    pub fn run_cmd(
        &self,
        command: &[String],
        cwd: &Path,
        log: &Path,
        append: bool,
        env_extra: Option<&BTreeMap<String, String>>,
    ) -> Result<i32, String> {
        Ok(self.run_cmd_measured(command, cwd, log, append, env_extra)?.exit_code)
    }

    pub fn run_cmd_measured(
        &self,
        command: &[String],
        cwd: &Path,
        log: &Path,
        append: bool,
        env_extra: Option<&BTreeMap<String, String>>,
    ) -> Result<sys::ProcUsage, String> {
        if let Some(ref hook) = self.run_hook {
            let started = Instant::now();
            let code = hook(command, cwd, log, append, env_extra)?;
            return Ok(sys::ProcUsage {
                exit_code: code,
                wall_ms: started.elapsed().as_millis() as u64,
                ..Default::default()
            });
        }
        run_subprocess_measured(command, cwd, log, append, env_extra)
    }

    pub fn seed_inputs(&self) -> Result<Json, String> {
        if let Some(ref over) = self.override_seed_inputs {
            return Ok(over.clone());
        }
        let lock = read_json(&self.root.join("compiler/pins/stage0.lock.json"));
        if lock.get_i64("schema") != Some(1) {
            return Err("unsupported or missing compiler/pins/stage0.lock.json".into());
        }
        if lock.get("patch").is_some() || lock.get("patch_sha256").is_some() {
            return Err("stage-0 lock must identify an unmodified seed revision".into());
        }
        Ok(lock)
    }

    pub fn library_provider_lock(&self) -> Result<Json, String> {
        if let Some(ref over) = self.override_library_lock {
            return Ok(over.clone());
        }
        let lock = read_json(&self.root.join("compiler/pins/library-provider.lock.json"));
        if !matches!(lock, Json::Object(_)) {
            return Err("unsupported or missing library producer lock".into());
        }
        let schema_ok = lock.get_i64("schema") == Some(1);
        let abi = lock.get_i64("runtime_abi");
        let abi_ok = abi.map_or(false, |a| RUNTIME_ABIS.contains(&a));
        let rev_ok = lock
            .get_str("revision")
            .map_or(false, |r| sys::is_hex_len(r, 40));
        let src_ok = lock
            .get_str("source_sha256")
            .map_or(false, |s| sys::is_hex_len(s, 64));
        if !schema_ok || !abi_ok || !rev_ok || !src_ok {
            return Err("unsupported or missing library producer lock".into());
        }
        let source_abi = self.root.join("compiler/cinch/runtime-abi.cinch");
        let expected_abi_src = runtime_abi_source(abi.unwrap())?;
        if !source_abi.is_file() || fs::read(&source_abi).ok().as_deref() != Some(&expected_abi_src)
        {
            return Err(
                "library producer runtime ABI differs from the compiler's target ABI".into(),
            );
        }
        Ok(lock)
    }

    pub fn prebuilt_compiler(
        &self,
        revision: &str,
        source_sha256: Option<&str>,
    ) -> Result<Option<PathBuf>, String> {
        let supplied = env::var("CINCH_PREBUILT_COMPILERS").unwrap_or_default();
        if supplied.is_empty() {
            return Ok(None);
        }
        let root = PathBuf::from(supplied);
        let mut candidates = Vec::new();
        if let Some(sha) = source_sha256 {
            candidates.push(root.join(sha).join("cinch"));
        }
        candidates.push(root.join(revision).join("cinch"));
        for product in &candidates {
            if sys::is_executable(product) {
                return Ok(Some(product.clone()));
            }
        }
        Err(format!(
            "CINCH_PREBUILT_COMPILERS has no executable for the pinned compiler: {}",
            candidates[0].display()
        ))
    }

    pub fn build_seed(&self) -> Result<PathBuf, String> {
        if let Some(ref over) = self.override_build_seed {
            return Ok(over.clone());
        }
        let lock = self.seed_inputs()?;
        let inputs = json::obj([
            ("protocol", Json::Int(PROTOCOL as i128)),
            ("host", self.host.clone()),
            ("seed", lock.clone()),
        ]);
        let directory = self.build.join("stage0");
        let snapshot_id = sha256::digest(lock.to_python_default().as_bytes());
        let snapshot = self.build.join("seed-sources").join(&snapshot_id);
        if !snapshot.exists() {
            let rev = lock.get_str("revision").ok_or("seed lock missing revision")?;
            let archive = self.native_source_archive(rev)?;
            let temporary = snapshot.with_file_name(format!("{snapshot_id}.preparing"));
            if temporary.exists() {
                let _ = fs::remove_dir_all(&temporary);
            }
            fs::create_dir_all(&temporary)
                .map_err(|e| format!("create {}: {e}", temporary.display()))?;
            crate::tar::extract_safe(&archive, &temporary)?;
            fs::rename(&temporary, &snapshot)
                .map_err(|e| format!("rename {} -> {}: {e}", temporary.display(), snapshot.display()))?;
        }
        let expected_sha = lock.get_str("source_sha256").unwrap_or("");
        if source_hash(&self.seed_sources(&snapshot)?) != expected_sha {
            return Err("the seed source snapshot differs from the pinned source hash".into());
        }
        if cached(&directory, &inputs) {
            println!("stage0: verified cached seed");
            return Ok(directory.join("cinch"));
        }
        fs::create_dir_all(&directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
        let target = self.build.join("cargo").join(&snapshot_id);
        let log = directory.join("build.log");
        let rev = lock.get_str("revision").unwrap_or("");
        let stage_started = Instant::now();
        let mut steps = Vec::new();
        let (code, product) = match self.prebuilt_compiler(rev, Some(expected_sha))? {
            Some(p) => {
                fs::write(&log, format!("prebuilt pinned compiler: {}\n", p.display()))
                    .map_err(|e| format!("write {}: {e}", log.display()))?;
                (0, p)
            }
            None => {
                let cmd = vec![
                    "cargo".into(),
                    "build".into(),
                    "--locked".into(),
                    "--release".into(),
                    "--bin".into(),
                    "cinch".into(),
                    "--target-dir".into(),
                    target.to_string_lossy().into_owned(),
                ];
                let usage = self.run_cmd_measured(&cmd, &seed_source_root(&snapshot), &log, false, None)?;
                steps.push(StepTelemetry::from_usage("cargo_build_seed", &cmd[0], usage));
                (usage.exit_code, target.join("release/cinch"))
            }
        };
        if code == 0 && product.is_file() {
            sys::copy_preserving_meta(&product, &directory.join("cinch"))
                .map_err(|e| format!("copy seed binary: {e}"))?;
        } else {
            let _ = fs::remove_file(directory.join("cinch"));
        }
        let exe = record_build(&directory, &inputs, code, &log)?;
        self.emit_stage_telemetry(
            0,
            &directory,
            stage_started.elapsed().as_millis() as u64,
            &steps,
            false,
            2,
            &log,
        )?;
        Ok(exe)
    }

    pub fn build_seed_runtime(&self) -> Result<PathBuf, String> {
        let (archive, _) = self.build_seed_runtime_measured()?;
        Ok(archive)
    }

    fn build_seed_runtime_measured(&self) -> Result<(PathBuf, Option<StepTelemetry>), String> {
        if let Some(ref over) = self.override_seed_runtime {
            return Ok((over.clone(), None));
        }
        let lock = self.seed_inputs()?;
        let snapshot_id = sha256::digest(lock.to_python_default().as_bytes());
        let snapshot = self.build.join("seed-sources").join(snapshot_id);
        let expected_sha = lock.get_str("source_sha256").unwrap_or("");
        if source_hash(&self.seed_sources(&snapshot)?) != expected_sha {
            return Err("the seed runtime source differs from the pinned seed".into());
        }
        let seed_root = seed_source_root(&snapshot);
        let runtime = seed_root.join("runtime");
        let archive = runtime.join("target/release/libcinchruntime.a");
        let log = self.build.join("stage0/runtime-build.log");
        let cmd = vec![
            "cargo".into(),
            "build".into(),
            "--locked".into(),
            "--release".into(),
            "--manifest-path".into(),
            runtime.join("Cargo.toml").to_string_lossy().into_owned(),
            "--target-dir".into(),
            runtime.join("target").to_string_lossy().into_owned(),
        ];
        let usage = self.run_cmd_measured(&cmd, &seed_root, &log, false, None)?;
        if usage.exit_code != 0 || !archive.is_file() {
            return Err(format!(
                "the optimized seed runtime did not build: {}",
                log.display()
            ));
        }
        let archive_mtime = fs::metadata(&archive)
            .and_then(|m| m.modified())
            .map_err(|e| format!("stat {}: {e}", archive.display()))?;
        let mut sources = vec![runtime.join("Cargo.toml")];
        if let Ok(src_files) = sys::walk_files(&runtime.join("src")) {
            sources.extend(src_files);
        }
        for src in sources {
            if let Ok(m) = fs::metadata(&src).and_then(|m| m.modified()) {
                if m > archive_mtime {
                    return Err("the optimized seed runtime is older than its source".into());
                }
            }
        }
        Ok((archive, Some(StepTelemetry::from_usage("build_seed_runtime", &cmd[0], usage))))
    }

    pub fn build_pins(&self) -> Result<(), String> {
        self.hydrate_from_shared_cache()?;
        self.build_seed()?;
        self.build_seed_runtime()?;
        self.runtime_provider()?;
        self.publish_to_shared_cache()?;
        println!("bootstrap: pin-keyed artifacts built");
        Ok(())
    }

    pub fn hydrate(&self, source: &Path) -> Result<(), String> {
        if !source.is_dir() {
            return Err(format!("no prebuilt bootstrap tree at {}", source.display()));
        }
        let mut copied = Vec::new();
        for &name in PIN_KEYED {
            let origin = source.join(name);
            let target = self.build.join(name);
            if !origin.is_dir() {
                continue;
            }
            let children: Vec<PathBuf> = if name == "stage0" {
                vec![origin.clone()]
            } else {
                let mut dirs: Vec<PathBuf> = fs::read_dir(&origin)
                    .map_err(|e| format!("read {}: {e}", origin.display()))?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.is_dir())
                    .collect();
                dirs.sort();
                dirs
            };
            for child in children {
                let destination = if name == "stage0" {
                    target.clone()
                } else {
                    target.join(child.file_name().unwrap())
                };
                if destination.exists() {
                    continue;
                }
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("create {}: {e}", parent.display()))?;
                }
                let temporary = destination.with_file_name(format!(
                    "{}.{}.hydrating",
                    destination.file_name().unwrap().to_string_lossy(),
                    std::process::id()
                ));
                let _ = fs::remove_dir_all(&temporary);
                let copy_src = if name == "stage0" { &origin } else { &child };
                sys::copy_tree(copy_src, &temporary)
                    .map_err(|e| format!("hydrate copy {}: {e}", copy_src.display()))?;
                make_writable_tree(&temporary);
                fs::rename(&temporary, &destination).map_err(|e| {
                    format!(
                        "rename {} -> {}: {e}",
                        temporary.display(),
                        destination.display()
                    )
                })?;
                if let Ok(rel) = destination.strip_prefix(&self.build) {
                    copied.push(rel.to_string_lossy().into_owned());
                }
            }
        }
        if copied.is_empty() {
            println!("bootstrap: hydrated nothing (already present)");
        } else {
            println!("bootstrap: hydrated {}", copied.join(", "));
        }
        Ok(())
    }

    pub(crate) fn current_pin_keys(&self) -> (Option<(String, String)>, Option<(String, String)>) {
        let stage0_keys = self.seed_inputs().ok().map(|lock| {
            let snapshot_id = sha256::digest(lock.to_python_default().as_bytes());
            let inputs = json::obj([
                ("protocol", Json::Int(PROTOCOL as i128)),
                ("host", self.host.clone()),
                ("seed", lock),
            ]);
            let stage0_key = sha256::digest(inputs.to_canonical().as_bytes());
            (snapshot_id, stage0_key)
        });
        let provider_keys = self.library_provider_lock().ok().and_then(|lock| {
            let source_sha = lock.get_str("source_sha256")?.to_string();
            let roots_path = self.root.join("compiler/pins/library-object-roots.json");
            let roots = fs::read(&roots_path).ok()?;
            let entry_bytes = bootstrap_objects::provider_entry_for_roots(
                &self.root,
                &self.root.join("packages/stdlib/package.toml"),
                &roots,
            )
            .unwrap_or_else(|_| bootstrap_objects::ENTRY.to_vec());
            let inputs = json::obj([
                ("protocol", Json::Int(3)),
                ("host", self.host.clone()),
                ("producer", lock),
                ("roots_sha256", Json::Str(sha256::digest(&roots))),
                ("entry_sha256", Json::Str(sha256::digest(&entry_bytes))),
            ]);
            let dir_id = sha256::digest(inputs.to_canonical().as_bytes());
            Some((source_sha, dir_id))
        });
        (stage0_keys, provider_keys)
    }

    /// Advisory auto-hydration of current pin-keyed artifacts from the cross-lane shared cache.
    /// Every consumer still re-verifies hashes after hydration.
    pub fn hydrate_from_shared_cache(&self) -> Result<(), String> {
        let Some(ref cache) = self.shared_cache else {
            return Ok(());
        };
        let pins = cache.join("pins");
        if !pins.is_dir() {
            return Ok(());
        }
        let (stage0_keys, provider_keys) = self.current_pin_keys();
        let mut hydrated = Vec::new();
        let mut copy_if_missing = |src: PathBuf, dst: PathBuf, label: &str| {
            if !src.is_dir() || dst.exists() {
                return;
            }
            if let Some(parent) = dst.parent() {
                if fs::create_dir_all(parent).is_err() {
                    return;
                }
            }
            let tmp = dst.with_file_name(format!(
                "{}.{}.hydrating",
                dst.file_name().unwrap().to_string_lossy(),
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&tmp);
            if sys::copy_tree(&src, &tmp).is_ok() {
                make_writable_tree(&tmp);
                if fs::rename(&tmp, &dst).is_ok() {
                    hydrated.push(label.to_string());
                } else {
                    let _ = fs::remove_dir_all(&tmp);
                }
            } else {
                let _ = fs::remove_dir_all(&tmp);
            }
        };
        if let Some((snapshot_id, stage0_key)) = stage0_keys {
            copy_if_missing(
                pins.join("seed-sources").join(&snapshot_id),
                self.build.join("seed-sources").join(&snapshot_id),
                "seed-sources",
            );
            // Only hydrate stage0 if local stage0 is missing or stale for the current pin.
            let local_stage0 = self.build.join("stage0");
            let stage0_inputs = self.seed_inputs().ok().map(|lock| {
                json::obj([
                    ("protocol", Json::Int(PROTOCOL as i128)),
                    ("host", self.host.clone()),
                    ("seed", lock),
                ])
            });
            let local_valid = stage0_inputs
                .as_ref()
                .is_some_and(|inp| cached(&local_stage0, inp));
            if !local_valid && pins.join("stage0").join(&stage0_key).is_dir() {
                let _ = fs::remove_dir_all(&local_stage0);
                copy_if_missing(pins.join("stage0").join(&stage0_key), local_stage0, "stage0");
            }
        }
        if let Some((source_sha, dir_id)) = provider_keys {
            copy_if_missing(
                pins.join("library-sources").join(&source_sha),
                self.build.join("library-sources").join(&source_sha),
                "library-sources",
            );
            copy_if_missing(
                pins.join("library-provider").join(&dir_id),
                self.build.join("library-provider").join(&dir_id),
                "library-provider",
            );
        }
        if !hydrated.is_empty() {
            println!(
                "bootstrap: hydrated {} from shared cache ({})",
                hydrated.join(", "),
                cache.display()
            );
        }
        Ok(())
    }

    /// Atomically publish newly built pin-keyed artifacts into the cross-lane shared cache.
    pub fn publish_to_shared_cache(&self) -> Result<(), String> {
        let Some(ref cache) = self.shared_cache else {
            return Ok(());
        };
        let pins = cache.join("pins");
        let (stage0_keys, provider_keys) = self.current_pin_keys();
        let publish_tree = |src: PathBuf, dst: PathBuf| {
            if !src.is_dir() || dst.exists() {
                return;
            }
            if let Some(parent) = dst.parent() {
                if fs::create_dir_all(parent).is_err() {
                    return;
                }
            }
            let tmp = dst.with_file_name(format!(
                "{}.{}.publishing",
                dst.file_name().unwrap().to_string_lossy(),
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&tmp);
            if sys::copy_tree(&src, &tmp).is_ok() {
                if fs::rename(&tmp, &dst).is_err() {
                    let _ = fs::remove_dir_all(&tmp);
                }
            } else {
                let _ = fs::remove_dir_all(&tmp);
            }
        };
        if let Some((snapshot_id, stage0_key)) = stage0_keys {
            publish_tree(
                self.build.join("seed-sources").join(&snapshot_id),
                pins.join("seed-sources").join(&snapshot_id),
            );
            let local_stage0 = self.build.join("stage0");
            if let Ok(lock) = self.seed_inputs() {
                let inputs = json::obj([
                    ("protocol", Json::Int(PROTOCOL as i128)),
                    ("host", self.host.clone()),
                    ("seed", lock),
                ]);
                if cached(&local_stage0, &inputs) {
                    publish_tree(local_stage0, pins.join("stage0").join(&stage0_key));
                }
            }
        }
        if let Some((source_sha, dir_id)) = provider_keys {
            publish_tree(
                self.build.join("library-sources").join(&source_sha),
                pins.join("library-sources").join(&source_sha),
            );
            let local_provider = self.build.join("library-provider").join(&dir_id);
            if local_provider.join("provider.json").is_file() {
                publish_tree(local_provider, pins.join("library-provider").join(&dir_id));
            }
        }
        Ok(())
    }

    /// Publish a verified Stage 3 binary into `<shared_cache>/stage3-seed/<host>/`
    /// so parallel lanes can bootstrap directly from it via `--seed-stage3 auto`.
    pub fn publish_stage3_seed(&self, stage3_dir: &Path) -> Result<(), String> {
        let Some(ref cache) = self.shared_cache else {
            return Ok(());
        };
        let exe = stage3_dir.join("cinch");
        if !sys::is_executable(&exe) {
            return Ok(());
        }
        let target_dir = cache.join("stage3-seed").join(self.host_cache_key());
        fs::create_dir_all(&target_dir)
            .map_err(|e| format!("create {}: {e}", target_dir.display()))?;
        let pid = std::process::id();
        let tmp_exe = target_dir.join(format!("cinch.{pid}.publishing"));
        sys::copy_preserving_meta(&exe, &tmp_exe)
            .map_err(|e| format!("copy stage3 seed: {e}"))?;
        let dst_exe = target_dir.join("cinch");
        fs::rename(&tmp_exe, &dst_exe)
            .map_err(|e| format!("publish stage3 seed {}: {e}", dst_exe.display()))?;
        let stage_json = stage3_dir.join("stage.json");
        if stage_json.is_file() {
            let tmp_json = target_dir.join(format!("stage.json.{pid}.publishing"));
            if fs::copy(&stage_json, &tmp_json).is_ok() {
                let _ = fs::rename(&tmp_json, target_dir.join("stage.json"));
            }
        }
        println!("bootstrap: published N-1 stage3 seed to {}", dst_exe.display());
        Ok(())
    }

    /// Resolve `--seed-stage3 <PATH|auto>` to a concrete executable Stage 3 binary.
    pub fn resolve_seed_stage3(&self, spec: &str) -> Result<PathBuf, String> {
        if spec == "auto" {
            if let Some(ref cache) = self.shared_cache {
                let candidate = cache
                    .join("stage3-seed")
                    .join(self.host_cache_key())
                    .join("cinch");
                if sys::is_executable(&candidate) {
                    return Ok(candidate);
                }
            }
            let local = self.build.join("stage3/cinch");
            if sys::is_executable(&local) {
                return Ok(local);
            }
            return Err(
                "no cached N-1 Stage 3 seed found for this host; run a cold `tooling/bootstrap.sh check` once (e.g. on main), or pass `--seed-stage3 <path-to-stage3-cinch>`"
                    .into(),
            );
        }
        let raw = sys::resolve_path(Path::new(spec));
        if raw.is_dir() {
            for candidate in [raw.join("stage3/cinch"), raw.join("cinch")] {
                if sys::is_executable(&candidate) {
                    return Ok(candidate);
                }
            }
            return Err(format!(
                "--seed-stage3 directory has no stage3/cinch or cinch executable: {}",
                raw.display()
            ));
        }
        if sys::is_executable(&raw) {
            return Ok(raw);
        }
        Err(format!(
            "--seed-stage3 target is not an executable compiler: {}",
            raw.display()
        ))
    }

    pub fn collect_compiler_sources(
        &self, selected: Option<&crate::runtime_build::RuntimeArtifactAuthority>,
    ) -> Result<BTreeMap<String, Vec<u8>>, String> {
        self.collect_compiler_sources_for_target(selected, None)
    }

    pub fn collect_compiler_sources_for_target(
        &self,
        selected: Option<&crate::runtime_build::RuntimeArtifactAuthority>,
        target_triple: Option<&str>,
    ) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let lock = self.library_provider_lock()?;
        let abi = lock.get_i64("runtime_abi").ok_or("missing runtime_abi")?;
        let mut files = BTreeMap::new();
        let compiler_dir = self.root.join("compiler");
        for p in compiler_modules(&compiler_dir)? {
            let rel = p
                .strip_prefix(&compiler_dir)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .into_owned();
            let data = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
            files.insert(rel, data);
        }
        // Keep the logical version independent of the target and artifact
        // readers. Name resolution and type syntax need only this leaf.
        files.insert("cinch/runtime-abi.cinch".into(), runtime_abi_source(abi)?);
        // A genuine origin is not permission to bind a different root's native
        // inputs. Compare the one captured snapshot through the producer's
        // canonical framing; unavailable inputs leave logical collection intact.
        let selected = selected.filter(|artifact| self.seed_sources(&self.root).is_ok_and(
            |sources| artifact.matches_compiler_inputs(&sources, abi as u32, &self.host)));
        files.insert("cinch/runtime-artifact.cinch".into(),
            selected_runtime_artifact_source(&self.root, abi, selected)?);
        let host_cinch = match target_triple {
            Some(triple) => host_source_for_triple(triple)?,
            None => host_source(&self.host)?,
        };
        files.insert("cinch/host.cinch".into(), host_cinch);
        let base_mods = stdlib_closure::base_package_modules(&self.root)?;
        for &module in TOOLKIT.iter().chain(COMPILER_PRELUDE) {
            if base_mods.contains(module) {
                continue;
            }
            let p = self.root.join(format!("packages/stdlib/{module}.cinch"));
            let data = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
            files.insert(format!("{module}.cinch"), data);
        }
        let main_path = self.root.join("compiler/programs/Run.Pipeline.cinch");
        files.insert(
            "Main.cinch".into(),
            fs::read(&main_path).map_err(|e| format!("read {}: {e}", main_path.display()))?,
        );
        files = stdlib_closure::resolve_stdlib_closure(&self.root, &files)?;

        // The entry's module name is its file name (`Main.cinch` -> `Main`), so
        // the source carries no root header of its own.
        let main_bytes = files.get("Main.cinch").ok_or("missing Main.cinch")?;
        if main_bytes.is_empty() || count_subslice(main_bytes, b"\nmodule ") != 0 {
            return Err("the compiler entry must hold the root module's declarations directly".into());
        }

        let mut epoch_inputs = vec![source_hash(&files), lock.to_python_default()];
        if let Some(ref lib_art) = self.library_artifact {
            epoch_inputs.push(
                sha256::file_hash(lib_art)
                    .map_err(|e| format!("hash {}: {e}", lib_art.display()))?,
            );
        }
        let epoch = sha256::digest(epoch_inputs.join("\n").as_bytes());
        // Emit `compiler-epoch` in its own leaf module `cinch/epoch` rather than
        // injecting it into `cinch/host`, so editing any compiler file only
        // invalidates the 3 pipeline/query-cache modules that read `compiler-epoch`
        // instead of all ~147 modules that transitively import `cinch/host`.
        let epoch_cinch = format!(
            "export compiler-epoch\n\ncompiler-epoch: String\ncompiler-epoch = \"{epoch}\"\n"
        );
        files.insert("cinch/epoch.cinch".into(), epoch_cinch.into_bytes());
        Ok(files)
    }

    pub fn compiler_sources(
        &self, selected: Option<&crate::runtime_build::RuntimeArtifactAuthority>,
    ) -> Result<BTreeMap<String, Vec<u8>>, String> {
        if let Some(ref frozen) = self.frozen_sources {
            Ok(frozen.clone())
        } else {
            self.collect_compiler_sources(selected)
        }
    }

    pub fn runtime_provider(&self) -> Result<ProviderInfo, String> {
        if let Some(ref hook) = self.provider_hook {
            return hook();
        }
        if let Some(ref art) = self.library_artifact {
            bootstrap_objects::artifact_provider(self, art)
        } else {
            bootstrap_objects::provider(self)
        }
    }

    pub fn pgo_workload(&self, family: &str) -> Result<(PathBuf, String), String> {
        // Self-hosted training imports the selected provider's interfaces.
        // Its sources must come from the same revision, including on cold CI.
        // Seed training and checkout-built library artifacts use local sources.
        let mut migration = None;
        let root = if family == "cinch" && self.library_artifact.is_none() && self.provider_hook.is_none() {
            let pin = self.library_provider_lock()?;
            if pin.get_str("revision") == Some(LEGACY_TERMINATION_PIN) {
                migration = Some(self.build.join("pgo-workload"));
            }
            bootstrap_objects::provider_snapshot(self, &pin)?
        } else {
            self.root.clone()
        };
        let (data, workload) = pgo::training_sources(&root, migration.as_deref())?;
        // A shared cache must never send the trainer into another checkout.
        let manifest_id = sha256::digest(&data);
        let path = self
            .pgo_dir()
            .join("workload")
            .join(format!("toolkit-{manifest_id}.cinch"));
        if !path.is_file() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            fs::write(&path, &data).map_err(|e| format!("write {}: {e}", path.display()))?;
        }
        Ok((path, workload))
    }

    pub fn pgo_profile(
        &self,
        family: &str,
        source: &str,
        ir: Option<&Path>,
    ) -> Result<Option<Json>, String> {
        let (_, workload) = self.pgo_workload(family)?;
        let (_, version) = pgo::profdata_tool()?;
        let exact = pgo::load(&self.pgo_dir(), source, family, &workload, &version);
        if let Some(prof) = exact {
            if !self.pgo_reuse {
                if let Some(ir_path) = ir {
                    let ir_hash = sha256::file_hash(ir_path)
                        .map_err(|e| format!("hash {}: {e}", ir_path.display()))?;
                    if prof.get_str("ir_sha256") != Some(ir_hash.as_str()) {
                        return Ok(None);
                    }
                }
            }
            return Ok(Some(prof));
        }
        if self.pgo_reuse {
            if let Some(reused) = pgo::load_latest(&self.pgo_dir(), family, &workload, &version) {
                return Ok(Some(reused));
            }
        }
        Ok(None)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pgo_train(
        &self,
        family: &str,
        source: &str,
        ir: &Path,
        trainer: &Path,
        directory: &Path,
        log: &Path,
        instrumented_seconds: Option<f64>,
        package: &Path,
    ) -> Result<Json, String> {
        let (profile, _) = self.pgo_train_measured(
            family,
            source,
            ir,
            trainer,
            directory,
            log,
            instrumented_seconds,
            package,
        )?;
        Ok(profile)
    }

    #[allow(clippy::too_many_arguments)]
    fn pgo_train_measured(
        &self,
        family: &str,
        source: &str,
        ir: &Path,
        trainer: &Path,
        directory: &Path,
        log: &Path,
        instrumented_seconds: Option<f64>,
        package: &Path,
    ) -> Result<(Json, StepTelemetry), String> {
        let (workload, workload_sha) = self.pgo_workload(family)?;
        let (_, version) = pgo::profdata_tool()?;
        let work = directory.join("pgo");
        let env_map = environment()?;
        let (profdata, seconds, usage) =
            pgo::train_measured(trainer, &workload, package, &work, &env_map, log)?;
        let ir_sha = sha256::file_hash(ir).map_err(|e| format!("hash {}: {e}", ir.display()))?;
        let dir_name = directory
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("stage");
        let profile = pgo::store(
            &self.pgo_dir(),
            source,
            family,
            &workload_sha,
            &ir_sha,
            &profdata,
            &format!("{dir_name}: instrumented link"),
            &version,
            instrumented_seconds,
            seconds,
        )?;
        let _ = fs::remove_dir_all(&work);
        println!(
            "{dir_name}: trained the {family} profile for {} ({} bytes) in {seconds:.1} s",
            &source[..source.len().min(12)],
            profile.get_u64("profdata_bytes").unwrap_or(0)
        );
        let step = StepTelemetry::from_usage(
            "pgo_train",
            &trainer.to_string_lossy(),
            usage,
        );
        Ok((profile, step))
    }

    pub fn shard_ir_wrapper(&self) -> PathBuf {
        if let Ok(explicit) = env::var("CINCH_SHARD_IR_BIN") {
            if !explicit.is_empty() {
                return sys::resolve_path(Path::new(&explicit));
            }
        }
        if let Some(bin) = sys::find_sibling_bin("cinch-shard-ir") {
            return sys::resolve_path(&bin);
        }
        sys::resolve_path(&self.root.join("tooling/shard-ir.sh"))
    }

    pub fn stage_link_environment(
        &self,
        append: Option<&str>,
        record: Option<&Path>,
    ) -> BTreeMap<String, String> {
        if self.shards <= 1 && append.is_none() {
            return BTreeMap::new();
        }
        let wrapper = self.shard_ir_wrapper();
        let mut real = env::var("CINCH_CLANG")
            .ok()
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
        env_map.insert("CINCH_BOOTSTRAP_JOBS".into(), self.jobs.to_string());
        env_map.insert("CINCH_BOOTSTRAP_SHARDS".into(), self.shards.to_string());
        env_map.insert(
            "CINCH_SHARD_PARTITION".into(),
            if self.stable_shards {
                "stable".into()
            } else {
                "balanced".into()
            },
        );
        if let Some(app) = append {
            env_map.insert("CINCH_CLANG_APPEND".into(), app.to_string());
        }
        if let Some(rec) = record {
            env_map.insert("CINCH_CLANG_RECORD".into(), rec.to_string_lossy().into_owned());
        }
        env_map
    }

    #[allow(clippy::too_many_arguments)]
    pub fn pgo_relink(
        &self,
        exe: &Path,
        ir: &Path,
        record: &Path,
        source: &str,
        directory: &Path,
        log: &Path,
        defined: &BTreeSet<String>,
    ) -> Result<Json, String> {
        let (profile, _) = self.pgo_relink_measured(exe, ir, record, source, directory, log, defined)?;
        Ok(profile)
    }

    #[allow(clippy::too_many_arguments)]
    fn pgo_relink_measured(
        &self,
        exe: &Path,
        ir: &Path,
        record: &Path,
        source: &str,
        directory: &Path,
        log: &Path,
        defined: &BTreeSet<String>,
    ) -> Result<(Json, Vec<StepTelemetry>), String> {
        let mut steps = Vec::new();
        if !ir.is_file() {
            return Err("the seed did not retain the link input the PGO relink needs".into());
        }
        let profile = match self.pgo_profile("seed", source, Some(ir))? {
            Some(p) => p,
            None => {
                let package = pgo_base_interfaces(directory, defined)?;
                let (prof, train_step) =
                    self.pgo_train_measured("seed", source, ir, exe, directory, log, None, &package)?;
                steps.push(train_step);
                prof
            }
        };
        let dir_name = directory
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("stage");
        let prof_sha = profile.get_str("profdata_sha256").unwrap_or("");
        println!(
            "{dir_name}: relinking with profile {}",
            &prof_sha[..prof_sha.len().min(12)]
        );
        let (argv, cwd) = pgo::recorded_link(record)?;
        let wrapper = self.shard_ir_wrapper();
        let use_fl = sys::shlex_join(&pgo::use_flags(&profile, &self.pgo_dir()));
        let link_env = self.stage_link_environment(Some(&use_fl), None);
        let mut cmd = vec![wrapper.to_string_lossy().into_owned()];
        cmd.extend(argv);
        cmd.push("-o".into());
        cmd.push(exe.to_string_lossy().into_owned());
        let relink_usage = self.run_cmd_measured(&cmd, &cwd, log, true, Some(&link_env))?;
        steps.push(StepTelemetry::from_usage("pgo_relink", &cmd[0], relink_usage));
        if relink_usage.exit_code != 0 {
            return Err(format!(
                "the profile-use relink of {dir_name} failed (exit {}): {}",
                relink_usage.exit_code,
                log.display()
            ));
        }
        let startup_cmd = [exe.to_string_lossy().into_owned()];
        let startup_usage = self.run_cmd_measured(
            &startup_cmd,
            directory,
            log,
            true,
            None,
        )?;
        steps.push(StepTelemetry::from_usage("startup_check", &startup_cmd[0], startup_usage));
        if startup_usage.exit_code != 1 {
            return Err(format!(
                "the profile-use compiler of {dir_name} does not start (invoked without arguments it returned {}, not 1)",
                startup_usage.exit_code
            ));
        }
        Ok((profile, steps))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn compile_seed_stage(
        &self,
        builder: &Path,
        sources: &Path,
        compiler: &Path,
        runtime: &Path,
        log: &Path,
        flags: &[String],
        link_env: &BTreeMap<String, String>,
    ) -> Result<i32, String> {
        let (code, _) = self.compile_seed_stage_measured(
            builder, sources, compiler, runtime, log, flags, link_env,
        )?;
        Ok(code)
    }

    fn seed_supports_per_module(builder: &Path) -> bool {
        Command::new(builder)
            .arg("--help")
            .output()
            .ok()
            .map(|out| {
                let mut combined = out.stdout;
                combined.extend_from_slice(&out.stderr);
                String::from_utf8_lossy(&combined).contains("--per-module")
            })
            .unwrap_or(false)
    }

    // The pinned seed reads its prelude from disk. Checkout modules can use
    // intrinsics introduced after that seed was built.
    fn stage1_prelude(&self, vars: &BTreeMap<String, String>) -> Result<PathBuf, String> {
        for key in ["CINCH_BASE", "CINCH_STDLIB"] {
            if let Some(dir) = vars.get(key).map(PathBuf::from) {
                if dir.join("package.toml").is_file() {
                    return Ok(sys::resolve_path(&dir));
                }
            }
        }
        if self.override_build_seed.is_some() {
            return Ok(self.root.join(BASE_LIBRARY_TREE));
        }
        let lock = self.seed_inputs()?;
        let snapshot_id = sha256::digest(lock.to_python_default().as_bytes());
        let dir = base_library_root(&self.build.join("seed-sources").join(snapshot_id));
        if !dir.join("package.toml").is_file() {
            return Err(format!("missing pinned seed prelude in {}", dir.display()));
        }
        Ok(dir)
    }

    fn seed_env(&self, extra: Option<&BTreeMap<String, String>>) -> BTreeMap<String, String> {
        let mut map = extra.cloned().unwrap_or_else(|| environment().unwrap_or_default());
        let prelude_dir = self.root.join("packages/stdlib");
        if prelude_dir.join("package.toml").is_file() {
            map.entry("CINCH_BASE".into())
                .or_insert_with(|| prelude_dir.to_string_lossy().into_owned());
        }
        map
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_and_link_module_irs(
        &self,
        ir_modules_dir: &Path,
        module_lls: &[(String, PathBuf)],
        compiler: &Path,
        runtime: &Path,
        words: &[String],
        clang: &str,
        extra_flags: &[String],
        directory: &Path,
        log: &Path,
        steps: &mut Vec<StepTelemetry>,
        stem: &str,
    ) -> Result<i32, String> {
        let obj_dir = directory.join(format!("ir-objects-{stem}"));
        fs::create_dir_all(&obj_dir)
            .map_err(|e| format!("create {}: {e}", obj_dir.display()))?;
        let mut compile_lls = Vec::new();
        let mut compile_objs = Vec::new();
        for (mod_name, ll_path) in module_lls {
            let file_stem = shard_ir::module_file_stem(mod_name);
            let size = fs::metadata(ll_path).map(|m| m.len()).unwrap_or(0);
            let sub_count = size.div_ceil(crate::module_build::SHARD_BYTES).max(1) as usize;
            if sub_count == 1 {
                compile_lls.push(ll_path.clone());
                compile_objs.push(obj_dir.join(format!("{file_stem}.o")));
            } else {
                let sub_dir = ir_modules_dir.join(format!("{file_stem}.shards"));
                fs::create_dir_all(&sub_dir)
                    .map_err(|e| format!("create {}: {e}", sub_dir.display()))?;
                let tag = format!("s1{}", &sha256::digest(mod_name.as_bytes())[..10]);
                let shards = shard_ir::write_shards(
                    ll_path,
                    &sub_dir,
                    sub_count + 1,
                    &file_stem,
                    true,
                    Some(&tag),
                )?;
                for (i, shard) in shards.into_iter().enumerate() {
                    compile_lls.push(shard);
                    compile_objs.push(obj_dir.join(format!("{file_stem}.shard{i}.o")));
                }
            }
        }
        let env_map = environment()?;
        let mut cache = shard_ir::object_cache(clang, extra_flags)?;
        let (failure, shard_log, shard_usage) = shard_ir::compile_shards_measured(
            &compile_lls,
            &compile_objs,
            clang,
            2,
            self.jobs,
            directory,
            Some(&env_map),
            extra_flags,
            cache.as_mut(),
        )?;
        steps.push(StepTelemetry::from_usage(
            "clang_compile_modules",
            clang,
            shard_usage,
        ));
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log) {
            let _ = f.write_all(shard_log.as_bytes());
        }
        if failure != 0 {
            return Ok(failure);
        }
        let mut command = vec![clang.to_string()];
        for o in &compile_objs {
            command.push(o.to_string_lossy().into_owned());
        }
        command.push(runtime.to_string_lossy().into_owned());
        command.push("-o".into());
        command.push(compiler.to_string_lossy().into_owned());
        command.extend(words.iter().cloned());
        command.extend(extra_flags.iter().cloned());
        if self.host.get_str("system") == Some("Linux") {
            command.extend(["-ldl".into(), "-lpthread".into(), "-lm".into()]);
        }
        let rt_lock_dir = runtime
            .parent()
            .and_then(|p| p.parent())
            .unwrap_or_else(|| Path::new("."));
        let rt_lock_path = rt_lock_dir.join(".cinch-runtime.lock");
        let rt_lock = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&rt_lock_path)
            .map_err(|e| format!("open {}: {e}", rt_lock_path.display()))?;
        flock_file(&rt_lock, LOCK_SH).map_err(|e| format!("flock {}: {e}", rt_lock_path.display()))?;
        let link_usage = self.run_cmd_measured(&command, directory, log, true, None)?;
        steps.push(StepTelemetry::from_usage("clang_link", &command[0], link_usage));
        Ok(link_usage.exit_code)
    }

    #[allow(clippy::too_many_arguments)]
    fn compile_seed_stage_measured(
        &self,
        builder: &Path,
        sources: &Path,
        compiler: &Path,
        runtime: &Path,
        log: &Path,
        flags: &[String],
        link_env: &BTreeMap<String, String>,
    ) -> Result<(i32, Vec<StepTelemetry>), String> {
        let mut steps = Vec::new();
        let stage_dir = compiler.parent().unwrap_or(sources);
        let seed_env_map = self.seed_env(if link_env.is_empty() { None } else { Some(link_env) });
        if !flags.is_empty() {
            let mut cmd = vec![
                builder.to_string_lossy().into_owned(),
                "build".into(),
                sources.join("Main.cinch").to_string_lossy().into_owned(),
                "-o".into(),
                compiler.to_string_lossy().into_owned(),
                "--opt-level".into(),
                "2".into(),
            ];
            cmd.extend(flags.iter().cloned());
            let usage = self.run_cmd_measured(&cmd, sources, log, false, Some(&seed_env_map))?;
            steps.push(StepTelemetry::from_usage("seed_build", &cmd[0], usage));
            return Ok((usage.exit_code, steps));
        }

        let ir_modules_dir = stage_dir.join("ir-modules");
        if ir_modules_dir.exists() {
            let _ = fs::remove_dir_all(&ir_modules_dir);
        }
        fs::create_dir_all(&ir_modules_dir)
            .map_err(|e| format!("create {}: {e}", ir_modules_dir.display()))?;

        let module_lls: Vec<(String, PathBuf)> = if Self::seed_supports_per_module(builder) {
            let emit_cmd = vec![
                builder.to_string_lossy().into_owned(),
                "emit-ir".into(),
                "--per-module".into(),
                sources.join("Main.cinch").to_string_lossy().into_owned(),
                "-o".into(),
                ir_modules_dir.to_string_lossy().into_owned(),
            ];
            let emit_usage =
                self.run_cmd_measured(&emit_cmd, sources, log, false, Some(&seed_env_map))?;
            steps.push(StepTelemetry::from_usage(
                "emit_ir_per_module",
                &emit_cmd[0],
                emit_usage,
            ));
            if emit_usage.exit_code != 0 {
                return Ok((emit_usage.exit_code, steps));
            }
            let index = read_json(&ir_modules_dir.join("modules.json"));
            let mut pairs = Vec::new();
            if let Some(arr) = index.get("modules").and_then(Json::as_array) {
                for item in arr {
                    if let (Some(name), Some(ir_file)) = (item.get_str("name"), item.get_str("ir"))
                    {
                        pairs.push((name.to_string(), ir_modules_dir.join(ir_file)));
                    }
                }
            }
            if pairs.is_empty() {
                return Err("stage0 emit-ir --per-module produced no module IR files".into());
            }
            pairs
        } else {
            let ir = compiler.with_extension("ll");
            let emit_cmd = vec![
                builder.to_string_lossy().into_owned(),
                "emit-ir".into(),
                sources.join("Main.cinch").to_string_lossy().into_owned(),
                "-o".into(),
                ir.to_string_lossy().into_owned(),
            ];
            let emit_usage =
                self.run_cmd_measured(&emit_cmd, sources, log, false, Some(&seed_env_map))?;
            steps.push(StepTelemetry::from_usage("emit_ir", &emit_cmd[0], emit_usage));
            if emit_usage.exit_code != 0 {
                return Ok((emit_usage.exit_code, steps));
            }
            let pairs = shard_ir::write_per_module(&ir, &ir_modules_dir, None)?;
            let mut entries = Vec::with_capacity(pairs.len());
            for (name, p) in &pairs {
                let sha = sha256::file_hash(p).map_err(|e| format!("hash {}: {e}", p.display()))?;
                entries.push(json::obj([
                    ("name", Json::Str(name.clone())),
                    (
                        "ir",
                        Json::Str(p.file_name().unwrap().to_string_lossy().into_owned()),
                    ),
                    ("sha256", Json::Str(sha)),
                ]));
            }
            write_json(
                &ir_modules_dir.join("modules.json"),
                &json::obj([
                    ("schema", Json::Int(1)),
                    ("modules", Json::Array(entries)),
                ]),
            )?;
            let _ = fs::remove_file(&ir);
            pairs
        };

        let manifest = read_json(&sources.join("build/Main.manifest.json"));
        let plan = manifest.get("link").and_then(|v| v.as_object());
        let valid_plan = match plan {
            Some(p) => {
                let words_ok = p
                    .get("words")
                    .and_then(|v| v.as_array())
                    .map_or(false, |arr| arr.iter().all(|w| w.as_str().is_some()));
                let native_empty = p
                    .get("native_objects")
                    .and_then(|v| v.as_array())
                    .map_or(false, |arr| arr.is_empty());
                let not_shared = p.get("shared").and_then(|v| v.as_bool()) == Some(false);
                words_ok && native_empty && not_shared
            }
            None => false,
        };
        if !valid_plan {
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log) {
                let _ = writeln!(f, "the seed emitted an unsupported compiler link plan");
            }
            return Ok((1, steps));
        }
        let words: Vec<String> = plan.unwrap()["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w.as_str().unwrap().to_string())
            .collect();
        let clang = env::var("CINCH_CLANG")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "clang".into());
        let extra_flags: Vec<String> = match link_env.get("CINCH_CLANG_APPEND") {
            Some(s) if !s.is_empty() => sys::shlex_split(s)?,
            _ => Vec::new(),
        };
        let code = self.compile_and_link_module_irs(
            &ir_modules_dir,
            &module_lls,
            compiler,
            runtime,
            &words,
            &clang,
            &extra_flags,
            stage_dir,
            log,
            &mut steps,
            "stage1",
        )?;
        Ok((code, steps))
    }

    pub fn build_stage(&self, stage: u32) -> Result<PathBuf, String> {
        self.hydrate_from_shared_cache()?;
        if let Some(ref seed_exe) = self.seed_stage3 {
            match stage {
                0 | 1 => {
                    return Err(
                        "--seed-stage3 skips stages 0 and 1; pass --stage 2 or --stage 3 (or omit --seed-stage3)"
                            .into(),
                    );
                }
                2 => {
                    let exe = self.build_next_stage(2, seed_exe)?;
                    self.publish_to_shared_cache()?;
                    return Ok(exe);
                }
                3 => {
                    let s2 = self.build_next_stage(2, seed_exe)?;
                    let exe = self.build_next_stage(3, &s2)?;
                    self.publish_to_shared_cache()?;
                    return Ok(exe);
                }
                _ => return Err(format!("unsupported stage: {stage}")),
            }
        }
        if stage == 0 {
            let exe = self.build_seed()?;
            self.publish_to_shared_cache()?;
            return Ok(exe);
        }
        let prev = self.build_stage(stage - 1)?;
        let exe = self.build_next_stage(stage, &prev)?;
        self.publish_to_shared_cache()?;
        Ok(exe)
    }

    // The pinned Rust compiler predates the new termination proofs. Give
    // only that compiler the conservative declarations it still needs.
    // Stage 1 must then check the original sources to build Stage 2.
    // Use this same view for receipts, compilation and the status command.
    fn stage_sources(
        &self,
        stage: u32,
        selected: Option<&crate::runtime_build::RuntimeArtifactAuthority>,
    ) -> Result<BTreeMap<String, Vec<u8>>, String> {
        let mut files = self.compiler_sources(selected)?;
        if stage == 1 && self.override_build_seed.is_none()
            && self.seed_inputs()?.get_str("revision") == Some(LEGACY_TERMINATION_PIN)
        {
            seed_declarations(&mut files, include_str!("stage0-7237ff5e.diverges"))?;
        }
        Ok(files)
    }

    pub fn build_next_stage(&self, stage: u32, builder: &Path) -> Result<PathBuf, String> {
        let candidate = self.runtime_provider()?;
        let selected = crate::base_artifact::selected_provider(self, &candidate.configuration, &candidate.identity)?;
        let files = self.stage_sources(stage, selected.runtime_artifact())?;
        if stage >= 2 {
            let n_minus_1 = self.seed_stage3.is_some();
            let seed_kind = if n_minus_1 && stage == 2 {
                Some("stage3-n-minus-1")
            } else {
                None
            };
            let previous_dir = self.build.join(format!("stage{}", stage - 1));
            let previous = match (stage, n_minus_1) {
                (3, true) => Some(PreviousStage::RootsOnly(&previous_dir)),
                (3, false) => Some(PreviousStage::Compare(&previous_dir)),
                _ => None,
            };
            return self.build_self_checked(
                builder,
                &files,
                &self.build.join(format!("stage{stage}")),
                stage - 1,
                None,
                None,
                2,
                true,
                Some(&selected),
                seed_kind,
                previous,
            );
        }
        let stage_started = Instant::now();
        let mut steps = Vec::new();
        let (runtime, rt_step) = self.build_seed_runtime_measured()?;
        if let Some(step) = rt_step {
            steps.push(step);
        }
        let src_sha = source_hash(&files);
        let mut input_map = BTreeMap::new();
        input_map.insert("protocol".into(), Json::Int(PROTOCOL as i128));
        input_map.insert("host".into(), self.host.clone());
        input_map.insert("source_sha256".into(), Json::Str(src_sha.clone()));
        input_map.insert("library_provider".into(), selected.identity().clone());
        input_map.insert("source_provider_configuration".into(), selected.configuration().clone());
        input_map.insert(
            "builder_sha256".into(),
            Json::Str(sha256::file_hash(builder).map_err(|e| format!("hash builder: {e}"))?),
        );
        input_map.insert("built_by_stage".into(), Json::Int((stage - 1) as i128));
        input_map.insert("frontend_mode".into(), Json::Str("per-module-objects".into()));
        let s_flags = seed_flags();
        input_map.insert(
            "seed_flags".into(),
            Json::Array(s_flags.iter().cloned().map(Json::Str).collect()),
        );
        input_map.insert("seed_runtime_profile".into(), Json::Str("release".into()));
        input_map.insert(
            "seed_runtime_sha256".into(),
            Json::Str(sha256::file_hash(&runtime).map_err(|e| format!("hash runtime: {e}"))?),
        );
        let prelude = self.stage1_prelude(&environment()?)?;
        if let Some(prelude_sha) = base_prelude_hash_dir(&prelude)? {
            input_map.insert("base_prelude_sha256".into(), Json::Str(prelude_sha));
        }
        let directory = self.build.join(format!("stage{stage}"));
        let compiler = directory.join("cinch");
        let guided = self.pgo && self.pgo_seed;
        if guided {
            if let Some(profile) = self.pgo_profile("seed", &src_sha, None)? {
                input_map.insert("pgo".into(), pgo_inputs(&profile));
            }
        }
        let inputs = Json::Object(input_map.clone());
        if cached(&directory, &inputs) {
            println!("stage{stage}: verified cached compiler");
            return Ok(compiler);
        }
        prepare_outputs(&directory)?;
        let log = directory.join("build.log");
        let sources = directory.join("sources");
        if sources.exists() {
            let _ = fs::remove_dir_all(&sources);
        }
        fs::create_dir_all(&sources).map_err(|e| format!("create {}: {e}", sources.display()))?;
        for (name, data) in &files {
            let dest = sources.join(name);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            fs::write(&dest, data)
                .map_err(|e| format!("write {name}: {e}"))?;
        }

        let mut link_env = BTreeMap::new();
        link_env.insert("CINCH_BASE".into(), prelude.to_string_lossy().into_owned());
        let existing_profile = if guided {
            self.pgo_profile("seed", &src_sha, None)?
        } else {
            None
        };
        if let Some(ref prof) = existing_profile {
            link_env.insert(
                "CINCH_CLANG_APPEND".into(),
                sys::shlex_join(&pgo::use_flags(prof, &self.pgo_dir())),
            );
        } else if guided {
            link_env.insert(
                "CINCH_CLANG_APPEND".into(),
                sys::shlex_join(&pgo::generate_flags(&directory.join("pgo/raw"))),
            );
        }
        let (mut code, compile_steps) = self.compile_seed_stage_measured(
            builder, &sources, &compiler, &runtime, &log, &s_flags, &link_env,
        )?;
        steps.extend(compile_steps);
        if code == 0 && guided && existing_profile.is_none() {
            let mut defined: BTreeSet<String> = files
                .keys()
                .filter_map(|n| n.strip_suffix(".cinch").map(str::to_string))
                .collect();
            defined.extend(pgo::workload_modules());
            let package = pgo_base_interfaces(&directory, &defined)?;
            let ir_index = directory.join("ir-modules/modules.json");
            let (profile, train_step) = self.pgo_train_measured(
                "seed",
                &src_sha,
                &ir_index,
                &compiler,
                &directory,
                &log,
                None,
                &package,
            )?;
            steps.push(train_step);
            let use_fl = pgo::use_flags(&profile, &self.pgo_dir());
            let index = read_json(&ir_index);
            let mut pairs = Vec::new();
            if let Some(arr) = index.get("modules").and_then(Json::as_array) {
                for item in arr {
                    if let (Some(name), Some(ir_file)) = (item.get_str("name"), item.get_str("ir"))
                    {
                        pairs.push((name.to_string(), directory.join("ir-modules").join(ir_file)));
                    }
                }
            }
            let manifest = read_json(&sources.join("build/Main.manifest.json"));
            let words: Vec<String> = manifest
                .get("link")
                .and_then(|l| l.get("words"))
                .and_then(Json::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(|w| w.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let clang = env::var("CINCH_CLANG")
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "clang".into());
            code = self.compile_and_link_module_irs(
                &directory.join("ir-modules"),
                &pairs,
                &compiler,
                &runtime,
                &words,
                &clang,
                &use_fl,
                &directory,
                &log,
                &mut steps,
                "stage1-pgo",
            )?;
            input_map.insert("pgo".into(), pgo_inputs(&profile));
        } else if let Some(ref prof) = existing_profile {
            input_map.insert("pgo".into(), pgo_inputs(prof));
        }
        let final_inputs = Json::Object(input_map);
        record_build(&directory, &final_inputs, code, &log)?;
        self.emit_stage_telemetry(
            stage,
            &directory,
            stage_started.elapsed().as_millis() as u64,
            &steps,
            guided,
            2,
            &log,
        )?;
        Ok(compiler)
    }

    pub fn link_directory(&self, ir: &Path, fingerprint: &str) -> Result<PathBuf, String> {
        let root = self.build.join("shards");
        fs::create_dir_all(&root).map_err(|e| format!("create {}: {e}", root.display()))?;
        let directory = root.join(&fingerprint[..16]);
        let shared = directory.join(ir.file_name().unwrap());
        if shared.is_file() && sha256::file_hash(&shared).ok().as_deref() == Some(fingerprint) {
            return Ok(shared);
        }
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p != directory {
                    let _ = fs::remove_dir_all(&p);
                }
            }
        }
        fs::create_dir_all(&directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
        fs::copy(ir, &shared)
            .map_err(|e| format!("copy {} -> {}: {e}", ir.display(), shared.display()))?;
        Ok(shared)
    }

    pub fn prepare_link_ir(&self, ir: &Path, jobs: usize) -> Result<(PathBuf, Vec<PathBuf>), String> {
        let fingerprint = sha256::file_hash(ir).map_err(|e| format!("hash {}: {e}", ir.display()))?;
        let shared = self.link_directory(ir, &fingerprint)?;
        if jobs == 1 {
            return Ok((shared.clone(), vec![shared]));
        }
        let key = (shared.clone(), fingerprint, jobs, self.stable_shards);
        {
            let cache = self.link_shards.lock().unwrap();
            if cache.key.as_ref() == Some(&key)
                && cache.files.iter().all(|(p, exp)| {
                    p.is_file() && sha256::file_hash(p).ok().as_deref() == Some(exp.as_str())
                })
            {
                let paths = cache.files.iter().map(|(p, _)| p.clone()).collect();
                return Ok((shared, paths));
            }
        }
        let promote = if jobs > 1 { Some("cinchsh") } else { None };
        let shards = shard_ir::write_shards(
            &shared,
            shared.parent().unwrap(),
            jobs,
            "compiler",
            self.stable_shards,
            promote,
        )?;
        let mut hashes = Vec::with_capacity(shards.len());
        for p in &shards {
            let h = sha256::file_hash(p).map_err(|e| format!("hash {}: {e}", p.display()))?;
            hashes.push((p.clone(), h));
        }
        let mut cache = self.link_shards.lock().unwrap();
        cache.key = Some(key);
        cache.files = hashes;
        Ok((shared, shards))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_self(
        &self,
        builder: &Path,
        files: &BTreeMap<String, Vec<u8>>,
        directory: &Path,
        built_by_stage: u32,
        source: Option<&Path>,
        pgo_enabled: Option<bool>,
        opt_level: i32,
        publish_interfaces: bool,
        selected: Option<&crate::base_artifact::AdmittedSelectedProvider>,
    ) -> Result<PathBuf, String> {
        self.build_self_checked(
            builder,
            files,
            directory,
            built_by_stage,
            source,
            pgo_enabled,
            opt_level,
            publish_interfaces,
            selected,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn build_self_checked(
        &self,
        builder: &Path,
        files: &BTreeMap<String, Vec<u8>>,
        directory: &Path,
        built_by_stage: u32,
        _source: Option<&Path>,
        pgo_enabled: Option<bool>,
        opt_level: i32,
        publish_interfaces: bool,
        selected: Option<&crate::base_artifact::AdmittedSelectedProvider>,
        seed_kind: Option<&str>,
        previous: Option<PreviousStage<'_>>,
    ) -> Result<PathBuf, String> {
        let fallback;
        let provider = match selected {
            Some(admitted) => admitted.provider(),
            None => {
                fallback = self.runtime_provider()?;
                &fallback
            }
        };
        let package = directory.join("base.cpk");
        let packed = fs::read(&provider.interface_package)
            .map_err(|e| format!("read {}: {e}", provider.interface_package.display()))?;
        let package_hash = sha256::digest(&packed);
        let expected_cpk = provider
            .identity
            .get("artifacts")
            .and_then(|a| a.get_str("library.cpk"));
        if expected_cpk != Some(package_hash.as_str()) {
            return Err("direct base interface package changed after admission".into());
        }
        let mut cfg_map = provider
            .configuration
            .as_object()
            .cloned()
            .unwrap_or_default();
        cfg_map.insert(
            "metadata".into(),
            Json::Str(sys::resolve_path(&package).to_string_lossy().into_owned()),
        );
        cfg_map.insert("metadata_sha256".into(), Json::Str(package_hash.clone()));
        cfg_map.insert(
            "runtime_archive".into(),
            Json::Str(provider.runtime.to_string_lossy().into_owned()),
        );
        let packed_configuration = Json::Object(cfg_map).to_canonical().into_bytes();
        let config_hash = sha256::digest(&packed_configuration);
        let runtime = &provider.runtime;
        let sources_sha = source_hash(files);

        let mut input_map = BTreeMap::new();
        input_map.insert("protocol".into(), Json::Int(PROTOCOL as i128));
        input_map.insert("host".into(), self.host.clone());
        input_map.insert("source_sha256".into(), Json::Str(sources_sha.clone()));
        input_map.insert(
            "builder_sha256".into(),
            Json::Str(sha256::file_hash(builder).map_err(|e| format!("hash builder: {e}"))?),
        );
        input_map.insert("built_by_stage".into(), Json::Int(built_by_stage as i128));
        if let Some(kind) = seed_kind {
            input_map.insert("seed_kind".into(), Json::Str(kind.into()));
        }
        input_map.insert("interface_set_sha256".into(), Json::Str(package_hash.clone()));
        input_map.insert(
            "frontend_mode".into(),
            Json::Str("per-module-objects".into()),
        );
        // A whole-stage hit bypasses the per-module root keys. Include
        // the pinned requests here too, invalidating receipts produced
        // before fresh and resumed passes used the same unit order.
        let root_pin = self.root.join("compiler/pins/module-object-roots.json");
        let roots_hash = if root_pin.is_file() {
            Json::Str(sha256::file_hash(&root_pin).map_err(|e| format!("hash module roots: {e}"))?)
        } else {
            Json::Null
        };
        input_map.insert("module_object_roots_sha256".into(), roots_hash);
        let import_scalars = opt_level > 0 && env::var("CINCH_SCALAR_IMPORTS").as_deref() == Ok("1");
        if import_scalars {
            input_map.insert("scalar_imports".into(), Json::Int(1));
        }
        input_map.insert(
            "interface_package_sha256".into(),
            Json::Str(package_hash.clone()),
        );
        input_map.insert(
            "packed_object_configuration_sha256".into(),
            Json::Str(config_hash.clone()),
        );
        input_map.insert(
            "interface_output".into(),
            Json::Str(if publish_interfaces {
                "checked-package".into()
            } else {
                "none".into()
            }),
        );
        input_map.insert("library_provider".into(), provider.identity.clone());
        input_map.insert("object_configuration_sha256".into(), Json::Str(config_hash));
        input_map.insert(
            "runtime_archive_sha256".into(),
            Json::Str(sha256::file_hash(runtime).map_err(|e| format!("hash runtime: {e}"))?),
        );
        if opt_level != 2 {
            input_map.insert("clang_opt_level".into(), Json::Int(opt_level as i128));
        }

        let guided = pgo_enabled.unwrap_or(self.pgo);
        if guided {
            if let Some(cached_profile) = self.pgo_profile("cinch", &sources_sha, None)? {
                input_map.insert("pgo".into(), pgo_inputs(&cached_profile));
            }
        }
        let inputs = Json::Object(input_map.clone());
        let dir_name = directory
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("stage");
        if cached(directory, &inputs) {
            println!("{dir_name}: verified cached compiler");
            return Ok(directory.join("cinch"));
        }

        let stage_started = Instant::now();
        let mut steps = Vec::new();
        prepare_outputs(directory)?;
        pack_interfaces::publish(&package, &packed)?;
        let packed_objects = directory.join("base-objects.json");
        fs::write(&packed_objects, &packed_configuration)
            .map_err(|e| format!("write {}: {e}", packed_objects.display()))?;
        let log = directory.join("build.log");
        let exe = directory.join("cinch");

        let clang = env::var("CINCH_CLANG")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                sys::which("clang")
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "clang".into())
            });
        let mut env_map = environment()?;
        let clang_path = sys::which(&clang).unwrap_or_else(|| PathBuf::from(&clang));
        if let Some(parent) = clang_path.parent() {
            if !parent.as_os_str().is_empty() {
                env_map.insert(
                    "PATH".into(),
                    format!(
                        "{}:{}",
                        parent.display(),
                        env_map.get("PATH").cloned().unwrap_or_default()
                    ),
                );
            }
        }
        let base = if import_scalars {
            crate::module_build::Base::with_scalar_imports(provider, directory, &clang)?
        } else {
            crate::module_build::Base::from_provider(provider, directory, &clang)?
        };
        let filtered_files: BTreeMap<String, Vec<u8>> = files
            .iter()
            .filter(|(rel, _)| {
                rel.strip_suffix(".cinch")
                    .map_or(true, |m| !base.rows.contains_key(m))
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let graph = crate::module_build::module_graph(filtered_files)?;
        let obj_cache_dir = env::var("CINCH_SHARD_CACHE")
            .ok()
            .filter(|s| !s.is_empty() && !matches!(s.to_ascii_lowercase().as_str(), "0" | "off" | "false" | "none"))
            .map(PathBuf::from)
            .or_else(|| self.shared_cache.as_ref().map(|c| c.join("shard-cache")))
            .unwrap_or_else(|| self.build.join("shard-cache"));
        let cache = std::sync::Arc::new(shard_ir::ObjectCache::new(obj_cache_dir, &clang)?);

        let (roots_from, compare_ir_with) = match previous {
            Some(PreviousStage::Compare(dir)) => (Some(dir), Some(dir)),
            Some(PreviousStage::RootsOnly(dir)) => (Some(dir), None),
            None => (None, None),
        };
        let (compare_modules, compare_main_ir) = if let Some(prev_dir) = compare_ir_with {
            let prev_manifest = prev_dir.join("modules.json");
            if prev_manifest.is_file() {
                let (main_sha, mod_map) = crate::module_build::read_modules_manifest(&prev_manifest)?;
                (Some(mod_map), Some(main_sha))
            } else {
                (None, None)
            }
        } else {
            (None, None)
        };

        let mut profile = if guided {
            self.pgo_profile("cinch", &sources_sha, None)?
        } else {
            None
        };
        if let Some(ref prof) = profile {
            let sha = prof.get_str("profdata_sha256").unwrap_or("");
            let reused = prof.get_str("source_sha256") != Some(sources_sha.as_str());
            if reused {
                println!(
                    "{dir_name}: linking with reused profile {} (pass --retrain-pgo to refresh)",
                    &sha[..sha.len().min(12)]
                );
            } else {
                println!("{dir_name}: linking with profile {}", &sha[..sha.len().min(12)]);
            }
        }

        let mut extra_roots = Vec::new();
        if let Some(prev_dir) = roots_from {
            let prev_roots = prev_dir.join("discovered-roots.json");
            if prev_roots.is_file() {
                extra_roots.push(prev_roots);
            }
        }

        let mut code = 0i32;
        if guided && profile.is_none() {
            let instrumented = directory.join("cinch.instrumented");
            let started = Instant::now();
            let gen_flags = pgo::generate_flags(&directory.join("pgo/raw"));
            let inst_opts = crate::module_build::PassOptions {
                jobs: self.jobs,
                opt: opt_level.max(0) as usize,
                keep: false,
                publish_interfaces: false,
                clang: clang.clone(),
                clang_flags: gen_flags,
                output_bin: Some(instrumented.clone()),
                prebuilt_stage: None,
                extra_roots: extra_roots.clone(),
                compare_modules: None,
                compare_main_ir: None,
                target_triple: None,
                skip_link: false,
                link_flags: Vec::new(),
            };
            match crate::module_build::run_pass(
                self,
                builder,
                directory,
                &env_map,
                &base,
                &graph,
                cache.clone(),
                self.shared_cache.as_deref(),
                &inst_opts,
            ) {
                Ok(inst_summary) => {
                    let builder_argv0 = builder.to_string_lossy().into_owned();
                    steps.push(StepTelemetry::from_usage(
                        "pgo_instrument_frontend",
                        &builder_argv0,
                        inst_summary.frontend_usage,
                    ));
                    steps.push(StepTelemetry::from_usage(
                        "pgo_instrument_clang",
                        &clang,
                        inst_summary.clang_usage,
                    ));
                    steps.push(StepTelemetry::from_usage(
                        "pgo_instrument_link",
                        &clang,
                        inst_summary.link_usage,
                    ));
                    let seconds = started.elapsed().as_secs_f64();
                    let ir_index = directory.join("modules.json");
                    let (prof, train_step) = self.pgo_train_measured(
                        "cinch",
                        &sources_sha,
                        &ir_index,
                        &instrumented,
                        directory,
                        &log,
                        Some(seconds),
                        &package,
                    )?;
                    steps.push(train_step);
                    profile = Some(prof);
                }
                Err(e) => {
                    let _ = fs::write(&log, format!("{e}\n"));
                    code = 1;
                }
            }
            let _ = fs::remove_file(&instrumented);
        }

        let mut pgo_mismatches = 0u64;
        if code == 0 {
            let use_fl = match &profile {
                Some(prof) => pgo::use_flags(prof, &self.pgo_dir()),
                None => Vec::new(),
            };
            let pass_opts = crate::module_build::PassOptions {
                jobs: self.jobs,
                opt: opt_level.max(0) as usize,
                keep: false,
                publish_interfaces,
                clang: clang.clone(),
                clang_flags: use_fl,
                output_bin: Some(exe.clone()),
                prebuilt_stage: None,
                extra_roots,
                compare_modules,
                compare_main_ir,
                target_triple: None,
                skip_link: false,
                link_flags: Vec::new(),
            };
            match crate::module_build::run_pass(
                self,
                builder,
                directory,
                &env_map,
                &base,
                &graph,
                cache,
                self.shared_cache.as_deref(),
                &pass_opts,
            ) {
                Ok(summary) => {
                    pgo_mismatches = summary.pgo_hash_mismatch_warnings;
                    println!(
                        "{dir_name}: {} modules compiled, {} reused ({} shared), {} objects compiled, {} reused in {:.1} s",
                        summary.compiled,
                        summary.reused,
                        summary.shared_reused,
                        summary.objects_compiled,
                        summary.objects_reused,
                        summary.seconds
                    );
                    let builder_argv0 = builder.to_string_lossy().into_owned();
                    steps.push(StepTelemetry::from_usage(
                        "module_frontend",
                        &builder_argv0,
                        summary.frontend_usage,
                    ));
                    steps.push(StepTelemetry::from_usage(
                        "module_clang",
                        &clang,
                        summary.clang_usage,
                    ));
                    steps.push(StepTelemetry::from_usage(
                        "clang_link",
                        &clang,
                        summary.link_usage,
                    ));
                }
                Err(e) => {
                    if e.contains("(detected before clang link)") {
                        return Err(e);
                    }
                    let _ = fs::write(&log, format!("{e}\n"));
                    code = 1;
                }
            }
        }

        if code == 0 && publish_interfaces {
            if let Some(prev_dir) = compare_ir_with {
                if !sha256::same_file_bytes(
                    &prev_dir.join("compiler.ll.cpk"),
                    &directory.join("compiler.ll.cpk"),
                )
                .map_err(|e| format!("compare compiler.ll.cpk: {e}"))?
                {
                    return Err(
                        "canonical stage-2/stage-3 interface packages differ (detected before clang link)"
                            .into(),
                    );
                }
            }
        }

        let mut report = format!("clang-exit: {code}\n");
        if code == 0 {
            if sys::is_executable(&exe) {
                let startup_cmd = [exe.to_string_lossy().into_owned()];
                let startup_usage =
                    self.run_cmd_measured(&startup_cmd, directory, &log, true, None)?;
                steps.push(StepTelemetry::from_usage(
                    "startup_check",
                    &startup_cmd[0],
                    startup_usage,
                ));
                let startup = startup_usage.exit_code;
                report.push_str(&format!("artifact-exit: {startup}\n"));
                code = if startup == 1 {
                    0
                } else if startup != 0 {
                    startup
                } else {
                    1
                };
            } else {
                if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&log) {
                    let _ = f.write_all(b"linker succeeded without a runnable compiler\n");
                }
                code = 1;
            }
        }
        fs::write(directory.join("link-report.txt"), &report)
            .map_err(|e| format!("write link-report.txt: {e}"))?;

        if let Some(ref prof) = profile {
            input_map.insert("pgo".into(), pgo_inputs(prof));
        }
        let built = record_build(directory, &Json::Object(input_map), code, &log)?;
        self.emit_stage_telemetry_inner(
            built_by_stage + 1,
            directory,
            stage_started.elapsed().as_millis() as u64,
            &steps,
            guided,
            opt_level,
            &log,
            pgo_mismatches,
        )?;
        Ok(built)
    }

    pub fn smoke(&self, stage: u32, compiler: &Path) -> Result<(), String> {
        let directory = self.build.join("smoke").join(format!("stage{stage}"));
        fs::create_dir_all(&directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
        let fib_src = fs::read_to_string(self.root.join("examples/compiler/fib.cinch"))
            .map_err(|e| format!("read fib.cinch: {e}"))?;
        let cases: [(&str, &str, Option<i32>); 3] = [
            ("fib", &fib_src, Some(0)),
            (
                "precedence",
                "main: Int\nmain = 2 + 3 * 4\n",
                Some(14),
            ),
            (
                "refusal",
                "main: Int\nmain = unknown-name\n",
                None,
            ),
        ];
        for (name, source_text, expected) in cases {
            let case = directory.join(name);
            fs::create_dir_all(&case).map_err(|e| format!("create {}: {e}", case.display()))?;
            let source = case.join("Main.cinch");
            fs::write(&source, source_text)
                .map_err(|e| format!("write {}: {e}", source.display()))?;
            let exe = case.join("program");
            for out_name in [
                "program",
                "program.ll",
                "program.ll.diagnostics",
                "report.txt",
            ] {
                let _ = fs::remove_file(case.join(out_name));
            }
            let command = if stage == 0 {
                vec![
                    compiler.to_string_lossy().into_owned(),
                    "build".into(),
                    source.to_string_lossy().into_owned(),
                    "-o".into(),
                    exe.to_string_lossy().into_owned(),
                ]
            } else {
                vec![
                    compiler.to_string_lossy().into_owned(),
                    source.to_string_lossy().into_owned(),
                    case.join("program.ll").to_string_lossy().into_owned(),
                    exe.to_string_lossy().into_owned(),
                    case.join("report.txt").to_string_lossy().into_owned(),
                ]
            };
            let compile_log = case.join("compile.log");
            let code = self.run_cmd(&command, &case, &compile_log, false, None)?;
            match expected {
                None => {
                    let diagnostics = case.join(if stage == 0 {
                        "compile.log"
                    } else {
                        "program.ll.diagnostics"
                    });
                    let expected_code = if stage == 0 { 1 } else { 4 };
                    let diag_ok = diagnostics.is_file()
                        && fs::read(&diagnostics)
                            .map(|b| String::from_utf8_lossy(&b).contains("unknown-name"))
                            .unwrap_or(false);
                    if code != expected_code || exe.exists() || !diag_ok {
                        return Err(format!(
                            "stage{stage} did not give a named refusal for the invalid smoke program\n{}",
                            failure_evidence(&[&compile_log, &diagnostics])
                        ));
                    }
                }
                Some(exp) => {
                    if code != 0 || !exe.is_file() {
                        return Err(format!(
                            "stage{stage} failed the {name} smoke compile (exit {code})\n{}",
                            failure_evidence(&[
                                &compile_log,
                                &case.join("program.ll.diagnostics"),
                                &case.join("report.txt"),
                            ])
                        ));
                    }
                    let run_log = case.join("run.log");
                    let answer = self.run_cmd(
                        &[exe.to_string_lossy().into_owned()],
                        &case,
                        &run_log,
                        false,
                        None,
                    )?;
                    if answer != exp {
                        return Err(format!(
                            "stage{stage} {name}: expected {exp}, got {answer}\n{}",
                            failure_evidence(&[&run_log])
                        ));
                    }
                }
            }
            println!("stage{stage}: {name} smoke passed");
        }
        Ok(())
    }

    pub fn require_compiler_interfaces(
        &self,
        directory: &Path,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Vec<(String, String, Json)>, String> {
        let expected: BTreeSet<String> = files
            .keys()
            .filter_map(|name| name.strip_suffix(".cinch").map(str::to_string))
            .collect();
        let runtime_abi = self
            .library_provider_lock()?
            .get_i64("runtime_abi")
            .ok_or("missing runtime_abi")?;
        let package = directory.join("compiler.ll.cpk");
        if !package.is_file() {
            return Err(format!(
                "missing actual compiler interface package: {}",
                package.display()
            ));
        }
        let checked_rows = |path: &Path| -> Result<Vec<(String, String, Json)>, String> {
            let bytes = fs::read(path).map_err(|e| format!("{e}"))?;
            let rows = PackedInterfaces::parse(&bytes)?.documents()?;
            let mut seen = BTreeSet::new();
            for (name, identity, doc) in &rows {
                validate_contract(doc, runtime_abi)?;
                if doc.get_str("module") != Some(name.as_str())
                    || interface_hash(doc)? != *identity
                    || !seen.insert(name.clone())
                {
                    return Err(format!("invalid packed interface identity: {name}"));
                }
            }
            Ok(rows)
        };
        let res = (|| -> Result<Vec<(String, String, Json)>, String> {
            let produced = checked_rows(&package)?;
            let mut contracts = BTreeMap::new();
            for (name, _, doc) in &produced {
                contracts.insert(name.clone(), doc.clone());
            }
            let got: BTreeSet<String> = contracts.keys().cloned().collect();
            if got != expected {
                let diff: Vec<String> = got.symmetric_difference(&expected).cloned().collect();
                return Err(format!("compiler interface modules differ: {diff:?}"));
            }
            for (name, doc) in &contracts {
                let exports = doc.get("exports").and_then(|v| v.as_object());
                let nonempty = exports.map_or(false, |e| {
                    ["values", "types", "signatures", "instances"]
                        .iter()
                        .any(|k| {
                            e.get(*k)
                                .and_then(|v| v.as_array())
                                .map_or(false, |a| !a.is_empty())
                        })
                });
                if !nonempty {
                    return Err(format!(
                        "compiler module has an empty checked export surface: {name}"
                    ));
                }
            }
            let mut base = BTreeMap::new();
            for (name, _, doc) in checked_rows(&directory.join("base.cpk"))? {
                base.insert(name, doc);
            }
            verify_dependencies(&contracts, &base)?;
            Ok(produced)
        })();
        res.map_err(|e| format!("invalid compiler interface dependency chain: {e}"))
    }

    pub fn check_interface_consumer(
        &self,
        directory: &Path,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<(), String> {
        let compiled = self.require_compiler_interfaces(directory, files)?;
        let case = directory.join("interface-consumer");
        fs::create_dir_all(&case).map_err(|e| format!("create {}: {e}", case.display()))?;
        let source = case.join("Main.cinch");
        let main_bytes = files.get("Main.cinch").ok_or("missing Main.cinch")?;
        fs::write(&source, main_bytes).map_err(|e| format!("write {}: {e}", source.display()))?;

        let base_bytes = fs::read(directory.join("base.cpk"))
            .map_err(|e| format!("read base.cpk: {e}"))?;
        let mut rows: BTreeMap<String, (String, String, Json)> = BTreeMap::new();
        for (name, id, doc) in PackedInterfaces::parse(&base_bytes)?.documents()? {
            rows.insert(name.clone(), (name, id, doc));
        }
        for (name, id, doc) in compiled {
            rows.insert(name.clone(), (name, id, doc));
        }
        rows.remove("Main");
        let sorted_rows: Vec<(String, String, Json)> = rows.into_values().collect();
        let manifest = case.join("interfaces.cpk");
        pack_interfaces::publish(&manifest, &pack_interfaces::pack(&sorted_rows, None)?)?;

        let output = case.join("entry");
        let diagnostics = case.join("entry.diagnostics");
        let _ = fs::remove_file(&diagnostics);
        let cmd = vec![
            directory.join("cinch").to_string_lossy().into_owned(),
            "--check-types".into(),
            "--interfaces".into(),
            manifest.to_string_lossy().into_owned(),
            source.to_string_lossy().into_owned(),
            output.to_string_lossy().into_owned(),
        ];
        let code = self.run_cmd(&cmd, &case, &case.join("check.log"), false, None)?;
        let empty_diag = diagnostics.is_file()
            && fs::metadata(&diagnostics).map(|m| m.len() == 0).unwrap_or(false);
        if code != 0 || !empty_diag {
            return Err(format!(
                "self-built compiler cannot consume its actual compiler interfaces: {}",
                diagnostics.display()
            ));
        }
        write_json(
            &case.join("checked.json"),
            &json::obj([
                ("status", Json::Str("passed".into())),
                (
                    "compiler_sha256",
                    Json::Str(
                        sha256::file_hash(&directory.join("cinch"))
                            .map_err(|e| format!("hash cinch: {e}"))?,
                    ),
                ),
                (
                    "manifest_sha256",
                    Json::Str(
                        sha256::file_hash(&manifest).map_err(|e| format!("hash manifest: {e}"))?,
                    ),
                ),
                (
                    "source_sha256",
                    Json::Str(
                        sha256::file_hash(&source).map_err(|e| format!("hash source: {e}"))?,
                    ),
                ),
            ]),
        )?;
        println!("bootstrap: self-built compiler checks its entry using emitted compiler interfaces");
        Ok(())
    }

    fn changed_source_directory(&self) -> PathBuf {
        self.build.join("changed-source/stage2")
    }

    pub fn check_changed_source(&self) -> Result<(), String> {
        let candidate = self.runtime_provider()?;
        let selected = crate::base_artifact::selected_provider(self, &candidate.configuration, &candidate.identity)?;
        let mut files = self.compiler_sources(selected.runtime_artifact())?;
        let marker = b"rung = \"bootstrap.check\"";
        let changed_marker = b"rung = \"bootstrap.check.changed-source\"";
        let name = "cinch/check.cinch";
        let check_bytes = files
            .get(name)
            .ok_or("update the changed-source probe for cinch/check's diagnostic label")?;
        if count_subslice(check_bytes, marker) != 1 {
            return Err(
                "update the changed-source probe for cinch/check's diagnostic label".into(),
            );
        }
        let updated = replace_once_bytes(check_bytes, marker, changed_marker);
        files.insert(name.into(), updated);
        let directory = self.changed_source_directory();
        let compiler = self.build_self(
            &self.build.join("stage2/cinch"),
            &files,
            &directory,
            2,
            None,
            Some(false),
            0,
            false,
            Some(&selected),
        )?;
        self.verify_changed_source_probe(&directory, &compiler, &files)
    }

    pub fn verify_changed_source_probe(
        &self,
        directory: &Path,
        compiler: &Path,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<(), String> {
        let case = directory.join("probe");
        fs::create_dir_all(&case).map_err(|e| format!("create {}: {e}", case.display()))?;
        let evidence = case.join("checked.json");
        let _ = fs::remove_file(&evidence);
        let source = case.join("Main.cinch");
        fs::write(&source, "main: Int\nmain = True\n")
            .map_err(|e| format!("write {}: {e}", source.display()))?;
        let exe = case.join("program");
        let ir = case.join("program.ll");
        let report = case.join("report.txt");
        let diagnostics = case.join("program.ll.diagnostics");
        for out in [&exe, &ir, &report, &diagnostics] {
            let _ = fs::remove_file(out);
        }
        let cmd = vec![
            compiler.to_string_lossy().into_owned(),
            source.to_string_lossy().into_owned(),
            ir.to_string_lossy().into_owned(),
            exe.to_string_lossy().into_owned(),
            report.to_string_lossy().into_owned(),
        ];
        let code = self.run_cmd(&cmd, &case, &case.join("compile.log"), false, None)?;
        let diag_text = fs::read(&diagnostics)
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        if code != 4
            || exe.exists()
            || !diagnostics.is_file()
            || !diag_text.contains("bootstrap.check.changed-source")
            || !diag_text.contains("type mismatch")
        {
            return Err(
                "the compiler built from changed sources did not show the changed diagnostic behavior"
                    .into(),
            );
        }
        write_json(
            &evidence,
            &json::obj([
                ("source_sha256", Json::Str(source_hash(files))),
                (
                    "compiler_sha256",
                    Json::Str(
                        sha256::file_hash(compiler).map_err(|e| format!("hash compiler: {e}"))?,
                    ),
                ),
                (
                    "diagnostics_sha256",
                    Json::Str(
                        sha256::file_hash(&diagnostics)
                            .map_err(|e| format!("hash diagnostics: {e}"))?,
                    ),
                ),
            ]),
        )?;
        println!("bootstrap: changed compiler source rebuilt and changed executable behavior");
        Ok(())
    }

    pub fn check_fixed_point(&self) -> Result<(), String> {
        self.hydrate_from_shared_cache()?;
        let second = self.build.join("stage2");
        let third = self.build.join("stage3");
        let candidate = self.runtime_provider()?;
        let selected = crate::base_artifact::selected_provider(
            self,
            &candidate.configuration,
            &candidate.identity,
        )?;
        let files = self.compiler_sources(selected.runtime_artifact())?;

        if let Some(ref seed_exe) = self.seed_stage3 {
            println!(
                "bootstrap: checking fixed point with N-1 self-hosted seed {}",
                seed_exe.display()
            );
            let mut stage2_exe = self.build_next_stage(2, seed_exe)?;
            self.smoke(2, &stage2_exe)?;
            let mut stage3_exe = self.build_next_stage(3, &stage2_exe)?;
            let mut converged = self.stages_match(&second, &third)?;
            if !converged {
                println!(
                    "bootstrap: N-1 seed output differed from self-compiled output (codegen/IR changed); running convergence hop"
                );
                let hop_dir = self.build.join("stage2-seed");
                fs::create_dir_all(&hop_dir)
                    .map_err(|e| format!("create {}: {e}", hop_dir.display()))?;
                let hop_builder = hop_dir.join("cinch");
                sys::copy_preserving_meta(&stage3_exe, &hop_builder)
                    .map_err(|e| format!("copy convergence builder: {e}"))?;
                stage2_exe = self.build_self_checked(
                    &hop_builder,
                    &files,
                    &second,
                    1,
                    None,
                    None,
                    2,
                    true,
                    Some(&selected),
                    Some("stage3-n-minus-1-converge"),
                    None,
                )?;
                self.smoke(2, &stage2_exe)?;
                stage3_exe = self.build_self_checked(
                    &stage2_exe,
                    &files,
                    &third,
                    2,
                    None,
                    None,
                    2,
                    true,
                    Some(&selected),
                    None,
                    Some(PreviousStage::Compare(&second)),
                )?;
                converged = self.stages_match(&second, &third)?;
            }
            if !converged {
                return self.assert_stages_match(&second, &third);
            }
            self.smoke(3, &stage3_exe)?;
            self.check_interface_consumer(&third, &files)?;
            self.check_changed_source()?;
            self.publish_to_shared_cache()?;
            println!("bootstrap: stages 2 and 3 reached a fixed point (N-1 self-hosted seed)");
            return Ok(());
        }

        let mut compiler = self.build_seed()?;
        self.smoke(0, &compiler)?;
        for stage in [1u32, 2, 3] {
            compiler = self.build_next_stage(stage, &compiler)?;
            self.smoke(stage, &compiler)?;
        }
        self.assert_stages_match(&second, &third)?;
        self.check_interface_consumer(&third, &files)?;
        self.check_changed_source()?;
        self.publish_to_shared_cache()?;
        self.publish_stage3_seed(&third)?;
        println!("bootstrap: stages 2 and 3 reached a fixed point");
        Ok(())
    }

    fn stages_match(&self, second: &Path, third: &Path) -> Result<bool, String> {
        let h2 = sha256::file_hash(&second.join("cinch"))
            .map_err(|e| format!("hash stage2: {e}"))?;
        let h3 = sha256::file_hash(&third.join("cinch"))
            .map_err(|e| format!("hash stage3: {e}"))?;
        if h2 != h3 {
            return Ok(false);
        }
        let m2 = second.join("modules.json");
        let m3 = third.join("modules.json");
        if m2.is_file() && m3.is_file() {
            if !sha256::same_file_bytes(&m2, &m3)
                .map_err(|e| format!("compare modules.json: {e}"))?
            {
                return Ok(false);
            }
        } else if !sha256::same_file_bytes(&second.join("compiler.ll"), &third.join("compiler.ll"))
            .map_err(|e| format!("compare compiler.ll: {e}"))?
        {
            return Ok(false);
        }
        if !sha256::same_file_bytes(
            &second.join("compiler.ll.cpk"),
            &third.join("compiler.ll.cpk"),
        )
        .map_err(|e| format!("compare compiler.ll.cpk: {e}"))?
        {
            return Ok(false);
        }
        Ok(true)
    }

    fn assert_stages_match(&self, second: &Path, third: &Path) -> Result<(), String> {
        let h2 = sha256::file_hash(&second.join("cinch"))
            .map_err(|e| format!("hash stage2: {e}"))?;
        let h3 = sha256::file_hash(&third.join("cinch"))
            .map_err(|e| format!("hash stage3: {e}"))?;
        if h2 != h3 {
            return Err("stage-2 and stage-3 compiler executables differ".into());
        }
        let m2 = second.join("modules.json");
        let m3 = third.join("modules.json");
        if m2.is_file() && m3.is_file() {
            if !sha256::same_file_bytes(&m2, &m3)
                .map_err(|e| format!("compare modules.json: {e}"))?
            {
                let (main2, mods2) = crate::module_build::read_modules_manifest(&m2)?;
                let (main3, mods3) = crate::module_build::read_modules_manifest(&m3)?;
                let mut diffs = Vec::new();
                for (name, d2) in &mods2 {
                    if mods3.get(name) != Some(d2) {
                        diffs.push(name.clone());
                    }
                }
                if main2 != main3 {
                    diffs.push("Main".into());
                }
                return Err(format!(
                    "stage-2 and stage-3 per-module IR/interfaces differ: {}",
                    diffs.join(", ")
                ));
            }
        } else if !sha256::same_file_bytes(&second.join("compiler.ll"), &third.join("compiler.ll"))
            .map_err(|e| format!("compare compiler.ll: {e}"))?
        {
            return Err("stage-2 and stage-3 LLVM IR differ".into());
        }
        if !sha256::same_file_bytes(
            &second.join("compiler.ll.cpk"),
            &third.join("compiler.ll.cpk"),
        )
        .map_err(|e| format!("compare compiler.ll.cpk: {e}"))?
        {
            return Err("canonical stage-2/stage-3 interface packages differ".into());
        }
        Ok(())
    }

    pub fn status(&self) -> Result<(), String> {
        for stage in 0..4u32 {
            let directory = self.build.join(format!("stage{stage}"));
            let record = read_json(&directory.join("stage.json"));
            let mut status = record
                .get_str("status")
                .unwrap_or("not built")
                .to_string();
            let inputs = record
                .get("inputs")
                .cloned()
                .unwrap_or_else(|| Json::Object(BTreeMap::new()));
            let selected = if stage > 0 && status == "built" {
                let configuration = inputs.get("source_provider_configuration").cloned()
                    .unwrap_or_else(|| read_json(&directory.join("base-objects.json")));
                inputs.get("library_provider").and_then(|identity|
                    crate::base_artifact::selected_provider(self, &configuration, identity).ok())
            } else { None };
            if status == "built" && !cached(&directory, &inputs) {
                status = "invalid artifacts".into();
            } else if status == "built" && inputs.get_i64("protocol") != Some(PROTOCOL) {
                status = "stale stage protocol".into();
            } else if status == "built"
                && stage > 0
                && inputs.get_str("source_sha256")
                    != Some(source_hash(&self.stage_sources(stage, selected.as_ref().and_then(|provider| provider.runtime_artifact()))?).as_str())
            {
                status = "stale sources".into();
            } else if status == "built"
                && stage == 0
                && inputs.get("seed") != Some(&self.seed_inputs()?)
            {
                status = "stale seed".into();
            } else if status == "built"
                && stage >= 2
                && self.library_artifact.is_some()
                && inputs.get("library_provider") != Some(&self.runtime_provider()?.identity)
            {
                status = "different explicit library artifact".into();
            } else if status == "built" && stage >= 2 && self.library_artifact.is_none() {
                let lp = inputs.get("library_provider");
                let lock = read_json(&self.root.join("compiler/pins/library-provider.lock.json"));
                let roots_sha =
                    sha256::file_hash(&self.root.join("compiler/pins/library-object-roots.json"))
                        .unwrap_or_default();
                if lp.and_then(|v| v.get("producer")) != Some(&lock)
                    || lp.and_then(|v| v.get_str("roots_sha256")) != Some(roots_sha.as_str())
                {
                    status = "stale library inputs".into();
                }
            }
            if status == "built" && inputs.get("host") != Some(&self.host) {
                status = "different build host".into();
            }
            let profile_suffix = match inputs
                .get("pgo")
                .and_then(|v| v.get_str("profdata_sha256"))
            {
                Some(sha) => format!(" (profile {})", &sha[..sha.len().min(12)]),
                None => String::new(),
            };
            let seed_suffix = match inputs.get_str("seed_kind") {
                Some(kind) => format!(" ({kind})"),
                None => String::new(),
            };
            println!("stage{stage}: {status}{profile_suffix}{seed_suffix}");
        }
        println!(
            "pgo: {} for this invocation (reuse {}); cache {}",
            if self.pgo { "on" } else { "off" },
            if self.pgo_reuse { "on" } else { "off" },
            self.pgo_dir().display()
        );
        if let Some(ref cache) = self.shared_cache {
            let total = crate::shared_cache::inspect(cache).total_bytes;
            let hint = if total > crate::shared_cache::DEFAULT_MAX_BYTES {
                " (run `tooling/bootstrap.sh cache gc` to reclaim old entries)"
            } else {
                ""
            };
            println!(
                "shared-cache: {} ({}){hint}",
                cache.display(),
                format_bytes(total)
            );
        } else {
            println!("shared-cache: off");
        }
        Ok(())
    }

    pub fn clean(&self, all: bool) -> Result<(), String> {
        if all {
            if self.build.exists() {
                fs::remove_dir_all(&self.build)
                    .map_err(|e| format!("remove {}: {e}", self.build.display()))?;
            }
            println!("bootstrap: cleaned {}", self.build.display());
            return Ok(());
        }
        for name in [
            "stage1",
            "stage2",
            "stage2-seed",
            "stage3",
            "smoke",
            "changed-source",
            "shards",
            "pgo",
            "shard-cache",
        ] {
            let p = self.build.join(name);
            if p.exists() {
                fs::remove_dir_all(&p)
                    .map_err(|e| format!("remove {}: {e}", p.display()))?;
            }
        }
        println!("bootstrap: cleaned stage outputs in {}", self.build.display());
        Ok(())
    }
}

// ---------------------------------------------------------------- pure helper functions

pub fn seed_source_root(directory: &Path) -> PathBuf {
    let working = directory.join(SEED_WORKING_TREE);
    if working.is_dir() {
        working
    } else {
        directory.join(SEED_TREE)
    }
}

/// The base library's directory in the source tree at `directory`.
pub fn base_library_root(directory: &Path) -> PathBuf {
    let shared = directory.join(BASE_LIBRARY_TREE);
    if shared.is_dir() {
        shared
    } else {
        seed_source_root(directory).join("prelude")
    }
}

pub fn collect_seed_sources(directory: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let root = seed_source_root(directory);
    let mut files = BTreeMap::new();
    // The base library is keyed as `prelude` wherever it lives, so moving the
    // directory does not change a source hash.
    for part in ["src", "prelude", "runtime/src"] {
        let base = if part == "prelude" { base_library_root(directory) } else { root.join(part) };
        for path in sys::walk_files(&base).map_err(|e| format!("walk {}: {e}", base.display()))? {
            let rel = path
                .strip_prefix(&base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let data = fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
            files.insert(format!("{SEED_TREE}/{part}/{rel}"), data);
        }
    }
    for part in [
        "Cargo.toml",
        "Cargo.lock",
        ".cargo/config.toml",
        "runtime/Cargo.toml",
        "runtime/Cargo.lock",
    ] {
        let p = root.join(part);
        let data = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        files.insert(format!("{SEED_TREE}/{part}"), data);
    }
    let runtime_build_script = root.join("runtime/build.rs");
    if runtime_build_script.is_file() {
        files.insert(format!("{SEED_TREE}/runtime/build.rs"), fs::read(&runtime_build_script)
            .map_err(|e| format!("read {}: {e}", runtime_build_script.display()))?);
    }
    let manifest = files.get(&format!("{SEED_TREE}/Cargo.toml")).expect("collected native manifest");
    if seed_uses_bootstrap_library(manifest)? {
        let shared = "runtime/abi_source_manifest.rs";
        files.insert(format!("{SEED_TREE}/{shared}"),
            fs::read(root.join(shared)).map_err(|e| format!("read runtime ABI manifest: {e}"))?);
        for name in ["Cargo.toml", "Cargo.lock", "build.rs"] {
            let relative = format!("tools/cinch-bootstrap/{name}");
            let path = directory.join(&relative);
            if name == "Cargo.toml" || path.is_file() {
                files.insert(relative, fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?);
            }
        }
        let base = directory.join("tools/cinch-bootstrap/src");
        for path in sys::walk_files(&base).map_err(|e| format!("walk {}: {e}", base.display()))? {
            let relative = path.strip_prefix(directory).unwrap().to_string_lossy().replace('\\', "/");
            files.insert(relative, fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?);
        }
    }
    if root.join("build.rs").is_file() {
        let data = fs::read(root.join("build.rs")).map_err(|e| format!("read build.rs: {e}"))?;
        files.insert(NATIVE_BUILD_SCRIPT.into(), data);
        let grammar = directory.join(NATIVE_GRAMMAR);
        let has_binding = grammar.join("Cargo.toml").is_file();
        for &part in NATIVE_GRAMMAR_INPUTS {
            let rel = format!("{NATIVE_GRAMMAR}/{part}");
            let data = fs::read(directory.join(&rel)).map_err(|e| format!("read {rel}: {e}"))?;
            files.insert(rel, data);
        }
        if has_binding {
            for &part in NATIVE_GRAMMAR_BINDINGS {
                let rel = format!("{NATIVE_GRAMMAR}/{part}");
                let data =
                    fs::read(directory.join(&rel)).map_err(|e| format!("read {rel}: {e}"))?;
                files.insert(rel, data);
            }
        }
    }
    Ok(files)
}

fn seed_uses_bootstrap_library(manifest: &[u8]) -> Result<bool, String> {
    let manifest = std::str::from_utf8(manifest).map_err(|e| format!("native manifest is not UTF-8: {e}"))?;
    Ok(manifest.lines().any(|line| {
        let line = line.trim();
        line == "[dependencies.cinch-bootstrap]"
            || line.split_once('=').is_some_and(|(key, _)| key.trim() == "cinch-bootstrap")
    }))
}

// Keep the migration local to the old pin. Match whole top-level
// signatures so a similarly named helper or call cannot acquire an
// annotation. A renamed or removed binding needs no compatibility entry.
fn seed_declarations(files: &mut BTreeMap<String, Vec<u8>>, manifest: &str) -> Result<(), String> {
    for row in manifest.lines() {
        let mut fields = row.split_whitespace();
        let Some(path) = fields.next() else { continue };
        let Some(bytes) = files.get_mut(path) else { continue };
        let names: BTreeSet<_> = fields.collect();
        let source = std::str::from_utf8(bytes).map_err(|e| format!("{path}: {e}"))?;
        let mut output = String::with_capacity(source.len());
        for line in source.split_inclusive('\n') {
            if line.split_once(':').is_some_and(|(name, _)| names.contains(name))
                && !output.ends_with("#[diverges]\n")
            {
                output.push_str("#[diverges]\n");
            }
            output.push_str(line);
        }
        *bytes = output.into_bytes();
    }
    Ok(())
}

pub fn source_hash(files: &BTreeMap<String, Vec<u8>>) -> String {
    source_hash_iter(files.iter().map(|(name, data)| (name.as_str(), data.as_slice())))
}

pub fn source_hash_iter<'a>(files: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> String {
    let mut h = sha256::Sha256::new();
    for (name, data) in files {
        h.update(name.as_bytes());
        h.update(&[0]);
        h.update(data.len().to_string().as_bytes());
        h.update(&[0]);
        h.update(data);
    }
    h.hexdigest()
}

/// Content hash of the disk-loaded `cinch/stdlib` prelude directory (`package.toml`,
/// every module listed under `"modules"`, and `prelude.cinch` / `Prelude.cinch` when present).
/// Stage 0 (`seed`) loads these files from disk at runtime rather than embedding them, so
/// Stage 1's input map includes this hash to invalidate cached `stage1/cinch` on prelude edits.
pub fn base_prelude_hash_dir(prelude_dir: &Path) -> Result<Option<String>, String> {
    let manifest_path = prelude_dir.join("package.toml");
    if !manifest_path.is_file() {
        return Ok(None);
    }
    let manifest_bytes = fs::read(&manifest_path)
        .map_err(|e| format!("read {}: {e}", manifest_path.display()))?;
    let manifest_text = std::str::from_utf8(&manifest_bytes)
        .map_err(|e| format!("{} is not UTF-8: {e}", manifest_path.display()))?;
    let doc = toml::parse(manifest_text)
        .map_err(|e| format!("parse {}: {e}", manifest_path.display()))?;
    let mut rel_paths: BTreeSet<String> = BTreeSet::new();
    if let Some(mods) = doc.get("modules").and_then(Json::as_array) {
        for item in mods {
            if let Some(p) = item.get_str("path") {
                rel_paths.insert(p.to_string());
            }
        }
    }
    for facade_name in ["Prelude.cinch", "prelude.cinch"] {
        let facade_path = prelude_dir.join(facade_name);
        if facade_path.is_file() {
            rel_paths.insert(facade_name.to_string());
        }
    }
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    files.insert("package.toml".into(), manifest_bytes);
    for rel in rel_paths {
        let full = prelude_dir.join(&rel);
        let bytes = fs::read(&full).map_err(|e| format!("read {}: {e}", full.display()))?;
        files.insert(rel, bytes);
    }
    Ok(Some(source_hash(&files)))
}

pub fn base_prelude_hash(root: &Path) -> Result<Option<String>, String> {
    base_prelude_hash_dir(&root.join("packages/stdlib"))
}

/// Every `.cinch` source under `compiler/`, keyed by its path relative to
/// that directory (a module's own slash path plus `.cinch`).
pub fn compiler_modules(compiler_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut pending = vec![compiler_dir.join("cinch")];
    while let Some(directory) = pending.pop() {
        if !directory.is_dir() {
            continue;
        }
        let mut entries = fs::read_dir(&directory)
            .map_err(|e| format!("read {}: {e}", directory.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .collect::<Vec<_>>();
        entries.sort();
        for entry in entries {
            if entry.is_dir() {
                pending.push(entry);
            } else if entry.extension().and_then(|e| e.to_str()) == Some("cinch") {
                found.push(entry);
            }
        }
    }
    found.sort();
    Ok(found)
}

pub fn bundle(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, (name, data)) in files.iter().enumerate() {
        if i > 0 {
            out.extend_from_slice(b"\n\n");
        }
        out.extend_from_slice(b"-- source: ");
        out.extend_from_slice(name.as_bytes());
        out.push(b'\n');
        out.extend_from_slice(data);
    }
    out.push(b'\n');
    out
}

pub fn environment() -> Result<BTreeMap<String, String>, String> {
    let mut env_map: BTreeMap<String, String> = env::vars().collect();
    let cargo_jobs = env::var("CINCH_CARGO_JOBS")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "1".into());
    env_map.insert("CARGO_BUILD_JOBS".into(), cargo_jobs);
    env_map.insert("RUST_TEST_THREADS".into(), "1".into());
    for profile in ["DEV", "TEST", "RELEASE"] {
        env_map.insert(format!("CARGO_PROFILE_{profile}_CODEGEN_UNITS"), "1".into());
    }
    let value = env_map
        .get("CINCH_HEAP_LIMIT")
        .cloned()
        .unwrap_or_else(|| "2G".into());
    validate_heap_limit(&value)?;
    env_map.insert("CINCH_HEAP_LIMIT".into(), value);
    Ok(env_map)
}

pub fn validate_heap_limit(value: &str) -> Result<u64, String> {
    if value.is_empty() {
        return Err("CINCH_HEAP_LIMIT must be a positive size at most 2G".into());
    }
    let bytes = value.as_bytes();
    let last = *bytes.last().unwrap();
    let (digits, mult): (&str, u64) = match last {
        b'K' | b'k' => (&value[..value.len() - 1], 1u64 << 10),
        b'M' | b'm' => (&value[..value.len() - 1], 1u64 << 20),
        b'G' | b'g' => (&value[..value.len() - 1], 1u64 << 30),
        b'0'..=b'9' => (value, 1u64),
        _ => return Err("CINCH_HEAP_LIMIT must be a positive size at most 2G".into()),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err("CINCH_HEAP_LIMIT must be a positive size at most 2G".into());
    }
    let num: u128 = digits
        .parse()
        .map_err(|_| "CINCH_HEAP_LIMIT must be a positive size at most 2G".to_string())?;
    let amount = num.saturating_mul(mult as u128);
    if amount == 0 || amount > (2u128 << 30) {
        return Err("CINCH_HEAP_LIMIT must be positive and at most 2G".into());
    }
    Ok(amount as u64)
}

pub fn read_json(path: &Path) -> Json {
    match fs::read_to_string(path).ok().and_then(|t| json::parse(&t).ok()) {
        Some(v) => v,
        None => Json::Object(BTreeMap::new()),
    }
}

pub fn read_toml(path: &Path) -> Json {
    match fs::read_to_string(path).ok().and_then(|t| toml::parse(&t).ok()) {
        Some(v) => v,
        None => Json::Object(BTreeMap::new()),
    }
}

pub fn write_json(path: &Path, value: &Json) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, format!("{}\n", value.to_pretty()))
        .map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path)
        .map_err(|e| format!("rename {} -> {}: {e}", tmp.display(), path.display()))?;
    Ok(())
}

pub fn run_subprocess(
    command: &[String],
    cwd: &Path,
    log: &Path,
    append: bool,
    env_extra: Option<&BTreeMap<String, String>>,
) -> Result<i32, String> {
    Ok(run_subprocess_measured(command, cwd, log, append, env_extra)?.exit_code)
}

pub fn run_subprocess_measured(
    command: &[String],
    cwd: &Path,
    log: &Path,
    append: bool,
    env_extra: Option<&BTreeMap<String, String>>,
) -> Result<sys::ProcUsage, String> {
    if let Some(parent) = log.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let mut process_env = environment()?;
    if let Some(extra) = env_extra {
        for (k, v) in extra {
            process_env.insert(k.clone(), v.clone());
        }
    }
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append)
        .open(log)
        .map_err(|e| format!("open {}: {e}", log.display()))?;
    let stderr_file = file.try_clone().map_err(|e| format!("clone log fd: {e}"))?;
    let mut cmd = Command::new(&command[0]);
    cmd.args(&command[1..])
        .current_dir(cwd)
        .env_clear()
        .envs(&process_env)
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(stderr_file));
    sys::run_command_measured(&mut cmd).map_err(|e| format!("spawn {}: {e}", command[0]))
}

pub fn default_jobs() -> Result<usize, String> {
    let cores = sys::cpu_count();
    let active = build_slots::status().map(|v| v.len()).unwrap_or(0);
    let share = (cores / (active + 1)).max(1);
    let budget = if cores <= 3 && active == 0 {
        cores
    } else {
        ((cores * 2) / 3).min(12)
    };
    Ok(budget.min(share).max(1))
}

pub fn resolve_jobs(flag: Option<i64>) -> Result<usize, String> {
    let val: Option<i64> = match flag {
        Some(v) => Some(v),
        None => match env::var("CINCH_BOOTSTRAP_JOBS") {
            Ok(s) if !s.is_empty() => Some(
                s.parse::<i64>()
                    .map_err(|_| "--jobs (or CINCH_BOOTSTRAP_JOBS) must be a positive integer")?,
            ),
            _ => None,
        },
    };
    let Some(jobs) = val else {
        return default_jobs();
    };
    if !(1..=256).contains(&jobs) {
        return Err("--jobs (or CINCH_BOOTSTRAP_JOBS) must be between 1 and 256".into());
    }
    Ok(jobs as usize)
}

pub fn resolve_pgo(flag: Option<bool>) -> Result<bool, String> {
    if let Some(v) = flag {
        return Ok(v);
    }
    let raw = env::var("CINCH_BOOTSTRAP_PGO").unwrap_or_default();
    let val = raw.trim().to_ascii_lowercase();
    if val.is_empty() {
        return Ok(PGO_DEFAULT);
    }
    match val.as_str() {
        "1" | "yes" | "on" | "true" => Ok(true),
        "0" | "no" | "off" | "false" => Ok(false),
        _ => Err("CINCH_BOOTSTRAP_PGO must be 0 or 1".into()),
    }
}

pub fn resolve_pgo_reuse(retrain_flag: bool) -> Result<bool, String> {
    if retrain_flag {
        return Ok(false);
    }
    let raw = env::var("CINCH_PGO_RETRAIN").unwrap_or_default();
    let val = raw.trim().to_ascii_lowercase();
    match val.as_str() {
        "" | "0" | "no" | "off" | "false" => Ok(true),
        "1" | "yes" | "on" | "true" => Ok(false),
        _ => Err("CINCH_PGO_RETRAIN must be 0 or 1".into()),
    }
}

pub fn resolve_shared_cache() -> Option<PathBuf> {
    match env::var("CINCH_SHARED_CACHE") {
        Ok(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty()
                || matches!(
                    trimmed.to_ascii_lowercase().as_str(),
                    "0" | "no" | "off" | "false" | "none"
                )
            {
                return None;
            }
            return Some(sys::resolve_path(Path::new(trimmed)));
        }
        Err(_) => {}
    }
    if let Ok(xdg) = env::var("XDG_CACHE_HOME") {
        let trimmed = xdg.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join("cinch-bootstrap"));
        }
    }
    if let Ok(home) = env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join(".cache/cinch-bootstrap"));
        }
    }
    None
}

pub fn seed_flags() -> Vec<String> {
    env::var("CINCH_SEED_FLAGS")
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

pub fn pgo_inputs(profile: &Json) -> Json {
    json::obj([
        (
            "profdata_sha256",
            profile.get("profdata_sha256").cloned().unwrap_or(Json::Null),
        ),
        (
            "workload_sha256",
            profile.get("workload_sha256").cloned().unwrap_or(Json::Null),
        ),
    ])
}

pub fn pgo_base_interfaces(directory: &Path, defined: &BTreeSet<String>) -> Result<PathBuf, String> {
    let build_dir = directory.join("sources/build");
    let mut cinchifs: Vec<PathBuf> = fs::read_dir(&build_dir)
        .map_err(|e| format!("read {}: {e}", build_dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("cinchif"))
        .collect();
    cinchifs.sort();
    let mut rows = Vec::new();
    for path in cinchifs {
        let doc = read_contract(&path)?;
        let module = doc
            .get_str("module")
            .ok_or("contract missing module")?
            .to_string();
        if defined.contains(&module) {
            continue;
        }
        let hash = interface_hash(&doc)?;
        rows.push((module, hash, doc));
    }
    if rows.is_empty() {
        return Err("no base interfaces to train the profile against".into());
    }
    let work = directory.join("pgo");
    fs::create_dir_all(&work).map_err(|e| format!("create {}: {e}", work.display()))?;
    let package = work.join("interfaces.cpk");
    pack_interfaces::publish(&package, &pack_interfaces::pack(&rows, None)?)?;
    Ok(package)
}

pub fn required_artifacts(inputs: &Json) -> Vec<&'static str> {
    if inputs.get_i64("built_by_stage").unwrap_or(0) > 0 {
        let ir_manifest = if inputs.get_str("frontend_mode") == Some("per-module-objects") {
            "modules.json"
        } else {
            "compiler.ll"
        };
        let mut req = vec![
            ir_manifest,
            "link-report.txt",
            "base.cpk",
            "base-objects.json",
        ];
        if inputs.get_str("interface_output") == Some("checked-package") {
            req.push("compiler.ll.cpk");
        }
        req
    } else if inputs.get("source_sha256").is_some() {
        if inputs.get_str("frontend_mode") == Some("per-module-objects") {
            vec!["sources/build/Main.manifest.json", "ir-modules/modules.json"]
        } else {
            vec!["compiler.cinch", "sources/build/Main.manifest.json"]
        }
    } else {
        Vec::new()
    }
}

pub fn cached(directory: &Path, inputs: &Json) -> bool {
    let record = read_json(&directory.join("stage.json"));
    let exe = directory.join("cinch");
    if record.get_str("status") != Some("built")
        || record.get("inputs") != Some(inputs)
        || !sys::is_executable(&exe)
        || sha256::file_hash(&exe).ok().as_deref() != record.get_str("executable_sha256")
    {
        return false;
    }
    let Some(artifacts) = record.get("artifacts").and_then(|v| v.as_object()) else {
        return false;
    };
    for req in required_artifacts(inputs) {
        if !artifacts.contains_key(req) {
            return false;
        }
    }
    for (name, expected) in artifacts {
        let Some(exp_str) = expected.as_str() else {
            return false;
        };
        let p = directory.join(name);
        if !p.is_file() || sha256::file_hash(&p).ok().as_deref() != Some(exp_str) {
            return false;
        }
    }
    true
}

pub fn failure_evidence(paths: &[&Path]) -> String {
    let mut evidence = Vec::new();
    for &path in paths {
        if path.is_file() {
            if let Ok(file) = fs::File::open(path) {
                let reader = BufReader::new(file);
                let mut lines: VecDeque<String> = VecDeque::with_capacity(80);
                for line in reader.split(b'\n') {
                    let Ok(bytes) = line else { break };
                    let text = String::from_utf8_lossy(&bytes);
                    let trimmed = text.trim_end_matches('\r');
                    let clipped: String = trimmed.chars().take(2000).collect();
                    if lines.len() == 80 {
                        lines.pop_front();
                    }
                    lines.push_back(clipped);
                }
                if !lines.is_empty() {
                    let joined: Vec<String> = lines.into_iter().collect();
                    evidence.push(format!("{}:\n{}", path.display(), joined.join("\n")));
                }
            }
        }
    }
    evidence.join("\n")
}

pub fn record_build(
    directory: &Path,
    inputs: &Json,
    code: i32,
    log: &Path,
) -> Result<PathBuf, String> {
    let exe = directory.join("cinch");
    let required = required_artifacts(inputs);
    let mut good = code == 0
        && sys::is_executable(&exe)
        && required.iter().all(|name| directory.join(name).is_file());
    if good && inputs.get_i64("built_by_stage").unwrap_or(0) > 0 {
        let report = fs::read_to_string(directory.join("link-report.txt")).unwrap_or_default();
        good = report == "clang-exit: 0\nartifact-exit: 1\n";
    }
    let mut rec_map = BTreeMap::new();
    rec_map.insert(
        "status".into(),
        Json::Str(if good { "built".into() } else { "failed".into() }),
    );
    rec_map.insert("inputs".into(), inputs.clone());
    rec_map.insert("exit_code".into(), Json::Int(code as i128));
    rec_map.insert("log".into(), Json::Str(log.to_string_lossy().into_owned()));
    if good {
        rec_map.insert(
            "executable_sha256".into(),
            Json::Str(sha256::file_hash(&exe).map_err(|e| format!("hash exe: {e}"))?),
        );
        let mut arts = BTreeMap::new();
        for name in &required {
            let h = sha256::file_hash(&directory.join(name))
                .map_err(|e| format!("hash {name}: {e}"))?;
            arts.insert((*name).to_string(), Json::Str(h));
        }
        if let Ok(entries) = fs::read_dir(directory) {
            let mut shards: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    n.starts_with("compiler.shard") && n.ends_with(".o") && p.is_file()
                })
                .collect();
            shards.sort();
            for p in shards {
                let rel = p.strip_prefix(directory).unwrap().to_string_lossy().into_owned();
                let h = sha256::file_hash(&p).map_err(|e| format!("hash {rel}: {e}"))?;
                arts.insert(rel, Json::Str(h));
            }
        }
        if let Ok(all_files) = sys::walk_files(directory) {
            for p in all_files {
                if p.extension().and_then(|s| s.to_str()) == Some("cinchif") {
                    let rel = p.strip_prefix(directory).unwrap().to_string_lossy().into_owned();
                    let h = sha256::file_hash(&p).map_err(|e| format!("hash {rel}: {e}"))?;
                    arts.insert(rel, Json::Str(h));
                }
            }
        }
        rec_map.insert("artifacts".into(), Json::Object(arts));
    }
    write_json(&directory.join("stage.json"), &Json::Object(rec_map))?;
    let dir_name = directory
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("stage");
    if !good {
        let diagnostics = directory.join("compiler.ll.diagnostics");
        let report = directory.join("link-report.txt");
        let ev = failure_evidence(&[log, &diagnostics, &report]);
        return Err(format!("{dir_name} did not build (exit {code}).\n{ev}"));
    }
    println!("{dir_name}: built {}", exe.display());
    Ok(exe)
}

pub fn prepare_outputs(directory: &Path) -> Result<(), String> {
    fs::create_dir_all(directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
    for name in [
        "cinch",
        "cinch.instrumented",
        "compiler.ll",
        "compiler.ll.diagnostics",
        "modules.json",
        "link-report.txt",
        "requested-roots.json",
        "seed-link.json",
        "compiler.ll.cpk",
        "base-interfaces.json",
        "objects.json",
    ] {
        let _ = fs::remove_file(directory.join(name));
    }
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let p = entry.path();
            let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if n.starts_with("compiler.shard") && p.is_file() {
                let _ = fs::remove_file(&p);
            }
        }
    }
    if let Ok(all_files) = sys::walk_files(directory) {
        for p in all_files {
            if p.extension().and_then(|s| s.to_str()) == Some("cinchif") {
                let _ = fs::remove_file(&p);
            }
        }
    }
    let _ = fs::remove_dir_all(directory.join("pgo"));
    Ok(())
}

pub fn runtime_abi_source(abi: i64) -> Result<Vec<u8>, String> {
    if !RUNTIME_ABIS.contains(&abi) {
        return Err(format!("unsupported compiler runtime ABI: {abi}"));
    }
    Ok(runtime_abi_manifest::logical_cinch_source(abi as u32).into_bytes())
}

/// Retain the actual runtime implementation identity in generated compiler inputs.
/// Missing source inputs disable physical observations without changing logical ABI checks.
pub fn runtime_artifact_source(root: &Path, abi: i64) -> Result<Vec<u8>, String> {
    selected_runtime_artifact_source(root, abi, None)
}

fn selected_runtime_artifact_source(
    root: &Path,
    abi: i64,
    selected: Option<&crate::runtime_build::RuntimeArtifactAuthority>,
) -> Result<Vec<u8>, String> {
    if !RUNTIME_ABIS.contains(&abi) {
        return Err(format!("unsupported compiler runtime ABI: {abi}"));
    }
    let mut source = runtime_abi_manifest::cinch_runtime_binding_code().as_bytes().to_vec();
    source.extend_from_slice(runtime_abi_manifest::cinch_foreign_operation_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_builtin_operation_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_builtin_cabi_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_builtin_result_promise_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_bytes_producer_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_cabi_leaf_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_nat_word_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_join_layout_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_allocator_declarations().as_bytes());
    source.extend_from_slice(runtime_abi_manifest::cinch_rc_declarations().as_bytes());
    let mut hash = sha256::Sha256::new();
    let available = runtime_abi_manifest::feed(
        abi as u32,
        |entry| fs::read(root.join(entry.relative_path)),
        |bytes| hash.update(bytes),
    );
    let implementation = available.ok().map(|()| hash.hexdigest());
    source.extend_from_slice(
        runtime_abi_manifest::cinch_identity_declarations(implementation.as_deref()).as_bytes()
    );
    let runtime_identity = selected.map(|artifact| {
        let receipt = artifact.receipt();
        (receipt.runtime_abi(), receipt.archive_sha256(), receipt.source_sha256(), receipt.target())
    });
    let runtime_record = selected.map(|artifact| artifact.receipt().to_json().to_canonical());
    source.extend_from_slice(runtime_abi_manifest::cinch_selected_runtime_declarations(
        runtime_identity, runtime_record.as_deref(),
    ).as_bytes());
    Ok(source)
}

pub fn host_source(host: &Json) -> Result<Vec<u8>, String> {
    let system = host.get_str("system").unwrap_or("");
    let machine = host.get_str("machine").unwrap_or("");
    let os = match system {
        "Darwin" => "darwin",
        "Linux" => "linux",
        "Windows" => "windows",
        "FreeBSD" => "freebsd",
        _ => return Err(format!("unsupported build host for target profiles: {system:?}")),
    };
    let arch = match machine {
        "arm64" | "aarch64" => "aarch64",
        "x86_64" | "AMD64" | "x86" => "x86_64",
        _ => return Err(format!("unsupported build host architecture: {machine:?}")),
    };
    let libc = match os {
        "darwin" => "libSystem",
        "linux" => "glibc",
        "windows" => "msvcrt",
        _ => "none",
    };
    let vendor = match os {
        "darwin" => "apple",
        "windows" => "pc",
        _ => "unknown",
    };
    let family = match os {
        "darwin" => "darwin",
        "linux" => "linux-gnu",
        "windows" => "windows-msvc",
        other => other,
    };
    Ok(format!(
        "-- The machine this compiler was built on. The staged builder renders\n\
         -- this module from the build host before hashing the complete sources,\n\
         -- because `--target` defaults to the host and a compiled program cannot\n\
         -- ask Rust for its own triple. Nothing derives the target from it.\n\
         export host-triple, host-os, host-arch, host-libc\n\
         host-triple: String\n\
         host-triple = \"{arch}-{vendor}-{family}\"\n\
         host-os: String\n\
         host-os = \"{os}\"\n\
         host-arch: String\n\
         host-arch = \"{arch}\"\n\
         host-libc: String\n\
         host-libc = \"{libc}\"\n"
    )
    .into_bytes())
}

pub fn host_source_for_triple(triple: &str) -> Result<Vec<u8>, String> {
    let (arch, os, libc) = match triple {
        "aarch64-apple-darwin" => ("aarch64", "darwin", "libSystem"),
        "x86_64-apple-darwin" => ("x86_64", "darwin", "libSystem"),
        "x86_64-unknown-linux-gnu" => ("x86_64", "linux", "glibc"),
        "aarch64-unknown-linux-gnu" => ("aarch64", "linux", "glibc"),
        "i686-unknown-linux-gnu" => ("i686", "linux", "glibc"),
        "armv6-unknown-linux-gnueabihf" => ("armv6", "linux", "glibc"),
        "riscv64-unknown-linux-gnu" => ("riscv64", "linux", "glibc"),
        "powerpc64le-unknown-linux-gnu" => ("powerpc64le", "linux", "glibc"),
        "powerpc64-unknown-linux-gnu" => ("powerpc64", "linux", "glibc"),
        "s390x-unknown-linux-gnu" => ("s390x", "linux", "glibc"),
        "mips-unknown-linux-gnu" => ("mips", "linux", "glibc"),
        "mipsel-unknown-linux-gnu" => ("mipsel", "linux", "glibc"),
        "mips64-unknown-linux-gnuabi64" => ("mips64", "linux", "glibc"),
        "mips64el-unknown-linux-gnuabi64" => ("mips64el", "linux", "glibc"),
        "loongarch64-unknown-linux-gnu" => ("loongarch64", "linux", "glibc"),
        "x86_64-unknown-freebsd" => ("x86_64", "freebsd", "libc"),
        "aarch64-unknown-freebsd" => ("aarch64", "freebsd", "libc"),
        "i386-unknown-freebsd" => ("i386", "freebsd", "libc"),
        "armv7-unknown-freebsd-eabihf" => ("armv7", "freebsd", "libc"),
        "x86_64-unknown-openbsd" => ("x86_64", "openbsd", "libc"),
        "aarch64-unknown-openbsd" => ("aarch64", "openbsd", "libc"),
        "i386-unknown-openbsd" => ("i386", "openbsd", "libc"),
        "armv7-unknown-openbsd-eabihf" => ("armv7", "openbsd", "libc"),
        "powerpc64-unknown-openbsd" => ("powerpc64", "openbsd", "libc"),
        "riscv64-unknown-openbsd" => ("riscv64", "openbsd", "libc"),
        "x86_64-unknown-netbsd" => ("x86_64", "netbsd", "libc"),
        "aarch64-unknown-netbsd" => ("aarch64", "netbsd", "libc"),
        "i386-unknown-netbsd" => ("i386", "netbsd", "libc"),
        "armv7-unknown-netbsd-eabihf" => ("armv7", "netbsd", "libc"),
        "x86_64-unknown-dragonfly" => ("x86_64", "dragonfly", "libc"),
        "x86_64-unknown-illumos" => ("x86_64", "illumos", "libc"),
        "x86_64-pc-solaris" => ("x86_64", "solaris", "libc"),
        "x86_64-pc-windows-msvc" => ("x86_64", "windows", "msvcrt"),
        "aarch64-pc-windows-msvc" => ("aarch64", "windows", "msvcrt"),
        "i686-pc-windows-msvc" => ("i686", "windows", "msvcrt"),
        "powerpc64-ibm-aix" => ("powerpc64", "aix", "libc"),
        "wasm32-unknown-unknown" => ("wasm32", "unknown", "none"),
        "wasm64-unknown-unknown" => ("wasm64", "unknown", "none"),
        other => return Err(format!("unsupported target triple for Cinch.Host: {other}")),
    };
    Ok(format!(
        "-- The machine this compiler was built for (cross-compiled target host).\n\
         export host-triple, host-os, host-arch, host-libc\n\
         host-triple: String\n\
         host-triple = \"{triple}\"\n\
         host-os: String\n\
         host-os = \"{os}\"\n\
         host-arch: String\n\
         host-arch = \"{arch}\"\n\
         host-libc: String\n\
         host-libc = \"{libc}\"\n"
    )
    .into_bytes())
}

fn make_writable_tree(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = fs::symlink_metadata(root) {
        if !meta.file_type().is_symlink() {
            let mode = meta.permissions().mode() | 0o200 | if meta.is_dir() { 0o100 } else { 0 };
            let _ = sys::set_mode(root, mode);
            if meta.is_dir() {
                if let Ok(entries) = fs::read_dir(root) {
                    for entry in entries.flatten() {
                        make_writable_tree(&entry.path());
                    }
                }
            }
        }
    }
}

fn count_subslice(haystack: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() || needle.len() > haystack.len() {
        return 0;
    }
    let mut count = 0;
    let mut i = 0;
    while i + needle.len() <= haystack.len() {
        if &haystack[i..i + needle.len()] == needle {
            count += 1;
            i += needle.len();
        } else {
            i += 1;
        }
    }
    count
}

fn replace_once_bytes(haystack: &[u8], needle: &[u8], replacement: &[u8]) -> Vec<u8> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return haystack.to_vec();
    }
    for i in 0..=haystack.len() - needle.len() {
        if &haystack[i..i + needle.len()] == needle {
            let mut out = Vec::with_capacity(haystack.len() - needle.len() + replacement.len());
            out.extend_from_slice(&haystack[..i]);
            out.extend_from_slice(replacement);
            out.extend_from_slice(&haystack[i + needle.len()..]);
            return out;
        }
    }
    haystack.to_vec()
}

/// Lock the bootstrap tree exclusively (non-blocking), matching `bootstrap.py`.
pub fn lock_bootstrap_tree(build: &Path) -> Result<fs::File, String> {
    fs::create_dir_all(build).map_err(|e| format!("create {}: {e}", build.display()))?;
    let lock_path = build.join(".lock");
    let stage_lock = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lock_path)
        .map_err(|e| format!("open {}: {e}", lock_path.display()))?;
    flock_file(&stage_lock, LOCK_EX | LOCK_NB).map_err(|_| {
        format!(
            "a test suite holds this tree's stage lock ({}); wait for tooling/run-stage-targets.sh to finish, or build with CINCH_BOOTSTRAP_BUILD set to another directory",
            lock_path.display()
        )
    })?;
    Ok(stage_lock)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepTelemetry {
    pub name: String,
    pub argv0: String,
    pub wall_ms: u64,
    pub user_cpu_ms: u64,
    pub sys_cpu_ms: u64,
    pub max_rss_bytes: u64,
    pub exit_code: i32,
}

impl StepTelemetry {
    pub fn from_usage(name: &str, argv0: &str, usage: sys::ProcUsage) -> Self {
        Self {
            name: name.to_string(),
            argv0: argv0.to_string(),
            wall_ms: usage.wall_ms,
            user_cpu_ms: usage.user_cpu_ms,
            sys_cpu_ms: usage.sys_cpu_ms,
            max_rss_bytes: usage.max_rss_bytes,
            exit_code: usage.exit_code,
        }
    }

    pub fn to_json(&self) -> Json {
        json::obj([
            ("name", Json::Str(self.name.clone())),
            ("argv0", Json::Str(self.argv0.clone())),
            ("wall_ms", Json::Int(self.wall_ms as i128)),
            ("user_cpu_ms", Json::Int(self.user_cpu_ms as i128)),
            ("sys_cpu_ms", Json::Int(self.sys_cpu_ms as i128)),
            ("max_rss_bytes", Json::Int(self.max_rss_bytes as i128)),
            ("exit_code", Json::Int(self.exit_code as i128)),
        ])
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IrStats {
    pub define_count: u64,
    pub global_count: u64,
    pub max_fn_bytes: u64,
    pub max_fn_name: String,
    pub pgo_hash_mismatch_warnings: u64,
}

impl IrStats {
    pub fn to_json(&self) -> Json {
        json::obj([
            ("define_count", Json::Int(self.define_count as i128)),
            ("global_count", Json::Int(self.global_count as i128)),
            ("max_fn_bytes", Json::Int(self.max_fn_bytes as i128)),
            ("max_fn_name", Json::Str(self.max_fn_name.clone())),
            (
                "pgo_hash_mismatch_warnings",
                Json::Int(self.pgo_hash_mismatch_warnings as i128),
            ),
        ])
    }
}

fn extract_llvm_fn_name(line: &[u8]) -> String {
    let Some(at_pos) = line.iter().position(|&b| b == b'@') else {
        return String::new();
    };
    let rest = &line[at_pos + 1..];
    let end = rest.iter().position(|&b| b == b'(').unwrap_or(rest.len());
    let raw = String::from_utf8_lossy(&rest[..end]);
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(trimmed)
        .to_string()
}

fn scan_ir_file(ir: &Path, stats: &mut IrStats) {
    let Ok(file) = fs::File::open(ir) else {
        return;
    };
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut buf = Vec::with_capacity(512);
    let mut in_fn = false;
    let mut cur_fn_bytes = 0u64;
    let mut cur_fn_name = String::new();
    loop {
        buf.clear();
        let Ok(n) = reader.read_until(b'\n', &mut buf) else {
            break;
        };
        if n == 0 {
            break;
        }
        if buf.starts_with(b"@") {
            stats.global_count += 1;
        } else if buf.starts_with(b"define ") {
            stats.define_count += 1;
            in_fn = true;
            cur_fn_bytes = n as u64;
            cur_fn_name = extract_llvm_fn_name(&buf);
            continue;
        }
        if in_fn {
            cur_fn_bytes += n as u64;
            let trimmed = buf
                .iter()
                .copied()
                .take_while(|&b| b != b'\n' && b != b'\r')
                .collect::<Vec<u8>>();
            if trimmed.as_slice() == b"}" {
                if cur_fn_bytes > stats.max_fn_bytes {
                    stats.max_fn_bytes = cur_fn_bytes;
                    stats.max_fn_name = std::mem::take(&mut cur_fn_name);
                }
                in_fn = false;
                cur_fn_bytes = 0;
            }
        }
    }
    if in_fn && cur_fn_bytes > stats.max_fn_bytes {
        stats.max_fn_bytes = cur_fn_bytes;
        stats.max_fn_name = cur_fn_name;
    }
}

pub fn scan_ir_stats_files(ir_paths: &[PathBuf], log_path: &Path) -> IrStats {
    let mut stats = IrStats::default();
    for ir in ir_paths {
        scan_ir_file(ir, &mut stats);
    }
    if log_path.is_file() {
        if let Ok(file) = fs::File::open(log_path) {
            let mut reader = BufReader::new(file);
            let mut line = String::new();
            loop {
                line.clear();
                let Ok(n) = reader.read_line(&mut line) else {
                    break;
                };
                if n == 0 {
                    break;
                }
                if line.to_ascii_lowercase().contains("hash mismatch") {
                    stats.pgo_hash_mismatch_warnings += 1;
                }
            }
        }
    }
    stats
}

pub fn scan_ir_stats(ir_path: Option<&Path>, log_path: &Path) -> IrStats {
    let paths: Vec<PathBuf> = ir_path.map(|p| vec![p.to_path_buf()]).unwrap_or_default();
    scan_ir_stats_files(&paths, log_path)
}

/// Collect the LLVM IR files produced by a bootstrap stage, handling both single-file
/// (`compiler.ll` / `cinch.ll`) and per-module (`modules/*/unit.ll` + `modules/Main/main.ll`,
/// or `ir-modules/*.ll`) layouts.
pub fn collect_stage_ir_files(directory: &Path) -> Vec<PathBuf> {
    let compiler_ll = directory.join("compiler.ll");
    if compiler_ll.is_file() {
        return vec![compiler_ll];
    }
    let cinch_ll = directory.join("cinch.ll");
    if cinch_ll.is_file() {
        return vec![cinch_ll];
    }
    let mut files = Vec::new();
    let modules_dir = directory.join("modules");
    if let Ok(entries) = fs::read_dir(&modules_dir) {
        for ent in entries.flatten() {
            let p = ent.path();
            if !p.is_dir() {
                continue;
            }
            let unit_ll = p.join("unit.ll");
            if unit_ll.is_file() {
                files.push(unit_ll);
            }
            let main_ll = p.join("main.ll");
            if main_ll.is_file() {
                files.push(main_ll);
            }
        }
    }
    if files.is_empty() {
        let ir_mods = directory.join("ir-modules");
        if let Ok(entries) = fs::read_dir(&ir_mods) {
            for ent in entries.flatten() {
                let p = ent.path();
                if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("ll") {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    files
}

fn sum_newest_module_objects(mod_dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(mod_dir) else {
        return 0;
    };
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for ent in entries.flatten() {
        let p = ent.path();
        if !p.is_dir() {
            continue;
        }
        let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if name != "objects" && !name.starts_with("objects.") {
            continue;
        }
        let mtime = ent
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().is_none_or(|(t, _)| mtime >= *t) {
            best = Some((mtime, p));
        }
    }
    let Some((_, obj_dir)) = best else {
        return 0;
    };
    let Ok(objs) = fs::read_dir(&obj_dir) else {
        return 0;
    };
    let mut total = 0u64;
    for ent in objs.flatten() {
        let p = ent.path();
        if p.extension().and_then(|s| s.to_str()) == Some("o") {
            if let Ok(m) = ent.metadata() {
                if m.is_file() {
                    total = total.saturating_add(m.len());
                }
            }
        }
    }
    total
}

pub fn collect_artifacts_bytes(directory: &Path) -> BTreeMap<String, Json> {
    let mut map = BTreeMap::new();
    for name in ["cinch", "cinch.ll", "compiler.ll", "base.cpk", "compiler.ll.cpk"] {
        let p = directory.join(name);
        if let Ok(meta) = fs::metadata(&p) {
            if meta.is_file() {
                map.insert(name.to_string(), Json::Int(meta.len() as i128));
            }
        }
    }
    if let Ok(entries) = fs::read_dir(directory) {
        let mut shards: Vec<(String, u64)> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with("compiler.shard") && name.ends_with(".o") {
                    e.metadata()
                        .ok()
                        .filter(|m| m.is_file())
                        .map(|m| (name, m.len()))
                } else {
                    None
                }
            })
            .collect();
        shards.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, len) in shards {
            map.insert(name, Json::Int(len as i128));
        }
    }
    let mut modules_ir_total = 0u64;
    let mut modules_o_total = 0u64;
    let modules_dir = directory.join("modules");
    if let Ok(entries) = fs::read_dir(&modules_dir) {
        for ent in entries.flatten() {
            let p = ent.path();
            if !p.is_dir() {
                continue;
            }
            for fname in ["unit.ll", "main.ll"] {
                if let Ok(m) = fs::metadata(p.join(fname)) {
                    if m.is_file() {
                        modules_ir_total = modules_ir_total.saturating_add(m.len());
                    }
                }
            }
            modules_o_total = modules_o_total.saturating_add(sum_newest_module_objects(&p));
        }
    }
    if modules_ir_total == 0 && modules_o_total == 0 {
        let ir_mods = directory.join("ir-modules");
        if let Ok(entries) = fs::read_dir(&ir_mods) {
            for ent in entries.flatten() {
                let p = ent.path();
                let Ok(m) = ent.metadata() else {
                    continue;
                };
                if !m.is_file() {
                    continue;
                }
                match p.extension().and_then(|s| s.to_str()) {
                    Some("ll") => {
                        modules_ir_total = modules_ir_total.saturating_add(m.len());
                    }
                    Some("o") => {
                        modules_o_total = modules_o_total.saturating_add(m.len());
                    }
                    _ => {}
                }
            }
        }
    }
    if modules_ir_total > 0 {
        map.insert("modules_ir_total".into(), Json::Int(modules_ir_total as i128));
    }
    if modules_o_total > 0 {
        map.insert("modules_o_total".into(), Json::Int(modules_o_total as i128));
    }
    map
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GiB", b / GIB)
    } else if b >= MIB {
        format!("{:.1} MiB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn find_stage_baseline<'a>(baseline: &'a Json, stage: u32) -> Option<&'a Json> {
    let key = format!("stage{stage}");
    if let Some(entry) = baseline.get(&key) {
        return Some(entry);
    }
    if let Some(stages) = baseline.get("stages") {
        if let Some(entry) = stages.get(&key).or_else(|| stages.get(&stage.to_string())) {
            return Some(entry);
        }
    }
    if baseline.get_i64("stage") == Some(stage as i64) {
        return Some(baseline);
    }
    None
}

// CPU and wait4 RSS depend on the machine and build configuration. Keep
// artifact comparisons on the canonical stage even when these totals differ.
fn performance_totals<'a>(stage: u32, telemetry: &Json, baseline: &'a Json) -> Option<&'a Json> {
    let host = telemetry.get("host")?.as_object()?;
    let config = telemetry.get("config")?.as_object()?;
    let profiles = baseline.get("performance_profiles")?.as_array()?;
    profiles.iter().find_map(|profile| {
        if profile.get_u64("stage")? != u64::from(stage)
            || profile.get("host")?.as_object()? != host
            || profile.get("config")?.as_object()? != config
        {
            return None;
        }
        let totals = profile.get("totals")?;
        // An incomplete profile must not disable either regression check.
        totals.get_u64("sys_cpu_ms")?;
        if totals.get_u64("user_cpu_ms")? == 0 || totals.get_u64("peak_rss_bytes")? == 0 {
            return None;
        }
        Some(totals)
    })
}

pub fn check_telemetry_warnings(stage: u32, telemetry: &Json, baseline_doc: &Json) -> Vec<String> {
    const MAX_FN_LIMIT: u64 = 5 * 1024 * 1024;
    let mut warnings = Vec::new();
    let Some(base) = find_stage_baseline(baseline_doc, stage) else {
        return warnings;
    };

    if let Some(ir_stats) = telemetry.get("ir_stats") {
        let max_fn = ir_stats.get_u64("max_fn_bytes").unwrap_or(0);
        if max_fn > MAX_FN_LIMIT {
            let fn_name = ir_stats.get_str("max_fn_name").unwrap_or("");
            warnings.push(format!(
                "telemetry WARNING: stage{stage} ir_stats.max_fn_bytes ({} / {}) exceeds 5 MiB limit (fn `{fn_name}`)",
                max_fn,
                format_bytes(max_fn)
            ));
        }
    }

    let cur_arts = telemetry.get("artifacts_bytes");
    let base_arts = base.get("artifacts_bytes");
    if let (Some(ca), Some(ba)) = (cur_arts, base_arts) {
        for key in [
            "compiler.ll",
            "cinch.ll",
            "modules_ir_total",
            "base.cpk",
            "compiler.ll.cpk",
        ] {
            if let (Some(cur), Some(prev)) = (ca.get_u64(key), ba.get_u64(key)) {
                if prev > 0 && (cur as f64) > (prev as f64) * 1.25 {
                    let pct = ((cur as f64 / prev as f64) - 1.0) * 100.0;
                    warnings.push(format!(
                        "telemetry WARNING: stage{stage} artifacts_bytes[\"{key}\"] grew +{pct:.1}% ({} -> {}, limit +25%)",
                        format_bytes(prev),
                        format_bytes(cur)
                    ));
                }
            }
        }
    }

    let totals = performance_totals(stage, telemetry, baseline_doc).or_else(|| base.get("totals"));
    if let (Some(ct), Some(bt)) = (telemetry.get("totals"), totals) {
        if let (Some(cur_rss), Some(base_rss)) =
            (ct.get_u64("peak_rss_bytes"), bt.get_u64("peak_rss_bytes"))
        {
            if base_rss > 0 && (cur_rss as f64) > (base_rss as f64) * 1.30 {
                let pct = ((cur_rss as f64 / base_rss as f64) - 1.0) * 100.0;
                warnings.push(format!(
                    "telemetry WARNING: stage{stage} peak_rss_bytes grew +{pct:.1}% ({} -> {}, limit +30%)",
                    format_bytes(base_rss),
                    format_bytes(cur_rss)
                ));
            }
        }
        let cur_cpu = ct.get_u64("user_cpu_ms").unwrap_or(0)
            + ct.get_u64("sys_cpu_ms").unwrap_or(0);
        let base_cpu = bt.get_u64("user_cpu_ms").unwrap_or(0)
            + bt.get_u64("sys_cpu_ms").unwrap_or(0);
        if base_cpu > 0 && (cur_cpu as f64) > (base_cpu as f64) * 1.20 {
            let pct = ((cur_cpu as f64 / base_cpu as f64) - 1.0) * 100.0;
            warnings.push(format!(
                "telemetry WARNING: stage{stage} total CPU grew +{pct:.1}% ({:.1}s -> {:.1}s, limit +20%)",
                base_cpu as f64 / 1000.0,
                cur_cpu as f64 / 1000.0
            ));
        }
    }

    warnings
}

impl BootstrapContext {
    #[allow(clippy::too_many_arguments)]
    pub fn emit_stage_telemetry(
        &self,
        stage: u32,
        directory: &Path,
        stage_wall_ms: u64,
        steps: &[StepTelemetry],
        pgo_on: bool,
        opt_level: i32,
        log: &Path,
    ) -> Result<Json, String> {
        self.emit_stage_telemetry_inner(
            stage,
            directory,
            stage_wall_ms,
            steps,
            pgo_on,
            opt_level,
            log,
            0,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_stage_telemetry_inner(
        &self,
        stage: u32,
        directory: &Path,
        stage_wall_ms: u64,
        steps: &[StepTelemetry],
        pgo_on: bool,
        opt_level: i32,
        log: &Path,
        extra_pgo_mismatches: u64,
    ) -> Result<Json, String> {
        let ts = sys::utc_timestamp_now();
        let mut host_map = self.host.as_object().cloned().unwrap_or_default();
        host_map.insert("cores".into(), Json::Int(sys::cpu_count() as i128));
        let mut settings = vec![
            ("jobs", Json::Int(self.jobs as i128)),
            ("shards", Json::Int(self.shards as i128)),
            ("pgo", Json::Bool(pgo_on)),
            ("opt_level", Json::Int(opt_level as i128)),
        ];
        // The changed-source probe is built by Stage 2, so it also reports
        // stage=3. Keep it separate from an ordinary unoptimized Stage 3.
        if directory == self.changed_source_directory() {
            settings.push(("workload", Json::Str("changed-source".into())));
        }
        let config = json::obj(settings);
        let user_cpu_ms: u64 = steps.iter().map(|s| s.user_cpu_ms).sum();
        let sys_cpu_ms: u64 = steps.iter().map(|s| s.sys_cpu_ms).sum();
        let peak_rss_bytes: u64 = steps.iter().map(|s| s.max_rss_bytes).max().unwrap_or(0);
        let totals = json::obj([
            ("wall_ms", Json::Int(stage_wall_ms as i128)),
            ("user_cpu_ms", Json::Int(user_cpu_ms as i128)),
            ("sys_cpu_ms", Json::Int(sys_cpu_ms as i128)),
            ("peak_rss_bytes", Json::Int(peak_rss_bytes as i128)),
        ]);
        let steps_json = Json::Array(steps.iter().map(StepTelemetry::to_json).collect());
        let artifacts_map = collect_artifacts_bytes(directory);
        let artifacts_bytes = Json::Object(artifacts_map.clone());
        let ir_files = collect_stage_ir_files(directory);
        let mut ir_stats_struct = scan_ir_stats_files(&ir_files, log);
        ir_stats_struct.pgo_hash_mismatch_warnings = ir_stats_struct
            .pgo_hash_mismatch_warnings
            .saturating_add(extra_pgo_mismatches);
        if pgo_on
            && self.pgo_reuse
            && ir_stats_struct.pgo_hash_mismatch_warnings > PGO_MISMATCH_WARN_THRESHOLD
        {
            eprintln!(
                "pgo: stage{stage} saw {} function hash mismatches with reused profile (threshold {PGO_MISMATCH_WARN_THRESHOLD}); run with --retrain-pgo to refresh",
                ir_stats_struct.pgo_hash_mismatch_warnings
            );
        }
        let ir_stats = ir_stats_struct.to_json();
        let telemetry = json::obj([
            ("schema", Json::Int(1)),
            ("stage", Json::Int(stage as i128)),
            ("timestamp_utc", Json::Str(ts.clone())),
            ("host", Json::Object(host_map)),
            ("config", config),
            ("totals", totals.clone()),
            ("steps", steps_json),
            ("artifacts_bytes", artifacts_bytes.clone()),
            ("ir_stats", ir_stats.clone()),
        ]);
        write_json(&directory.join("telemetry.json"), &telemetry)?;

        let jsonl_row = json::obj([
            ("schema", Json::Int(1)),
            ("stage", Json::Int(stage as i128)),
            ("timestamp_utc", Json::Str(ts)),
            ("totals", totals),
            ("artifacts_bytes", artifacts_bytes),
            ("ir_stats", ir_stats),
        ]);
        fs::create_dir_all(&self.build)
            .map_err(|e| format!("create {}: {e}", self.build.display()))?;
        let jsonl_path = self.build.join("telemetry.jsonl");
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&jsonl_path)
            .map_err(|e| format!("open {}: {e}", jsonl_path.display()))?;
        writeln!(f, "{}", jsonl_row.to_canonical())
            .map_err(|e| format!("write {}: {e}", jsonl_path.display()))?;

        let ll_bytes = artifacts_map
            .get("compiler.ll")
            .or_else(|| artifacts_map.get("cinch.ll"))
            .or_else(|| artifacts_map.get("modules_ir_total"))
            .and_then(Json::as_u64)
            .unwrap_or(0);
        let cpk_bytes = artifacts_map
            .get("compiler.ll.cpk")
            .or_else(|| artifacts_map.get("base.cpk"))
            .and_then(Json::as_u64)
            .unwrap_or(0);
        let bin_bytes = artifacts_map
            .get("cinch")
            .and_then(Json::as_u64)
            .unwrap_or(0);
        let wall_s = stage_wall_ms as f64 / 1000.0;
        let cpu_s = (user_cpu_ms + sys_cpu_ms) as f64 / 1000.0;
        println!(
            "stage{stage} telemetry: wall {wall_s:.1}s | cpu {cpu_s:.1}s | rss {} | ll {} | cpk {} | bin {}",
            format_bytes(peak_rss_bytes),
            format_bytes(ll_bytes),
            format_bytes(cpk_bytes),
            format_bytes(bin_bytes),
        );

        let baseline_path = self
            .root
            .join("compiler/evidence/other/bootstrap-telemetry-baseline.json");
        if baseline_path.is_file() {
            let baseline_doc = read_json(&baseline_path);
            for warn in check_telemetry_warnings(stage, &telemetry, &baseline_doc) {
                eprintln!("{warn}");
            }
        }
        Ok(telemetry)
    }
}

#[cfg(test)]
mod telemetry_tests {
    use super::*;

    #[test]
    fn utc_epoch_formats_iso8601() {
        assert_eq!(sys::format_utc_epoch(0), "1970-01-01T00:00:00Z");
        assert_eq!(sys::format_utc_epoch(1_796_290_477), "2026-12-03T09:34:37Z");
    }

    #[test]
    fn scan_ir_stats_counts_defines_globals_max_fn_and_pgo_warnings() {
        let dir = sys::TempDir::new("telemetry-ir-").unwrap();
        let ir = dir.path().join("compiler.ll");
        let log = dir.path().join("build.log");
        let small_body = "  ret i64 0\n";
        let big_body = "  %1 = add i64 1, 2\n".repeat(10);
        let ir_text = format!(
            "@g1 = private constant [2 x i8] c\"a\\00\"\n\
             @g2 = private constant [2 x i8] c\"b\\00\"\n\
             define fastcc i64 @\"Foo.small\"(i64 %0) {{\n\
             {small_body}\
             }}\n\
             define internal i64 @\"Foo.big\"(i64 %0) {{\n\
             {big_body}\
             }}\n"
        );
        fs::write(&ir, &ir_text).unwrap();
        fs::write(
            &log,
            "warning: function control flow change detected (hash mismatch)\n\
             ordinary line\n\
             warning: function control flow change detected (hash mismatch)\n",
        )
        .unwrap();

        let stats = scan_ir_stats(Some(&ir), &log);
        assert_eq!(stats.define_count, 2);
        assert_eq!(stats.global_count, 2);
        assert_eq!(stats.max_fn_name, "Foo.big");
        assert!(stats.max_fn_bytes > 180);
        assert_eq!(stats.pgo_hash_mismatch_warnings, 2);
    }

    #[test]
    fn wait4_captures_usage_for_subprocess() {
        let dir = sys::TempDir::new("telemetry-wait4-").unwrap();
        let log = dir.path().join("cmd.log");
        let cmd = vec!["/bin/sh".into(), "-c".into(), "echo hello".into()];
        let usage = run_subprocess_measured(&cmd, dir.path(), &log, false, None).unwrap();
        assert_eq!(usage.exit_code, 0);
        assert!(usage.max_rss_bytes > 0);
        assert_eq!(fs::read_to_string(&log).unwrap().trim(), "hello");
    }

    #[test]
    fn threshold_warnings_fire_for_regressions() {
        let baseline = json::obj([(
            "stage3",
            json::obj([
                (
                    "totals",
                    json::obj([
                        ("user_cpu_ms", Json::Int(100_000)),
                        ("sys_cpu_ms", Json::Int(10_000)),
                        ("peak_rss_bytes", Json::Int(1_000_000_000)),
                    ]),
                ),
                (
                    "artifacts_bytes",
                    json::obj([
                        ("compiler.ll", Json::Int(80_000_000)),
                        ("compiler.ll.cpk", Json::Int(20_000_000)),
                    ]),
                ),
            ]),
        )]);
        let current = json::obj([
            (
                "totals",
                json::obj([
                    ("user_cpu_ms", Json::Int(130_000)),
                    ("sys_cpu_ms", Json::Int(15_000)),
                    ("peak_rss_bytes", Json::Int(1_400_000_000)),
                ]),
            ),
            (
                "artifacts_bytes",
                json::obj([
                    ("compiler.ll", Json::Int(110_000_000)),
                    ("compiler.ll.cpk", Json::Int(30_000_000)),
                ]),
            ),
            (
                "ir_stats",
                json::obj([
                    ("max_fn_bytes", Json::Int(6_000_000)),
                    ("max_fn_name", Json::Str("bad_fn".into())),
                ]),
            ),
        ]);
        let warnings = check_telemetry_warnings(3, &current, &baseline);
        assert_eq!(warnings.len(), 5);
        assert!(warnings.iter().any(|w| w.contains("max_fn_bytes")));
        assert!(warnings.iter().any(|w| w.contains("compiler.ll\"")));
        assert!(warnings.iter().any(|w| w.contains("compiler.ll.cpk\"")));
        assert!(warnings.iter().any(|w| w.contains("peak_rss_bytes")));
        assert!(warnings.iter().any(|w| w.contains("total CPU")));
    }

    #[test]
    fn performance_profiles_only_replace_matching_stage_cpu_and_rss() {
        let baseline = r#"{
            "stage2": {"totals": {"user_cpu_ms": 100, "peak_rss_bytes": 100}},
            "stage3": {"totals": {"user_cpu_ms": 100, "peak_rss_bytes": 100},
                       "artifacts_bytes": {"base.cpk": 100}},
            "performance_profiles": [{
                "host": {"system": "Linux", "cores": 4},
                "config": {"jobs": 2, "pgo": true},
                "stage": 3, "totals": {"user_cpu_ms": 190, "sys_cpu_ms": 10, "peak_rss_bytes": 200}
            }]
        }"#;
        let current = r#"{
            "host": {"system": "Linux", "cores": 4}, "config": {"jobs": 2, "pgo": true},
            "totals": {"user_cpu_ms": 230, "sys_cpu_ms": 10, "peak_rss_bytes": 260},
            "artifacts_bytes": {"base.cpk": 126}, "ir_stats": {"max_fn_bytes": 5242881}
        }"#;
        let check = |stage, report: &str, reference: &str| {
            check_telemetry_warnings(
                stage,
                &json::parse(report).unwrap(),
                &json::parse(reference).unwrap(),
            )
        };
        // At exactly +20% CPU and +30% RSS, only the artifact and function warn.
        let warnings = check(3, current, baseline);
        assert_eq!(warnings.len(), 2);
        assert!(warnings.iter().any(|w| w.contains("base.cpk")));
        assert!(warnings.iter().any(|w| w.contains("max_fn_bytes")));
        assert_eq!(check(2, current, baseline).len(), 3);
        for report in [
            current.replace("Linux", "Darwin"),
            current.replace("true", "false"),
            current.replace("config", "missing"),
            current.replace("230", "231").replace("260", "261"),
        ] {
            let warnings = check(3, &report, baseline);
            assert!(warnings.iter().any(|w| w.contains("total CPU")));
            assert!(warnings.iter().any(|w| w.contains("peak_rss_bytes")));
        }
        let incomplete = baseline.replace("200", "null");
        assert_eq!(check(3, current, &incomplete).len(), 4);
    }

    #[test]
    fn emit_stage_telemetry_writes_json_and_jsonl_without_touching_stage_json() {
        let dir = sys::TempDir::new("telemetry-emit-").unwrap();
        let build = dir.path().join("build/bootstrap");
        let stage_dir = build.join("stage3");
        fs::create_dir_all(&stage_dir).unwrap();
        let stage_json_path = stage_dir.join("stage.json");
        fs::write(&stage_json_path, "{\"status\":\"built\",\"inputs\":{}}\n").unwrap();
        fs::write(stage_dir.join("cinch"), b"12345").unwrap();
        fs::write(stage_dir.join("compiler.ll"), b"@g = global i64 0\ndefine i64 @f() {\n  ret i64 0\n}\n").unwrap();
        fs::write(stage_dir.join("base.cpk"), b"123").unwrap();
        fs::write(stage_dir.join("compiler.ll.cpk"), b"1234").unwrap();
        fs::write(stage_dir.join("compiler.shard0.o"), b"12").unwrap();
        let log = stage_dir.join("build.log");
        fs::write(&log, "").unwrap();

        let mut ctx = BootstrapContext::from_env();
        ctx.root = dir.path().to_path_buf();
        ctx.build = build.clone();
        let steps = vec![StepTelemetry {
            name: "emit_ir_with_interfaces".into(),
            argv0: "stage2/cinch".into(),
            wall_ms: 1200,
            user_cpu_ms: 900,
            sys_cpu_ms: 100,
            max_rss_bytes: 65536,
            exit_code: 0,
        }];
        ctx.emit_stage_telemetry(3, &stage_dir, 1250, &steps, true, 2, &log)
            .unwrap();

        assert_eq!(
            fs::read_to_string(&stage_json_path).unwrap(),
            "{\"status\":\"built\",\"inputs\":{}}\n"
        );
        let tele = read_json(&stage_dir.join("telemetry.json"));
        assert_eq!(tele.get_i64("schema"), Some(1));
        assert_eq!(tele.get_i64("stage"), Some(3));
        assert_eq!(
            tele.get("totals").and_then(|t| t.get_u64("user_cpu_ms")),
            Some(900)
        );
        assert_eq!(
            tele.get("artifacts_bytes")
                .and_then(|a| a.get_u64("compiler.shard0.o")),
            Some(2)
        );
        assert_eq!(
            tele.get("ir_stats").and_then(|i| i.get_u64("define_count")),
            Some(1)
        );
        let jsonl = fs::read_to_string(build.join("telemetry.jsonl")).unwrap();
        assert_eq!(jsonl.lines().count(), 1);
        assert!(tele.get("config").unwrap().get("workload").is_none());
        let probe = ctx.changed_source_directory();
        fs::create_dir_all(&probe).unwrap();
        let report = ctx.emit_stage_telemetry(3, &probe, 1250, &steps, false, 0, &log).unwrap();
        assert_eq!(
            report.get("config").unwrap().get_str("workload"),
            Some("changed-source")
        );
    }

    #[test]
    fn emit_stage_telemetry_aggregates_per_module_ir_and_objects() {
        let dir = sys::TempDir::new("telemetry-per-mod-").unwrap();
        let build = dir.path().join("build/bootstrap");
        let stage2 = build.join("stage2");
        let mod_a = stage2.join("modules/alpha");
        let mod_main = stage2.join("modules/Main");
        fs::create_dir_all(mod_a.join("objects.bk1")).unwrap();
        fs::create_dir_all(&mod_main).unwrap();

        let ir_a = "@ga = global i64 0\ndefine i64 @\"alpha.big\"() {\n  %1 = add i64 1, 2\n  %2 = add i64 %1, 3\n  ret i64 %2\n}\n";
        let ir_main = "@gm = global i64 1\ndefine i64 @main() {\n  ret i64 0\n}\n";
        fs::write(mod_a.join("unit.ll"), ir_a).unwrap();
        fs::write(mod_a.join("objects.bk1/unit.shard0.o"), vec![0u8; 321]).unwrap();
        fs::write(mod_main.join("main.ll"), ir_main).unwrap();
        fs::write(stage2.join("cinch"), vec![0u8; 500]).unwrap();
        let log = stage2.join("build.log");
        fs::write(&log, "").unwrap();

        let mut ctx = BootstrapContext::from_env();
        ctx.root = dir.path().to_path_buf();
        ctx.build = build.clone();
        let steps = vec![
            StepTelemetry {
                name: "module_frontend".into(),
                argv0: "stage1/cinch".into(),
                wall_ms: 400,
                user_cpu_ms: 300,
                sys_cpu_ms: 50,
                max_rss_bytes: 128_000,
                exit_code: 0,
            },
            StepTelemetry {
                name: "module_clang".into(),
                argv0: "clang".into(),
                wall_ms: 600,
                user_cpu_ms: 500,
                sys_cpu_ms: 40,
                max_rss_bytes: 256_000,
                exit_code: 0,
            },
        ];
        ctx.emit_stage_telemetry_inner(2, &stage2, 1000, &steps, true, 2, &log, 3)
            .unwrap();

        let tele = read_json(&stage2.join("telemetry.json"));
        assert_eq!(
            tele.get("totals").and_then(|t| t.get_u64("user_cpu_ms")),
            Some(800)
        );
        assert_eq!(
            tele.get("totals").and_then(|t| t.get_u64("peak_rss_bytes")),
            Some(256_000)
        );
        assert_eq!(
            tele.get("artifacts_bytes")
                .and_then(|a| a.get_u64("modules_ir_total")),
            Some((ir_a.len() + ir_main.len()) as u64)
        );
        assert_eq!(
            tele.get("artifacts_bytes")
                .and_then(|a| a.get_u64("modules_o_total")),
            Some(321)
        );
        let ir = tele.get("ir_stats").unwrap();
        assert_eq!(ir.get_u64("define_count"), Some(2));
        assert_eq!(ir.get_u64("global_count"), Some(2));
        assert_eq!(ir.get_str("max_fn_name"), Some("alpha.big"));
        assert_eq!(ir.get_u64("pgo_hash_mismatch_warnings"), Some(3));

        // Also check Stage 1 `ir-modules/` layout.
        let stage1 = build.join("stage1");
        let ir_mods = stage1.join("ir-modules");
        fs::create_dir_all(&ir_mods).unwrap();
        fs::write(ir_mods.join("A.ll"), ir_a).unwrap();
        fs::write(ir_mods.join("A.o"), vec![0u8; 111]).unwrap();
        let arts1 = collect_artifacts_bytes(&stage1);
        assert_eq!(arts1.get("modules_ir_total").and_then(Json::as_u64), Some(ir_a.len() as u64));
        assert_eq!(arts1.get("modules_o_total").and_then(Json::as_u64), Some(111));
        assert_eq!(collect_stage_ir_files(&stage1), vec![ir_mods.join("A.ll")]);
    }

    #[test]
    fn only_the_old_seed_reads_the_conservative_declarations() {
        let mut ctx = BootstrapContext::from_env();
        ctx.override_build_seed = None;
        ctx.override_seed_inputs = Some(json::obj([(
            "revision",
            Json::Str("7237ff5e06d7a302b7eae4e3134f988bcdb3df22".into()),
        )]));
        let path = "cinch/core/syntax.cinch";
        let sources = BTreeMap::from([(
            path.to_owned(),
            b"fold-explicit-terms-extra:\n  fold-explicit-terms:\nfold-explicit-terms:\n".to_vec(),
        )]);
        ctx.frozen_sources = Some(sources.clone());
        let seed_view = ctx.stage_sources(1, None).unwrap();
        assert_eq!(
            seed_view[path],
            b"fold-explicit-terms-extra:\n  fold-explicit-terms:\n#[diverges]\nfold-explicit-terms:\n"
        );
        assert_ne!(source_hash(&seed_view), source_hash(&sources));
        for stage in [2, 3] {
            assert_eq!(ctx.stage_sources(stage, None).unwrap(), sources);
        }
        ctx.override_build_seed = Some("custom-seed".into());
        assert_eq!(ctx.stage_sources(1, None).unwrap(), sources);
        ctx.override_build_seed = None;
        ctx.override_seed_inputs = Some(json::obj([("revision", Json::Str("new".into()))]));
        assert_eq!(ctx.stage_sources(1, None).unwrap(), sources);
    }

    #[test]
    fn stage1_uses_the_seed_snapshot_unless_overridden() {
        let temp = sys::TempDir::new("stage1-prelude-").unwrap();
        let mut ctx = BootstrapContext::from_env();
        ctx.build = temp.path().join("build");
        ctx.root = temp.path().join("checkout");
        ctx.override_build_seed = None;
        let lock = json::obj([("revision", Json::Str("test".into()))]);
        let id = sha256::digest(lock.to_python_default().as_bytes());
        ctx.override_seed_inputs = Some(lock);
        let pinned = ctx.build.join("seed-sources").join(id).join(BASE_LIBRARY_TREE);
        let current = ctx.root.join(BASE_LIBRARY_TREE);
        let mut vars = BTreeMap::new();
        fs::create_dir_all(&current).unwrap();
        fs::write(current.join("package.toml"), "schema = 2").unwrap();
        assert!(ctx.stage1_prelude(&vars).is_err());
        fs::create_dir_all(&pinned).unwrap();
        fs::write(pinned.join("package.toml"), "schema = 2").unwrap();
        assert_eq!(ctx.stage1_prelude(&vars).unwrap(), pinned);
        vars.insert("CINCH_STDLIB".into(), current.to_string_lossy().into_owned());
        assert_eq!(ctx.stage1_prelude(&vars).unwrap(), sys::resolve_path(&current));
        vars.insert("CINCH_BASE".into(), pinned.to_string_lossy().into_owned());
        assert_eq!(ctx.stage1_prelude(&vars).unwrap(), sys::resolve_path(&pinned));
        ctx.override_build_seed = Some(temp.path().join("custom-seed"));
        assert_eq!(ctx.stage1_prelude(&BTreeMap::new()).unwrap(), current);
    }

    #[test]
    fn base_prelude_hash_invalidates_on_module_or_facade_edit() {
        let dir = sys::TempDir::new("base-prelude-hash-").unwrap();
        let prelude = dir.path().join("packages/stdlib");
        fs::create_dir_all(prelude.join("data")).unwrap();
        fs::write(
            prelude.join("package.toml"),
            "schema = 2\nname = \"cinch/stdlib\"\nmodules = [{ path = \"data/core.cinch\" }]\n",
        )
        .unwrap();
        fs::write(prelude.join("data/core.cinch"), "x: Int\nx = 0\n").unwrap();
        fs::write(prelude.join("Prelude.cinch"), "main: Int\nmain = 0\n").unwrap();

        let h1 = base_prelude_hash(dir.path()).unwrap().expect("hash present");
        let h1_again = base_prelude_hash(dir.path()).unwrap().unwrap();
        assert_eq!(h1, h1_again);

        // Editing a listed module changes the hash.
        fs::write(
            prelude.join("data/core.cinch"),
            "x: Int\nx = 1\n",
        )
        .unwrap();
        let h2 = base_prelude_hash(dir.path()).unwrap().unwrap();
        assert_ne!(h1, h2);

        // Editing Prelude.cinch also changes the hash.
        fs::write(
            prelude.join("Prelude.cinch"),
            "import data/core\nmain: Int\nmain = x\n",
        )
        .unwrap();
        let h3 = base_prelude_hash(dir.path()).unwrap().unwrap();
        assert_ne!(h2, h3);

        // Real repo tree also hashes cleanly.
        let repo_root = sys::find_repo_root();
        let repo_hash = base_prelude_hash(&repo_root).unwrap();
        assert!(repo_hash.is_some());
    }
}
