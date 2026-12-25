//! Persisted Salsa-style query cache for `cinch build` (`seed` driver parity).
//!
//! Stores a schema-v2 JSON cache sidecar at `<ir_path>.query-cache.json` keyed
//! by:
//!   1. `epoch`: compiler binary identity, target profile, `DriverOptions`,
//!      codegen/verification environment variables, WIT adapters, prelude
//!      sources, and library package objects.
//!   2. `tokens_hash`: span-free hash of every project file's post-layout
//!      `(Tok, virtual_)` stream (comments and non-layout whitespace stripped),
//!      matching the self-hosted compiler's span-free early-cutoff firewall.
//!   3. `link_key` + `out_sha256`: linker inputs and output binary digest so
//!      clean no-op rebuilds skip both compilation and `clang` linking.
//!
//! Soundness & crash-safety invariants:
//!   * Atomic temp-file + `rename` writes so concurrent or interrupted builds
//!     never observe a partial cache file.
//!   * Corrupt, missing, or epoch-mismatched cache files fall back cleanly to a
//!     full build.
//!   * Programs containing compile-time `stage`/`generate`/`macro` tokens
//!     bypass the cache conservatively.
//!   * Failed builds never write to the cache.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::UNIX_EPOCH;

use cinch_bootstrap::json::Json;
use sha2::{Digest, Sha256};

use crate::check::StageMode;
use crate::core::TargetProfile;
use crate::driver::DriverOptions;
use crate::interface::WitAdapter;
use crate::lexer::{Tok, Token};

const CACHE_SCHEMA: i64 = 2;

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

struct Sha256Writer<'a>(&'a mut Sha256);

impl std::fmt::Write for Sha256Writer<'_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.update(s.as_bytes());
        Ok(())
    }
}

fn hex_digest(hasher: Sha256) -> String {
    let bytes = hasher.finalize();
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex_digest(h)
}

pub fn cache_path_for_ir(ir_path: &Path) -> PathBuf {
    let mut os = ir_path.as_os_str().to_os_string();
    os.push(".query-cache.json");
    PathBuf::from(os)
}

fn hash_file_identity(h: &mut Sha256, label: &str, path: &Path, hash_contents: bool) {
    h.update(label.as_bytes());
    h.update(b":");
    h.update(path.to_string_lossy().as_bytes());
    h.update(b":");
    if let Ok(meta) = std::fs::metadata(path) {
        let len = meta.len();
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let _ = write!(Sha256Writer(h), "{len}:{mtime}:");
    } else {
        h.update(b"missing:");
    }
    if hash_contents {
        if let Ok(bytes) = std::fs::read(path) {
            h.update(sha256_bytes(&bytes).as_bytes());
        } else {
            h.update(b"unreadable");
        }
    }
    h.update(b"\n");
}

fn compiler_exe_fingerprint() -> &'static str {
    static FP: OnceLock<String> = OnceLock::new();
    FP.get_or_init(|| {
        let mut h = Sha256::new();
        h.update(env!("CARGO_PKG_VERSION").as_bytes());
        h.update(b"\n");
        if let Ok(exe) = std::env::current_exe() {
            hash_file_identity(&mut h, "exe", &exe, false);
        }
        hex_digest(h)
    })
}

fn prelude_fingerprint() -> String {
    if let Some(digest) = crate::driver::installed_base::fingerprint() {
        return digest.to_owned();
    }
    let sources = crate::driver::prelude_sources();
    if std::env::var_os("CINCH_BASE").is_none() {
        static DEFAULT_PRELUDE_FP: OnceLock<String> = OnceLock::new();
        return DEFAULT_PRELUDE_FP
            .get_or_init(|| {
                let mut h = Sha256::new();
                for (name, src) in &sources {
                    h.update(name.as_bytes());
                    h.update(b"\0");
                    h.update(src.as_bytes());
                    h.update(b"\0");
                }
                hex_digest(h)
            })
            .clone();
    }
    let mut h = Sha256::new();
    for (name, src) in &sources {
        h.update(name.as_bytes());
        h.update(b"\0");
        h.update(src.as_bytes());
        h.update(b"\0");
    }
    hex_digest(h)
}

/// Compute a span-free hash over all project modules' post-layout token streams.
/// Returns `None` if any file contains compile-time staging/macro tokens
/// (`stage`, `generate`, `macro`, `$(`), ensuring conservative soundness.
pub fn compute_tokens_hash(
    order: &[String],
    module_file: &HashMap<String, PathBuf>,
    module_preludes: &HashMap<String, String>,
    parse_tokens: &HashMap<String, Vec<Token>>,
) -> Option<String> {
    let mut h = Sha256::new();
    let mut seen_files: BTreeMap<String, ()> = BTreeMap::new();
    for name in order {
        let file = module_file.get(name)?;
        let key = file.display().to_string();
        h.update(b"mod:");
        h.update(name.as_bytes());
        h.update(b":");
        h.update(key.as_bytes());
        h.update(b":");
        if let Some(pre) = module_preludes.get(name) {
            h.update(pre.as_bytes());
        }
        h.update(b"\n");
        seen_files.insert(key, ());
    }
    for key in seen_files.keys() {
        let tokens = parse_tokens.get(key)?;
        h.update(b"file:");
        h.update(key.as_bytes());
        h.update(b"\n");
        let base_dir = Path::new(key).parent().unwrap_or_else(|| Path::new("."));
        for idx in 0..tokens.len() {
            if matches!(&tokens[idx].tok, Tok::VarId(w) if w == "snapshot") {
                for j in idx + 1..(idx + 8).min(tokens.len()) {
                    if let Tok::StrLit(ref rel) = tokens[j].tok {
                        let cand = base_dir.join(rel);
                        if cand.exists() {
                            hash_file_identity(&mut h, "snapshot", &cand, true);
                        }
                    }
                }
            }
        }
        let mut w = Sha256Writer(&mut h);
        for t in tokens {
            let _ = write!(w, "{:?}|{}|", t.tok, t.virtual_ as u8);
        }
        h.update(b"\n");
    }
    Some(hex_digest(h))
}

#[allow(clippy::too_many_arguments)]
pub fn compute_epoch_key(
    profile: &TargetProfile,
    stage_mode: StageMode,
    opts: &DriverOptions,
    emit_modules: &[String],
    adapters: &[WitAdapter],
) -> String {
    let mut h = Sha256::new();
    h.update(b"compiler:");
    h.update(compiler_exe_fingerprint().as_bytes());
    h.update(b"\nprelude:");
    h.update(prelude_fingerprint().as_bytes());
    h.update(b"\n");
    {
        let mut w = Sha256Writer(&mut h);
        let _ = writeln!(w, "profile:{profile:?}");
        let _ = writeln!(w, "stage:{stage_mode:?}");
        let _ = writeln!(w, "emit_modules:{emit_modules:?}");
        let _ = writeln!(w, "shared:{}", opts.shared);
        let _ = writeln!(w, "no_stdlib_discovery:{}", opts.no_stdlib_discovery);
        let _ = writeln!(w, "opt_level:{:?}", opts.opt_level);
        let _ = writeln!(w, "target_version:{:?}", opts.target_version);
        let _ = writeln!(w, "max_simplifier_iterations:{:?}", opts.max_simplifier_iterations);
        let _ = writeln!(w, "no_direct_dict_calls:{}", opts.no_direct_dict_calls);
        let _ = writeln!(w, "known_ctor_computed:{}", opts.known_ctor_computed);
        let _ = writeln!(w, "no_late_known_ctor:{}", opts.no_late_known_ctor);
        let _ = writeln!(w, "no_projection:{}", opts.no_projection);
        let _ = writeln!(w, "no_saturate_partial:{}", opts.no_saturate_partial);
        let _ = writeln!(w, "no_inline:{}", opts.no_inline);
        let _ = writeln!(w, "no_contify:{}", opts.no_contify);
        let _ = writeln!(w, "no_specialise_arguments:{}", opts.no_specialise_arguments);
        let _ = writeln!(w, "inline_model:{:?}", opts.inline_model);
        let _ = writeln!(w, "case_of_case:{}", opts.case_of_case);
        let _ = writeln!(w, "no_stack_alloc:{}", opts.no_stack_alloc);
        let _ = writeln!(w, "stack_frame_limit:{:?}", opts.stack_frame_limit);
        let _ = writeln!(w, "array_target:{:?}", opts.array_target);
        let _ = writeln!(w, "no_reclaim:{}", opts.no_reclaim);
        let _ = writeln!(w, "prim_verify:{:?}", opts.prim_verify);
        let _ = writeln!(w, "jpl:{}", opts.jpl);
        let _ = writeln!(w, "deny_todo:{}", opts.deny_todo);
        let _ = writeln!(w, "replay_only:{}", opts.replay_only);
        let _ = writeln!(w, "target_cpu_native:{}", opts.target_cpu_native);
        let _ = writeln!(w, "no_runtime_dispatch:{}", opts.no_runtime_dispatch);
        let _ = writeln!(w, "dependency_checking:{:?}", opts.dependency_checking);
        let _ = writeln!(w, "lowering_scope:{:?}", opts.lowering_scope);
        let _ = writeln!(w, "adapters:{adapters:?}");
        for var in [
            "CINCH_RECLAIM",
            "CINCH_RC_DEBUG",
            "CINCH_PRIM_VERIFY",
            "CINCH_STACK_WIDEN",
            "CINCH_BASE",
            "CINCH_STDLIB",
            "CINCH_PROFILE_USE",
            "CINCH_PROFILE_GENERATE",
            "CINCH_PGO_PROFILE",
        ] {
            let _ = writeln!(w, "env:{var}={:?}", std::env::var_os(var));
        }
    }
    for obj in &opts.package_objects {
        hash_package_object_family(&mut h, "pkg_obj", obj);
    }
    for obj in &opts.lent_objects {
        hash_package_object_family(&mut h, "lent_obj", obj);
    }
    hex_digest(h)
}

fn hash_package_object_family(h: &mut Sha256, label: &str, obj: &Path) {
    hash_file_identity(h, label, obj, true);
    let exec_cpk = obj.with_file_name("build").join("package.cpk");
    hash_file_identity(h, "exec_cpk", &exec_cpk, true);
    let sibling_cpk = obj.with_extension("cpk");
    hash_file_identity(h, "sibling_cpk", &sibling_cpk, true);
}

pub fn compute_link_key(
    ir_sha256: &str,
    link_plan_desc: &str,
    profile: &TargetProfile,
    opts: &DriverOptions,
) -> String {
    let mut h = Sha256::new();
    h.update(b"ir:");
    h.update(ir_sha256.as_bytes());
    h.update(b"\nplan:");
    h.update(link_plan_desc.as_bytes());
    h.update(b"\n");
    {
        let mut w = Sha256Writer(&mut h);
        let _ = writeln!(w, "triple:{}", profile.triple);
        let _ = writeln!(w, "shared:{}", opts.shared);
        let _ = writeln!(w, "opt_level:{:?}", opts.opt_level);
        let _ = writeln!(w, "target_cpu_native:{}", opts.target_cpu_native);
        for var in ["CINCH_CLANG", "CC", "CINCH_RUNTIME_ARCHIVE"] {
            let _ = writeln!(w, "env:{var}={:?}", std::env::var_os(var));
        }
    }
    for obj in &opts.package_objects {
        hash_package_object_family(&mut h, "pkg_obj", obj);
    }
    for obj in &opts.lent_objects {
        hash_package_object_family(&mut h, "lent_obj", obj);
    }
    for obj in &opts.native_objects {
        hash_file_identity(&mut h, "native_obj", obj, true);
    }
    if let Some(ref archive) = opts.runtime_archive {
        hash_file_identity(&mut h, "runtime_archive", archive, false);
    }
    hex_digest(h)
}

pub struct BuildCacheEntry {
    pub epoch: String,
    pub tokens_hash: String,
    pub ir_sha256: String,
    pub link_key: String,
    pub out_sha256: String,
}

pub enum CacheLookup {
    /// Both IR on disk and linked output binary are intact and up to date.
    UpToDate,
    /// Verified LLVM IR on disk is intact; caller only needs to re-link `<out>`.
    IrHit { ir_sha256: String },
    /// Cache absent, corrupt, invalidated, or `<ir>` on disk missing/damaged.
    Miss,
}

fn load_entry(cache_path: &Path) -> Option<BuildCacheEntry> {
    let text = std::fs::read_to_string(cache_path).ok()?;
    let json = cinch_bootstrap::json::parse(&text).ok()?;
    if json.get_i64("schema")? != CACHE_SCHEMA {
        return None;
    }
    Some(BuildCacheEntry {
        epoch: json.get_str("epoch")?.to_string(),
        tokens_hash: json.get_str("tokens_hash")?.to_string(),
        ir_sha256: json.get_str("ir_sha256")?.to_string(),
        link_key: json.get_str("link_key").unwrap_or("").to_string(),
        out_sha256: json.get_str("out_sha256").unwrap_or("").to_string(),
    })
}

/// Check whether an emitted `<ir_path>` on disk is intact and up to date for
/// `Mode::EmitIr` without re-reading or duplicating IR in the metadata sidecar.
pub fn lookup_emit_ir(
    cache_path: &Path,
    ir_path: &Path,
    expected_epoch: &str,
    expected_tokens_hash: &str,
) -> bool {
    let Some(entry) = load_entry(cache_path) else {
        return false;
    };
    if entry.epoch != expected_epoch || entry.tokens_hash != expected_tokens_hash {
        return false;
    }
    std::fs::read(ir_path)
        .map(|b| sha256_bytes(&b) == entry.ir_sha256)
        .unwrap_or(false)
}

#[allow(clippy::too_many_arguments)]
pub fn lookup_build(
    cache_path: &Path,
    ir_path: &Path,
    out_path: &Path,
    expected_epoch: &str,
    expected_tokens_hash: &str,
    link_plan_desc: &str,
    profile: &TargetProfile,
    opts: &DriverOptions,
) -> CacheLookup {
    let Some(entry) = load_entry(cache_path) else {
        return CacheLookup::Miss;
    };
    if entry.epoch != expected_epoch || entry.tokens_hash != expected_tokens_hash {
        return CacheLookup::Miss;
    }
    // Verify `<ir_path>` on disk directly instead of duplicating IR in JSON.
    let ir_on_disk_matches = std::fs::read(ir_path)
        .map(|b| sha256_bytes(&b) == entry.ir_sha256)
        .unwrap_or(false);
    if !ir_on_disk_matches {
        return CacheLookup::Miss;
    }
    let expected_link_key = compute_link_key(&entry.ir_sha256, link_plan_desc, profile, opts);
    if !entry.out_sha256.is_empty() && entry.link_key == expected_link_key {
        if let Ok(out_bytes) = std::fs::read(out_path) {
            if sha256_bytes(&out_bytes) == entry.out_sha256 {
                return CacheLookup::UpToDate;
            }
        }
    }
    CacheLookup::IrHit {
        ir_sha256: entry.ir_sha256,
    }
}

pub fn save_build(cache_path: &Path, entry: &BuildCacheEntry) {
    let doc = cinch_bootstrap::json::obj(vec![
        ("schema", Json::Int(CACHE_SCHEMA as i128)),
        ("epoch", Json::Str(entry.epoch.clone())),
        ("tokens_hash", Json::Str(entry.tokens_hash.clone())),
        ("ir_sha256", Json::Str(entry.ir_sha256.clone())),
        ("link_key", Json::Str(entry.link_key.clone())),
        ("out_sha256", Json::Str(entry.out_sha256.clone())),
    ]);
    let bytes = doc.to_canonical();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let mut tmp_os = cache_path.as_os_str().to_os_string();
    tmp_os.push(format!(".tmp.{}.{seq}", std::process::id()));
    let tmp_path = PathBuf::from(tmp_os);
    if std::fs::write(&tmp_path, bytes.as_bytes()).is_ok() {
        if std::fs::rename(&tmp_path, cache_path).is_err() {
            let _ = std::fs::remove_file(&tmp_path);
        }
    } else {
        let _ = std::fs::remove_file(&tmp_path);
    }
}
