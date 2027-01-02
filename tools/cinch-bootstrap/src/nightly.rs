//! Nightly Stage 3 packaging and GitHub release publication
//! (1:1 port of tooling/package-nightly.py and tooling/publish_nightly.py).
use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::json::{self, Json};
use crate::sha256;
use crate::sys;

pub const SYSTEMS: &[&str] = &["x86_64-linux", "aarch64-linux", "aarch64-darwin"];
pub const WORKFLOW: &str = ".github/workflows/ladder-cache.yml";

// ---------------------------------------------------------------- package-nightly

fn checked_cmd(cmd: &[String], cwd: Option<&Path>, env_path_only: Option<&str>) -> Result<String, String> {
    let mut c = Command::new(&cmd[0]);
    c.args(&cmd[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = cwd {
        c.current_dir(dir);
    }
    if let Some(path_val) = env_path_only {
        c.env_clear().env("PATH", path_val);
    }
    let out = c.output().map_err(|e| format!("spawn {}: {e}", cmd[0]))?;
    if !out.status.success() {
        return Err(format!(
            "command {:?} failed (exit {:?}): {}",
            cmd,
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn linux_dependencies(binary: &Path) -> Result<bool, String> {
    let bin_s = binary.to_string_lossy().into_owned();
    let headers = checked_cmd(&["readelf".into(), "--program-headers".into(), bin_s.clone()], None, None)?;
    let dynamic = checked_cmd(&["readelf".into(), "--dynamic".into(), bin_s], None, None)?;
    Ok(headers.contains("INTERP") || dynamic.contains("(NEEDED)"))
}

pub fn verify_frontend(reference: &Path, binary: &Path) -> Result<(), String> {
    let scratch = sys::TempDir::new("cinch-nightly-")
        .map_err(|e| format!("create temp dir: {e}"))?;
    let root = scratch.path();
    let source = root.join("Main.cinch");
    fs::write(&source, "main: Int\nmain = 2 + 3 * 4\n")
        .map_err(|e| format!("write source: {e}"))?;
    let defpath = "/bin:/usr/bin";
    let mut outputs = Vec::new();
    for (index, compiler) in [reference, binary].iter().enumerate() {
        let output = root.join(format!("program-{index}.ll"));
        checked_cmd(
            &[
                compiler.to_string_lossy().into_owned(),
                "--emit-ir-only".into(),
                source.to_string_lossy().into_owned(),
                output.to_string_lossy().into_owned(),
            ],
            Some(root),
            Some(defpath),
        )?;
        let bytes = fs::read(&output).map_err(|e| format!("read {}: {e}", output.display()))?;
        outputs.push(bytes);
    }
    if outputs[0].is_empty() || outputs[0] != outputs[1] {
        return Err("published binary does not emit the checked Stage 3 IR".into());
    }
    fs::write(&source, "main: Int\nmain = unknown-name\n")
        .map_err(|e| format!("write refusal source: {e}"))?;
    let diagnostics = root.join("refusal");
    let refused = Command::new(binary)
        .args([
            "--check",
            &source.to_string_lossy(),
            &diagnostics.to_string_lossy(),
        ])
        .current_dir(root)
        .env_clear()
        .env("PATH", defpath)
        .status()
        .map_err(|e| format!("run refusal check: {e}"))?;
    let diag_file = diagnostics.with_extension("diagnostics");
    let diag_text = fs::read_to_string(&diag_file).unwrap_or_default();
    if refused.code() != Some(4) || !diag_text.contains("unknown-name") {
        return Err("published binary did not produce the expected named refusal".into());
    }
    let help = checked_cmd(&[binary.to_string_lossy().into_owned(), "--help".into()], Some(root), Some(defpath))?;
    if !help.contains("Usage:") {
        return Err("published binary --help did not print usage".into());
    }
    let version = checked_cmd(&[binary.to_string_lossy().into_owned(), "--version".into()], Some(root), Some(defpath))?;
    if !version.starts_with("cinch ") {
        return Err("published binary --version did not print version".into());
    }
    Ok(())
}

pub fn collect_stage_link_objects(stage: &Path) -> Result<Vec<PathBuf>, String> {
    let manifest_path = stage.join("link-objects.json");
    if manifest_path.is_file() {
        let text = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("read {}: {e}", manifest_path.display()))?;
        let doc = json::parse(&text).map_err(|e| e.0)?;
        let arr = doc
            .get("objects")
            .and_then(Json::as_array)
            .ok_or("link-objects.json missing objects array")?;
        let mut objects = Vec::with_capacity(arr.len());
        for item in arr {
            let rel = item
                .as_str()
                .ok_or("link-objects.json contains non-string entry")?;
            let path = {
                let p = PathBuf::from(rel);
                if p.is_absolute() {
                    p
                } else {
                    stage.join(p)
                }
            };
            if !path.is_file() {
                return Err(format!(
                    "link-objects.json references missing object {}",
                    path.display()
                ));
            }
            objects.push(path);
        }
        if !objects.is_empty() {
            return Ok(objects);
        }
    }
    let mut objects: Vec<PathBuf> = fs::read_dir(stage)
        .map_err(|e| format!("read {}: {e}", stage.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let n = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            n.starts_with("compiler.shard") && n.ends_with(".o")
        })
        .collect();
    objects.sort();
    if objects.is_empty() {
        return Err("the checked stage has no native objects to relink".into());
    }
    Ok(objects)
}

pub fn is_llvm_bitcode(path: &Path) -> Result<bool, String> {
    use std::io::Read;
    let mut f = fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut magic = [0u8; 4];
    let n = f.read(&mut magic).map_err(|e| format!("read {}: {e}", path.display()))?;
    Ok(n == 4 && (magic == [0x42, 0x43, 0xc0, 0xde] || magic == [0xde, 0xc0, 0x17, 0x0b]))
}

fn resolve_lld() -> Result<PathBuf, String> {
    if let Some(val) = std::env::var_os("CINCH_LLD") {
        if !val.is_empty() {
            let p = PathBuf::from(val);
            if p.is_file() {
                return Ok(p);
            }
            return Err(format!("CINCH_LLD does not point to an executable file: {}", p.display()));
        }
    }
    if let Some(clang) = std::env::var_os("CINCH_CLANG") {
        if let Some(dir) = Path::new(&clang).parent() {
            let sibling = dir.join("ld.lld");
            if sibling.is_file() {
                return Ok(sibling);
            }
        }
    }
    if let Some(found) = sys::which("ld.lld") {
        return Ok(found);
    }
    Err("ThinLTO static packaging requires ld.lld (set CINCH_LLD or install lld)".into())
}

pub fn materialize_bitcode_objects(
    objects: &[PathBuf],
    lld: &Path,
    output: &Path,
) -> Result<(), String> {
    let jobs = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .max(1);
    let mut cmd = vec![
        lld.to_string_lossy().into_owned(),
        "-r".into(),
        "--lto-O2".into(),
        format!("--thinlto-jobs={jobs}"),
    ];
    for o in objects {
        cmd.push(o.to_string_lossy().into_owned());
    }
    cmd.push("-o".into());
    cmd.push(output.to_string_lossy().into_owned());
    checked_cmd(&cmd, None, None)?;
    Ok(())
}

pub fn package_nightly(
    ladder: &Path,
    system: &str,
    revision: &str,
    out: &Path,
) -> Result<(), String> {
    if !SYSTEMS.contains(&system) {
        return Err(format!("unsupported system: {system}"));
    }
    let stage = sys::resolve_path(ladder).join("stage3");
    let reference = stage.join("cinch");
    fs::create_dir_all(out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let binary = sys::resolve_path(&out.join(format!("cinch-{system}")));
    sys::copy_preserving_meta(&reference, &binary)
        .map_err(|e| format!("copy {} -> {}: {e}", reference.display(), binary.display()))?;
    let mut packaging = "checked-stage3";
    if system.ends_with("-linux") {
        if linux_dependencies(&binary)? {
            let objects = collect_stage_link_objects(&stage)?;
            let base_obj_text = fs::read_to_string(stage.join("base-objects.json"))
                .map_err(|e| format!("read base-objects.json: {e}"))?;
            let base_obj = json::parse(&base_obj_text).map_err(|e| e.0)?;
            let provider = PathBuf::from(
                base_obj
                    .get_str("object")
                    .ok_or("base-objects.json missing object")?,
            );
            let runtime = provider.with_file_name("libcinchruntime.a");
            let mut bitcode_objs = Vec::new();
            let mut native_objs = Vec::new();
            for o in objects.into_iter().chain(std::iter::once(provider)) {
                if is_llvm_bitcode(&o)? {
                    bitcode_objs.push(o);
                } else {
                    native_objs.push(o);
                }
            }
            let mut _lto_scratch: Option<sys::TempDir> = None;
            let mut cmd = vec!["/usr/bin/gcc".into(), "-static".into(), "-no-pie".into()];
            if !bitcode_objs.is_empty() {
                let lld = resolve_lld()?;
                let scratch = sys::TempDir::new("cinch-nightly-lto-")
                    .map_err(|e| format!("create temp dir: {e}"))?;
                let combined = scratch.path().join("stage3-thinlto.o");
                materialize_bitcode_objects(&bitcode_objs, &lld, &combined)?;
                cmd.push("-Wl,--gc-sections".into());
                cmd.push(combined.to_string_lossy().into_owned());
                _lto_scratch = Some(scratch);
            }
            for o in &native_objs {
                cmd.push(o.to_string_lossy().into_owned());
            }
            cmd.push(runtime.to_string_lossy().into_owned());
            cmd.extend([
                "-ldl".into(),
                "-lpthread".into(),
                "-lm".into(),
                "-o".into(),
                binary.to_string_lossy().into_owned(),
            ]);
            checked_cmd(&cmd, None, None)?;
            packaging = "checked-stage3-static-link";
        }
        if linux_dependencies(&binary)? {
            return Err("Linux binary still has a dynamic loader or shared-library dependency".into());
        }
    } else {
        let otool_out = checked_cmd(
            &["otool".into(), "-L".into(), binary.to_string_lossy().into_owned()],
            None,
            None,
        )?;
        for line in otool_out.lines().skip(1) {
            let trimmed = line.trim();
            if !trimmed.starts_with("/usr/lib/") && !trimmed.starts_with("/System/Library/") {
                return Err("macOS binary depends on a non-system library".into());
            }
        }
    }
    sys::set_mode(&binary, 0o755).map_err(|e| format!("chmod {}: {e}", binary.display()))?;
    verify_frontend(&reference, &binary)?;
    let digest = sha256::file_hash(&binary).map_err(|e| format!("hash binary: {e}"))?;
    let bin_name = binary.file_name().unwrap().to_string_lossy().into_owned();
    let sha_path = binary.with_file_name(format!("{bin_name}.sha256"));
    fs::write(&sha_path, format!("{digest}  {bin_name}\n"))
        .map_err(|e| format!("write {}: {e}", sha_path.display()))?;
    let receipt_text = fs::read_to_string(stage.join("stage.json"))
        .map_err(|e| format!("read stage.json: {e}"))?;
    let receipt = json::parse(&receipt_text).map_err(|e| e.0)?;
    let src_sha = receipt
        .get("inputs")
        .and_then(|i| i.get_str("source_sha256"))
        .ok_or("stage.json missing inputs.source_sha256")?;
    let build_meta = json::obj([
        ("revision", Json::Str(revision.to_string())),
        ("system", Json::Str(system.to_string())),
        ("stage", Json::Int(3)),
        ("sha256", Json::Str(digest.clone())),
        ("packaging", Json::Str(packaging.to_string())),
        ("compiler_source_sha256", Json::Str(src_sha.to_string())),
    ]);
    fs::write(
        out.join(format!("build-{system}.json")),
        format!("{}\n", build_meta.to_pretty()),
    )
    .map_err(|e| format!("write build-{system}.json: {e}"))?;
    println!("Verified native Stage 3: {bin_name} ({digest})");
    Ok(())
}

// ---------------------------------------------------------------- publish_nightly

#[derive(Debug, Clone)]
pub struct GhError {
    pub message: String,
    pub stderr: String,
}

impl fmt::Display for GhError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.stderr.is_empty() {
            f.write_str(&self.message)
        } else {
            write!(f, "{}\n{}", self.message, self.stderr)
        }
    }
}

pub trait GhRunner {
    fn gh(&mut self, args: &[String]) -> Result<String, GhError>;

    fn api(&mut self, repo: &str, resource: &str) -> Result<Json, GhError> {
        let out = self.gh(&[
            "api".into(),
            "--method".into(),
            "GET".into(),
            format!("repos/{repo}/{resource}"),
        ])?;
        json::parse(&out).map_err(|e| GhError {
            message: format!("invalid JSON from gh api: {e}"),
            stderr: String::new(),
        })
    }

    fn pages(&mut self, repo: &str, resource: &str, field: &str) -> Result<Vec<Json>, GhError> {
        let sep = if resource.contains('?') { "&" } else { "?" };
        let mut page = 1usize;
        let mut all = Vec::new();
        loop {
            let doc = self.api(repo, &format!("{resource}{sep}per_page=100&page={page}"))?;
            let rows = doc
                .get(field)
                .and_then(|v| v.as_array())
                .ok_or_else(|| GhError {
                    message: format!("API response missing field {field:?}"),
                    stderr: String::new(),
                })?;
            let count = rows.len();
            all.extend(rows.iter().cloned());
            if count < 100 {
                return Ok(all);
            }
            page += 1;
        }
    }
}

pub struct RealGh;

impl GhRunner for RealGh {
    fn gh(&mut self, args: &[String]) -> Result<String, GhError> {
        let out = Command::new("gh")
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| GhError {
                message: format!("failed to spawn gh: {e}"),
                stderr: String::new(),
            })?;
        if !out.status.success() {
            return Err(GhError {
                message: format!("gh {:?} exited with {:?}", args, out.status.code()),
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            });
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UtcDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl UtcDate {
    pub fn yyyymmdd(self) -> String {
        format!("{:04}{:02}{:02}", self.year, self.month, self.day)
    }

    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl fmt::Display for UtcDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.iso())
    }
}

/// Howard Hinnant's civil calendar conversions (days since 1970-01-01).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = (y - era * 400) as u64;
    let m = m as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + (d as u64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + (doe as i64) - 719468
}

fn civil_from_days(z: i64) -> UtcDate {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    UtcDate {
        year: y as i32,
        month: m as u32,
        day: d as u32,
    }
}

/// Parse ISO-8601 timestamp with required timezone (`Z`, `+HH:MM`, `-HH:MM`) and return UTC date.
pub fn parse_iso_utc_date(s: &str) -> Result<UtcDate, String> {
    let (date_part, time_tz) = s
        .split_once('T')
        .or_else(|| s.split_once('t'))
        .or_else(|| s.split_once(' '))
        .ok_or("invalid ISO timestamp")?;
    let mut d_parts = date_part.split('-');
    let year: i64 = d_parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or("invalid year")?;
    let month: u32 = d_parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or("invalid month")?;
    let day: u32 = d_parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or("invalid day")?;
    if d_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err("invalid calendar date".into());
    }

    let (time_part, offset_secs): (&str, i64) = if let Some(t) = time_tz.strip_suffix('Z').or_else(|| time_tz.strip_suffix('z')) {
        (t, 0)
    } else if let Some(pos) = time_tz.rfind(['+', '-']) {
        let sign: i64 = if &time_tz[pos..pos + 1] == "+" { 1 } else { -1 };
        let tz = &time_tz[pos + 1..];
        let (hh_s, mm_s) = tz
            .split_once(':')
            .ok_or("build timestamp must include a timezone")?;
        let hh: i64 = hh_s.parse().map_err(|_| "invalid timezone hour")?;
        let mm: i64 = mm_s.parse().map_err(|_| "invalid timezone minute")?;
        (&time_tz[..pos], sign * (hh * 3600 + mm * 60))
    } else {
        return Err("build timestamp must include a timezone".into());
    };

    let time_no_frac = time_part.split('.').next().unwrap_or(time_part);
    let mut t_parts = time_no_frac.split(':');
    let hour: i64 = t_parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or("invalid hour")?;
    let minute: i64 = t_parts
        .next()
        .and_then(|v| v.parse().ok())
        .ok_or("invalid minute")?;
    let second: i64 = t_parts
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=60).contains(&second) {
        return Err("invalid time of day".into());
    }

    let local_secs = days_from_civil(year, month, day) * 86400 + hour * 3600 + minute * 60 + second;
    let utc_secs = local_secs - offset_secs;
    let utc_days = utc_secs.div_euclid(86400);
    Ok(civil_from_days(utc_days))
}

pub fn validate_run(repo: &str, run: &Json) -> Result<UtcDate, String> {
    let repo_full = run
        .get("repository")
        .and_then(|v| v.get_str("full_name"));
    let head_repo_full = run
        .get("head_repository")
        .and_then(|v| v.get_str("full_name"));
    let event = run.get_str("event").unwrap_or("");
    if repo_full != Some(repo)
        || head_repo_full != Some(repo)
        || run.get_str("head_branch") != Some("main")
        || run.get_str("path") != Some(WORKFLOW)
        || !matches!(event, "push" | "schedule" | "workflow_dispatch")
        || run.get_str("status") != Some("completed")
        || run.get_str("conclusion") != Some("success")
    {
        return Err(
            "publication requires a successful main Compiler distributions run in this repository"
                .into(),
        );
    }
    let id_ok = matches!(run.get("id"), Some(Json::Int(n)) if *n > 0);
    let sha_ok = run
        .get_str("head_sha")
        .map_or(false, |s| sys::is_hex_len(s, 40));
    if !id_ok || !sha_ok {
        return Err("invalid build identity".into());
    }
    let created_str = run.get_str("created_at").ok_or("missing created_at")?;
    parse_iso_utc_date(created_str)
}

pub fn artifact_names(run: &Json) -> Vec<String> {
    let sha = run.get_str("head_sha").unwrap_or("");
    SYSTEMS
        .iter()
        .map(|s| format!("cinch-{s}-{sha}"))
        .collect()
}

pub fn complete_artifacts<G: GhRunner>(
    client: &mut G,
    repo: &str,
    run: &Json,
) -> Result<bool, GhError> {
    let run_id = run.get_i64("id").unwrap_or(0);
    let rows = client.pages(repo, &format!("actions/runs/{run_id}/artifacts"), "artifacts")?;
    let expected = artifact_names(run);
    let all_ok = expected.iter().all(|name| {
        let matches = rows
            .iter()
            .filter(|row| {
                row.get_str("name") == Some(name.as_str())
                    && row.get_bool("expired").unwrap_or(true) == false
            })
            .count();
        matches == 1
    });
    Ok(all_ok)
}

pub fn select_run<G: GhRunner>(
    client: &mut G,
    repo: &str,
    run_id: Option<i64>,
) -> Result<Json, String> {
    if let Some(id) = run_id {
        let run = client
            .api(repo, &format!("actions/runs/{id}"))
            .map_err(|e| e.to_string())?;
        validate_run(repo, &run)?;
        let complete = complete_artifacts(client, repo, &run).map_err(|e| e.to_string())?;
        if run.get_i64("id") != Some(id) || !complete {
            return Err(format!(
                "build {id} does not have all three unexpired distributions"
            ));
        }
        return Ok(run);
    }
    let runs = client
        .pages(
            repo,
            "actions/workflows/ladder-cache.yml/runs?branch=main&status=success",
            "workflow_runs",
        )
        .map_err(|e| e.to_string())?;
    for run in runs {
        if validate_run(repo, &run).is_err() {
            continue;
        }
        if complete_artifacts(client, repo, &run).map_err(|e| e.to_string())? {
            return Ok(run);
        }
    }
    Err("no successful main build has all three unexpired distributions".into())
}

pub fn required_file(directory: &Path, name: &str) -> Result<PathBuf, String> {
    let path = directory.join(name);
    let Ok(meta) = fs::symlink_metadata(&path) else {
        return Err(format!(
            "missing or non-regular distribution file: {}",
            path.display()
        ));
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!(
            "missing or non-regular distribution file: {}",
            path.display()
        ));
    }
    Ok(path)
}

pub fn verify_distribution(
    directory: &Path,
    system: &str,
    revision: &str,
) -> Result<(PathBuf, PathBuf, PathBuf), String> {
    let name = format!("cinch-{system}");
    let binary = required_file(directory, &name)?;
    let digest = sha256::file_hash(&binary).map_err(|e| format!("hash {}: {e}", binary.display()))?;
    let checksum = required_file(directory, &format!("{name}.sha256"))?;
    let checksum_text =
        fs::read_to_string(&checksum).map_err(|e| format!("read {}: {e}", checksum.display()))?;
    if checksum_text != format!("{digest}  {name}\n") {
        return Err(format!("invalid checksum for {system}"));
    }
    let receipt = required_file(directory, &format!("build-{system}.json"))?;
    let receipt_text =
        fs::read_to_string(&receipt).map_err(|e| format!("read {}: {e}", receipt.display()))?;
    let metadata = json::parse(&receipt_text).map_err(|e| format!("parse receipt: {e}"))?;
    let stage_ok = matches!(metadata.get("stage"), Some(Json::Int(3)));
    let src_sha_ok = metadata
        .get_str("compiler_source_sha256")
        .map_or(false, |s| sys::is_hex_len(s, 64));
    if metadata.get_str("revision") != Some(revision)
        || metadata.get_str("system") != Some(system)
        || !stage_ok
        || metadata.get_str("sha256") != Some(digest.as_str())
        || !src_sha_ok
    {
        return Err(format!("invalid build receipt for {system}"));
    }
    Ok((binary, checksum, receipt))
}

pub fn prepare<G: GhRunner>(
    client: &mut G,
    repo: &str,
    run: &Json,
    directory: &Path,
) -> Result<Json, String> {
    let day = validate_run(repo, run)?;
    if directory.exists() {
        return Err(format!("directory already exists: {}", directory.display()));
    }
    fs::create_dir_all(directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
    let revision = run.get_str("head_sha").unwrap();
    let run_id = run.get_i64("id").unwrap();
    let mut files = Vec::new();
    let downloads = directory.join("artifacts");
    let names = artifact_names(run);
    for (system, name) in SYSTEMS.iter().zip(names.iter()) {
        let destination = downloads.join(name);
        client
            .gh(&[
                "run".into(),
                "download".into(),
                run_id.to_string(),
                "--repo".into(),
                repo.to_string(),
                "--name".into(),
                name.clone(),
                "--dir".into(),
                destination.to_string_lossy().into_owned(),
            ])
            .map_err(|e| e.to_string())?;
        let (bin, chk, rec) = verify_distribution(&destination, system, revision)?;
        files.push(bin);
        files.push(chk);
        files.push(rec);
    }
    let readme = required_file(&downloads.join(&names[0]), "README.md")?;
    let release = directory.join("release");
    fs::create_dir(&release).map_err(|e| format!("create {}: {e}", release.display()))?;
    for source in files.iter().chain(std::iter::once(&readme)) {
        let dest = release.join(source.file_name().unwrap());
        fs::copy(source, &dest)
            .map_err(|e| format!("copy {} -> {}: {e}", source.display(), dest.display()))?;
    }
    let mut sums = String::new();
    for system in SYSTEMS {
        let s = fs::read_to_string(release.join(format!("cinch-{system}.sha256")))
            .map_err(|e| format!("read sha256: {e}"))?;
        sums.push_str(&s);
    }
    fs::write(release.join("SHA256SUMS"), &sums)
        .map_err(|e| format!("write SHA256SUMS: {e}"))?;

    let identity = json::obj([
        (
            "tag",
            Json::Str(format!("nightly-{}-{}-{run_id}", day.yyyymmdd(), &revision[..12])),
        ),
        (
            "title",
            Json::Str(format!("Cinch nightly {} ({})", day.iso(), &revision[..8])),
        ),
        ("revision", Json::Str(revision.to_string())),
        ("build_run_id", Json::Int(run_id as i128)),
    ]);
    fs::write(
        directory.join("identity.json"),
        format!("{}\n", identity.to_pretty()),
    )
    .map_err(|e| format!("write identity.json: {e}"))?;
    let notes = format!(
        "Native compiler distributions built from {revision}.\n\n\
         Install the latest nightly on macOS (Apple Silicon) or Linux (x86-64 / ARM64):\n\n\
         ```sh\n\
         curl --proto '=https' --tlsv1.2 -fsSL https://cinch.systems/install.sh | sh\n\
         ```\n\n\
         All three platforms passed the bootstrap fixed point, stage smokes, \
         interface consumption and changed-source checks.\n\n\
         For manual installation, download the native Stage 3 executable for your platform, \
         verify its `.sha256` sidecar (or `SHA256SUMS`), and make it executable with `chmod +x`. \
         See `README.md` for usage. Linux binaries are statically linked; \
         macOS uses only system libraries. If you download `cinch-aarch64-darwin` in a web \
         browser on macOS instead of using the installer above, clear browser quarantine \
         before running it: `xattr -d com.apple.quarantine cinch-aarch64-darwin`.\n\n\
         Build: https://github.com/{repo}/actions/runs/{run_id}\n"
    );
    fs::write(directory.join("notes.md"), notes)
        .map_err(|e| format!("write notes.md: {e}"))?;
    Ok(identity)
}

pub fn publish<G: GhRunner>(
    client: &mut G,
    repo: &str,
    directory: &Path,
    identity: &Json,
) -> Result<(), String> {
    let tag = identity.get_str("tag").ok_or("identity missing tag")?;
    let revision = identity
        .get_str("revision")
        .ok_or("identity missing revision")?;
    let title = identity.get_str("title").ok_or("identity missing title")?;
    let existing = match client.api(repo, &format!("releases/tags/{tag}")) {
        Ok(doc) => Some(doc),
        Err(err) => {
            if err.stderr.contains("(HTTP 404)") {
                None
            } else {
                return Err(err.to_string());
            }
        }
    };
    let release_dir = directory.join("release");
    let mut release_files: Vec<PathBuf> = fs::read_dir(&release_dir)
        .map_err(|e| format!("read {}: {e}", release_dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    release_files.sort();
    if let Some(existing_doc) = existing {
        if existing_doc.get_str("target_commitish") != Some(revision) {
            return Err("existing nightly tag targets a different revision".into());
        }
        if existing_doc.get_bool("draft") == Some(false) {
            let names: BTreeSet<String> = existing_doc
                .get("assets")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|a| a.get_str("name").map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            let required_names: BTreeSet<String> = release_files
                .iter()
                .filter_map(|p| p.file_name().and_then(|s| s.to_str()).map(str::to_string))
                .collect();
            if !required_names.is_subset(&names) {
                return Err("existing public nightly is incomplete".into());
            }
            println!("Already published: {tag}");
            return Ok(());
        }
    } else {
        client
            .gh(&[
                "release".into(),
                "create".into(),
                tag.to_string(),
                "--repo".into(),
                repo.to_string(),
                "--target".into(),
                revision.to_string(),
                "--draft".into(),
                "--prerelease".into(),
                "--title".into(),
                title.to_string(),
                "--notes-file".into(),
                directory.join("notes.md").to_string_lossy().into_owned(),
            ])
            .map_err(|e| e.to_string())?;
    }
    let mut upload_args = vec![
        "release".into(),
        "upload".into(),
        tag.to_string(),
        "--repo".into(),
        repo.to_string(),
    ];
    for p in &release_files {
        upload_args.push(p.to_string_lossy().into_owned());
    }
    upload_args.push("--clobber".into());
    client.gh(&upload_args).map_err(|e| e.to_string())?;
    client
        .gh(&[
            "release".into(),
            "edit".into(),
            tag.to_string(),
            "--repo".into(),
            repo.to_string(),
            "--draft=false".into(),
            "--prerelease".into(),
            "--latest=false".into(),
        ])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn validate_repo_slug(repo: &str) -> bool {
    let Some((owner, name)) = repo.split_once('/') else {
        return false;
    };
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        return false;
    }
    let valid_part = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    };
    valid_part(owner) && valid_part(name)
}
