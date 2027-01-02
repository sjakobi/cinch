//! Profile-guided optimization for the stage compilers (1:1 port of tooling/pgo.py).
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use crate::json::{self, Json};
use crate::sha256;
use crate::sys;

// Private LLVM function names now use the logical source_filename.
// A path-qualified profile would silently miss them on a new build.
pub const SCHEMA: i64 = 3;
pub const TOOLKIT: &[&str] = &[
    "text/lex",
    "text/scan",
    "text/parse",
    "text/builder",
    "text/string-builder",
    "data/bytes/word",
];
pub const GENERATE: &str = "-fprofile-generate";
pub const USE_FLAGS: &[&str] = &[
    "-Wno-profile-instr-out-of-date",
    "-Wno-profile-instr-unprofiled",
];

static TOOL_CACHE: Mutex<Option<(String, String)>> = Mutex::new(None);

pub fn digest(data: &[u8]) -> String {
    sha256::digest(data)
}

pub fn file_digest(path: &Path) -> Result<String, String> {
    sha256::file_hash(path).map_err(|e| format!("hash {}: {e}", path.display()))
}

/// Keep the training manifest lane-local but make its identity independent
/// of the checkout path (including Nix's randomized build directory).
pub fn workload_source(root: &Path) -> Result<(Vec<u8>, String), String> {
    training_sources(root, None)
}

// The pinned provider's interfaces are still authoritative. The self-hosted
// checker proves these loops total, so train on copies without their obsolete
// annotations. Never edit the snapshot or suppress a training diagnostic.
fn legacy_input(path: &Path, module: &str, dir: &Path) -> Result<PathBuf, String> {
    let names: &[&str] = match module {
        "text/lex" => &[
            "skip-spaces-simd", "skip-line-comment-simd", "skip-block-comment-simd",
            "scan-ident-simd", "scan-str-simd", "scan-frag-simd",
        ],
        "text/scan" => &["scan-ws-right", "chop-back", "case-loop16-lin"],
        "text/string-builder" => &["fd-write-all-span"],
        _ => return Ok(path.to_owned()),
    };
    let mut source = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    for name in names {
        let marker = format!("\n#[diverges]\n{name}:");
        if !source.contains(&marker) {
            return Err(format!("missing pinned declaration for {module}.{name}"));
        }
        source = source.replace(&marker, &format!("\n{name}:"));
    }
    let copy = dir.join(format!("{module}.cinch"));
    crate::pack_interfaces::publish(&copy, source.as_bytes())?;
    Ok(copy)
}

pub(crate) fn training_sources(root: &Path, migration: Option<&Path>) -> Result<(Vec<u8>, String), String> {
    let mut manifest = String::from("# cinch-pgo-paths\n");
    let mut identity = String::from("# cinch-pgo-paths\n");
    let library = crate::bootstrap::base_library_root(root);
    for &name in TOOLKIT {
        let relative = format!("packages/stdlib/{name}.cinch");
        let p = library.join(format!("{name}.cinch"));
        let p = match migration {
            Some(dir) => legacy_input(&p, name, dir)?,
            None => p,
        };
        let digest = file_digest(&p)?;
        manifest.push_str(&format!("{}\t{digest}\n", p.display()));
        identity.push_str(&format!("{relative}\t{digest}\n"));
    }
    Ok((manifest.into_bytes(), sha256::digest(identity.as_bytes())))
}

pub fn workload_modules() -> Vec<String> {
    let mut out: Vec<String> = TOOLKIT.iter().map(|s| (*s).to_string()).collect();
    out.push("Main".into());
    out
}

pub fn profdata_tool() -> Result<(String, String), String> {
    {
        let guard = TOOL_CACHE.lock().unwrap();
        if let Some(ref cached) = *guard {
            return Ok(cached.clone());
        }
    }
    let mut candidates: Vec<String> = Vec::new();
    if sys::host_system() == "Darwin" {
        if let Some(xcrun) = sys::which("xcrun") {
            if let Ok(out) = Command::new(xcrun).args(["-f", "llvm-profdata"]).output() {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !text.is_empty() {
                        candidates.push(text);
                    }
                }
            }
        }
    }
    let mut names = vec!["llvm-profdata".to_string()];
    for version in (14..=21).rev() {
        names.push(format!("llvm-profdata-{version}"));
    }
    for name in names {
        if let Some(found) = sys::which(&name) {
            candidates.push(found.to_string_lossy().into_owned());
        }
    }
    for candidate in candidates {
        if !sys::is_executable(Path::new(&candidate)) {
            continue;
        }
        if let Ok(banner) = Command::new(&candidate).arg("--version").output() {
            if banner.status.success() {
                let text = String::from_utf8_lossy(&banner.stdout);
                // Upstream LLVM prints its version below a generic heading.
                if !text.trim().is_empty() {
                    let result = (candidate, text.trim().to_owned());
                    let mut guard = TOOL_CACHE.lock().unwrap();
                    *guard = Some(result.clone());
                    return Ok(result);
                }
            }
        }
    }
    Err("llvm-profdata was not found; PGO needs it (xcrun llvm-profdata on macOS)".into())
}

pub fn profile_path(root: &Path, source_sha256: &str, family: &str) -> PathBuf {
    root.join(format!("{source_sha256}-{family}.profdata"))
}

pub fn load(
    root: &Path,
    source_sha256: &str,
    family: &str,
    workload_sha256: &str,
    tool_version: &str,
) -> Option<Json> {
    let path = profile_path(root, source_sha256, family);
    let json_path = path.with_extension("json");
    let text = fs::read_to_string(&json_path).ok()?;
    let record = json::parse(&text).ok()?;
    if !matches!(record, Json::Object(_)) {
        return None;
    }
    if record.get_i64("schema") != Some(SCHEMA)
        || record.get_str("source_sha256") != Some(source_sha256)
        || record.get_str("family") != Some(family)
        || record.get_str("workload_sha256") != Some(workload_sha256)
        || record.get_str("profdata_tool") != Some(tool_version)
    {
        return None;
    }
    if !path.is_file() || file_digest(&path).ok().as_deref() != record.get_str("profdata_sha256") {
        return None;
    }
    Some(record)
}

/// Find the newest valid cached profile for `(family, workload_sha256, tool_version)`,
/// regardless of `source_sha256`, so small compiler edits can reuse an existing profile
/// instead of paying the instrumented rebuild on every edit.
pub fn load_latest(
    root: &Path,
    family: &str,
    workload_sha256: &str,
    tool_version: &str,
) -> Option<Json> {
    let suffix = format!("-{family}.json");
    let entries = fs::read_dir(root).ok()?;
    let mut best: Option<(std::time::SystemTime, String, Json)> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(&suffix) || !path.is_file() {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(record) = json::parse(&text) else {
            continue;
        };
        let Some(src) = record.get_str("source_sha256") else {
            continue;
        };
        if record.get_i64("schema") != Some(SCHEMA)
            || record.get_str("family") != Some(family)
            || record.get_str("workload_sha256") != Some(workload_sha256)
            || record.get_str("profdata_tool") != Some(tool_version)
        {
            continue;
        }
        let data_path = profile_path(root, src, family);
        if !data_path.is_file()
            || file_digest(&data_path).ok().as_deref() != record.get_str("profdata_sha256")
        {
            continue;
        }
        let mtime = fs::metadata(&path)
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        let replace = match &best {
            None => true,
            Some((best_mtime, best_name, _)) => (mtime, &name) > (*best_mtime, best_name),
        };
        if replace {
            best = Some((mtime, name, record));
        }
    }
    best.map(|(_, _, record)| record)
}

pub fn train(
    compiler: &Path,
    workload: &Path,
    package: &Path,
    work: &Path,
    env: &BTreeMap<String, String>,
    log: &Path,
) -> Result<(PathBuf, f64), String> {
    let (merged, seconds, _) = train_measured(compiler, workload, package, work, env, log)?;
    Ok((merged, seconds))
}

pub fn train_measured(
    compiler: &Path,
    workload: &Path,
    package: &Path,
    work: &Path,
    env: &BTreeMap<String, String>,
    log: &Path,
) -> Result<(PathBuf, f64, sys::ProcUsage), String> {
    let (tool, _) = profdata_tool()?;
    let raw = work.join("raw");
    if raw.exists() {
        let _ = fs::remove_dir_all(&raw);
    }
    fs::create_dir_all(&raw).map_err(|e| format!("create {}: {e}", raw.display()))?;
    let output = work.join("workload.out");
    let diagnostics = work.join("workload.out.diagnostics");

    let mut process_env = env.clone();
    process_env.insert(
        "LLVM_PROFILE_FILE".into(),
        raw.join("%p-%m.profraw").to_string_lossy().into_owned(),
    );

    let workload_text = fs::read_to_string(workload).unwrap_or_default();
    let targets: Vec<PathBuf> = if let Some(rest) = workload_text.strip_prefix("# cinch-pgo-paths\n") {
        rest.lines()
            .filter_map(|line| line.split('\t').next())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .collect()
    } else {
        vec![workload.to_path_buf()]
    };

    let mut train_usage = sys::ProcUsage::default();
    let mut failure = None;
    let mut code = 0;
    let mut combined = Vec::new();
    for target in &targets {
        let _ = fs::remove_file(&diagnostics);
        let _ = fs::remove_file(&output);
        let mut cmd = Command::new(compiler);
        cmd.args([
            "--check",
            "--interfaces",
            &package.to_string_lossy(),
            &target.to_string_lossy(),
            &output.to_string_lossy(),
        ])
        .current_dir(work)
        .env_clear()
        .envs(&process_env);
        let (usage, out_buf, err_buf) = sys::run_command_output_measured(&mut cmd)
            .map_err(|e| format!("run trainer {}: {e}", compiler.display()))?;
        train_usage.wall_ms = train_usage.wall_ms.saturating_add(usage.wall_ms);
        train_usage.user_cpu_ms = train_usage.user_cpu_ms.saturating_add(usage.user_cpu_ms);
        train_usage.sys_cpu_ms = train_usage.sys_cpu_ms.saturating_add(usage.sys_cpu_ms);
        train_usage.max_rss_bytes = train_usage.max_rss_bytes.max(usage.max_rss_bytes);
        combined.extend_from_slice(&out_buf);
        combined.extend_from_slice(&err_buf);
        code = usage.exit_code;
        let report = fs::read_to_string(&diagnostics).unwrap_or_default();
        if code != 0 || !report.trim().is_empty() {
            combined.extend_from_slice(report.as_bytes());
            failure = Some(target);
            break;
        }
    }
    let seconds = train_usage.wall_ms as f64 / 1000.0;
    let output_text = String::from_utf8_lossy(&combined);

    if let Some(parent) = log.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut stream) = OpenOptions::new().create(true).append(true).open(log) {
        let _ = writeln!(stream, "pgo: training run exit {code} in {seconds:.1} s");
        if !output_text.trim().is_empty() {
            let _ = writeln!(stream, "{output_text}");
        }
    }
    if let Some(target) = failure {
        // Keep the full log and include the failing module and its diagnostics
        // in CI even when the sandbox discards the build directory.
        let trimmed = output_text.trim();
        let start = trimmed.char_indices().rev().nth(1999).map_or(0, |(i, _)| i);
        return Err(format!(
            "the instrumented compiler failed the training workload {} (exit {code}): {}",
            target.display(), &trimmed[start..]
        ));
    }
    let mut raws: Vec<PathBuf> = fs::read_dir(&raw)
        .map_err(|e| format!("read {}: {e}", raw.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("profraw"))
        .collect();
    raws.sort();
    if raws.is_empty() {
        return Err("the instrumented compiler wrote no profile counters".into());
    }
    let merged = work.join("workload.profdata");
    let mut merge_cmd = Command::new(&tool);
    merge_cmd.args(["merge", "-o"]).arg(&merged);
    for r in &raws {
        merge_cmd.arg(r);
    }
    let (merge_usage, mut msg, merge_err) = sys::run_command_output_measured(&mut merge_cmd)
        .map_err(|e| format!("run {tool}: {e}"))?;
    if merge_usage.exit_code != 0 || !merged.is_file() {
        msg.extend_from_slice(&merge_err);
        let txt = String::from_utf8_lossy(&msg);
        let trimmed = txt.trim();
        let tail = if trimmed.len() > 2000 {
            &trimmed[trimmed.len() - 2000..]
        } else {
            trimmed
        };
        return Err(format!("llvm-profdata merge failed: {tail}"));
    }
    let total_usage = sys::ProcUsage {
        exit_code: 0,
        wall_ms: train_usage.wall_ms.saturating_add(merge_usage.wall_ms),
        user_cpu_ms: train_usage.user_cpu_ms.saturating_add(merge_usage.user_cpu_ms),
        sys_cpu_ms: train_usage.sys_cpu_ms.saturating_add(merge_usage.sys_cpu_ms),
        max_rss_bytes: train_usage.max_rss_bytes.max(merge_usage.max_rss_bytes),
    };
    Ok((merged, seconds, total_usage))
}

#[allow(clippy::too_many_arguments)]
pub fn store(
    root: &Path,
    source_sha256: &str,
    family: &str,
    workload_sha256: &str,
    ir_sha256: &str,
    profdata: &Path,
    trainer: &str,
    tool_version: &str,
    instrumented_seconds: Option<f64>,
    train_seconds: f64,
) -> Result<Json, String> {
    fs::create_dir_all(root).map_err(|e| format!("create {}: {e}", root.display()))?;
    let pid = std::process::id();
    let path = profile_path(root, source_sha256, family);
    let temporary = path.with_file_name(format!(
        "{}.{pid}.preparing",
        path.file_name().unwrap().to_string_lossy()
    ));
    fs::copy(profdata, &temporary)
        .map_err(|e| format!("copy {} -> {}: {e}", profdata.display(), temporary.display()))?;
    fs::rename(&temporary, &path)
        .map_err(|e| format!("rename {} -> {}: {e}", temporary.display(), path.display()))?;

    let profdata_sha = file_digest(&path)?;
    let profdata_bytes = fs::metadata(&path)
        .map_err(|e| format!("stat {}: {e}", path.display()))?
        .len();
    let round1 = |v: f64| (v * 10.0).round() / 10.0;
    let record = json::obj([
        ("schema", Json::Int(SCHEMA as i128)),
        ("source_sha256", Json::Str(source_sha256.into())),
        ("family", Json::Str(family.into())),
        ("workload_sha256", Json::Str(workload_sha256.into())),
        ("ir_sha256", Json::Str(ir_sha256.into())),
        ("trainer", Json::Str(trainer.into())),
        ("profdata_tool", Json::Str(tool_version.into())),
        (
            "instrumented_link_seconds",
            match instrumented_seconds {
                None => Json::Null,
                Some(s) => Json::Float(round1(s)),
            },
        ),
        ("train_seconds", Json::Float(round1(train_seconds))),
        ("profdata_sha256", Json::Str(profdata_sha)),
        ("profdata_bytes", Json::Int(profdata_bytes as i128)),
    ]);

    let record_path = path.with_extension("json");
    let staged = record_path.with_file_name(format!(
        "{}.{pid}.preparing",
        record_path.file_name().unwrap().to_string_lossy()
    ));
    fs::write(&staged, format!("{}\n", record.to_pretty()))
        .map_err(|e| format!("write {}: {e}", staged.display()))?;
    fs::rename(&staged, &record_path)
        .map_err(|e| format!("rename {} -> {}: {e}", staged.display(), record_path.display()))?;

    // Retain the newest 4 profiles per family so concurrent lanes sharing a cache
    // do not delete each other's active profdata mid-link.
    const KEEP_PER_FAMILY: usize = 4;
    let json_suffix = format!("-{family}.json");
    let keep_json = record_path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    if let Ok(entries) = fs::read_dir(root) {
        let mut family_records: Vec<(std::time::SystemTime, String, PathBuf)> = entries
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                if !name.ends_with(&json_suffix) || name == keep_json {
                    return None;
                }
                let p = e.path();
                let mtime = fs::metadata(&p)
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                Some((mtime, name, p))
            })
            .collect();
        family_records.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
        for (_, _, old_json) in family_records.into_iter().skip(KEEP_PER_FAMILY - 1) {
            let old_data = old_json.with_extension("profdata");
            let _ = fs::remove_file(&old_json);
            let _ = fs::remove_file(&old_data);
        }
    }
    Ok(record)
}

pub fn generate_flags(raw: &Path) -> Vec<String> {
    vec![format!("{GENERATE}={}", raw.display())]
}

pub fn use_flags(profile: &Json, root: &Path) -> Vec<String> {
    let source = profile.get_str("source_sha256").unwrap_or("");
    let family = profile.get_str("family").unwrap_or("");
    let path = profile_path(root, source, family);
    let mut flags: Vec<String> = USE_FLAGS.iter().map(|s| (*s).to_string()).collect();
    flags.push(format!("-fprofile-use={}", path.display()));
    flags
}

pub fn recorded_link(path: &Path) -> Result<(Vec<String>, PathBuf), String> {
    let text = fs::read_to_string(path).map_err(|_| {
        "the seed's link command was not recorded; PGO cannot relink".to_string()
    })?;
    let mut links = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let entry = json::parse(trimmed).map_err(|e| format!("parse recorded link: {e}"))?;
        let Some(argv) = entry.get("argv").and_then(|v| v.as_array()) else {
            continue;
        };
        let words: Vec<String> = argv
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        if words.len() != argv.len() {
            continue;
        }
        let has_ll = words.iter().any(|w| !w.starts_with('-') && w.ends_with(".ll"));
        let has_o = words.iter().any(|w| w == "-o");
        if has_ll && has_o {
            let cwd = entry.get_str("cwd").unwrap_or(".").to_string();
            links.push((words, PathBuf::from(cwd)));
        }
    }
    if links.len() != 1 {
        return Err(format!(
            "expected one recorded stage link, found {}",
            links.len()
        ));
    }
    let (raw_argv, cwd) = links.pop().unwrap();
    let mut argv = Vec::new();
    let mut skip = false;
    for word in raw_argv {
        if skip {
            skip = false;
        } else if word == "-o" {
            skip = true;
        } else if word.starts_with("-fprofile-") {
            continue;
        } else {
            argv.push(word);
        }
    }
    Ok((argv, cwd))
}
