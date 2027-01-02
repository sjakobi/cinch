//! Stage target test runner and Stage 3 audited verifier
//! (1:1 port of tooling/run_stage_targets.py and tooling/verify_stage3.py).
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::bootstrap::{self, BootstrapContext};
use crate::bootstrap_objects;
use crate::build_slots;
use crate::json::{self, Json};
use crate::pack_interfaces::{self, PackedInterfaces};
use crate::sha256;
use crate::sys::{self, flock_file, LOCK_EX, LOCK_NB, LOCK_SH};
use crate::toml;

pub const PROFILE_FLAGS: &[&str] = &[
    "--clear-features",
    "--rc-debug",
    "--no-reclaim",
    "--portable-isa",
    "--latency",
    "--throughput",
    "--release",
];

pub const TOOLING_TARGETS: &[&str] = &[
    "lsp",
    "jit",
    "repl",
    "package_store",
    "package_manifest",
    "package_link",
    "incremental",
];

pub fn publish_interfaces(manifest: &Path, source: &Path, prefix: &Path) -> Result<(), String> {
    let build = source
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .ok_or("cannot determine build dir from source path")?
        .join("build");
    fs::create_dir_all(&build).map_err(|e| format!("create {}: {e}", build.display()))?;
    let data = fs::read(manifest).map_err(|e| format!("read {}: {e}", manifest.display()))?;
    if pack_interfaces::is_packed_magic(&data) {
        PackedInterfaces::parse(&data)?.write_documents(&build)?;
    } else {
        let text = String::from_utf8_lossy(&data);
        let parsed = json::parse(&text).map_err(|e| format!("parse manifest: {e}"))?;
        if let Some(arr) = parsed.get("interfaces").and_then(|v| v.as_array()) {
            for row in arr {
                if let Some(items) = row.as_array() {
                    if items.len() == 3 {
                        if let (Some(name), Some(path)) = (items[0].as_str(), items[2].as_str()) {
                            let dest = pack_interfaces::contract_path(&build, name)?;
                            fs::copy(path, &dest)
                                .map_err(|e| format!("copy {path}: {e}"))?;
                        }
                    }
                }
            }
        }
    }
    let package = prefix.with_file_name(format!(
        "{}.cpk",
        prefix.file_name().unwrap().to_string_lossy()
    ));
    let pkg_data = fs::read(&package).map_err(|e| format!("read {}: {e}", package.display()))?;
    PackedInterfaces::parse(&pkg_data)?.write_documents(&build)
}

/// Adapt the shared Rust test harness to the staged frontend and linker.
pub fn compile_client_with_runner<F>(
    compiler: &str,
    objects: &str,
    runtime: &str,
    raw_args: &[String],
    ir_only: bool,
    mut run_fn: F,
) -> Result<i32, String>
where
    F: FnMut(&[String], &BTreeMap<String, String>) -> Result<i32, String>,
{
    let mut env_map = bootstrap::environment()?;
    env_map.insert("CINCH_RC_DEBUG".into(), "0".into());
    env_map.insert("CINCH_LEAK_CHECK".into(), "1".into());
    let api = env_map
        .get("CINCH_TEST_API_EMIT_INTERFACES")
        .map(String::as_str)
        == Some("1");
    let discard = env_map
        .get("CINCH_TEST_DISCARD_INTERFACES")
        .map(String::as_str)
        == Some("1");
    let emit = if ir_only && !api && discard {
        "--emit-ir-only"
    } else {
        "--emit-ir"
    };

    if let Some(first) = raw_args.first() {
        if matches!(
            first.as_str(),
            "--interfaces"
                | "--target"
                | "--require-capability"
                | "--target-feature"
                | "--check-platform"
        ) || PROFILE_FLAGS.contains(&first.as_str())
        {
            let mut cmd = vec![compiler.to_string()];
            cmd.extend(raw_args.iter().cloned());
            return run_fn(&cmd, &env_map);
        }
    }

    let mut profile = Vec::new();
    let mut end = 1usize;
    while end < raw_args.len() {
        let word = raw_args[end].as_str();
        let width = if word == "--check-platform" && end + 7 < raw_args.len() {
            8
        } else if PROFILE_FLAGS.contains(&word) {
            1
        } else if matches!(word, "--require-capability" | "--target-feature" | "--target")
            && end + 1 < raw_args.len()
        {
            2
        } else {
            break;
        };
        profile.extend_from_slice(&raw_args[end..end + width]);
        end += width;
    }
    let mut args = Vec::new();
    if !raw_args.is_empty() {
        args.push(raw_args[0].clone());
        args.extend_from_slice(&raw_args[end..]);
    }

    if let Some(mode) = args.first().map(String::as_str) {
        if mode == "mutate" {
            let configuration = bootstrap::read_json(Path::new(objects));
            let metadata = configuration.get_str("metadata")
                .ok_or("selected objects configuration is missing metadata")?;
            let mut mutate_args = args.clone();
            let mut bundled_temp: Option<PathBuf> = None;
            if let Some(last) = mutate_args.last().cloned() {
                let target = PathBuf::from(&last);
                if target.extension().and_then(|e| e.to_str()) == Some("cinch") {
                    if let (Some(dir), Ok(main_text)) = (target.parent(), fs::read_to_string(&target)) {
                        let mut siblings: Vec<PathBuf> = fs::read_dir(dir)
                            .ok()
                            .into_iter()
                            .flatten()
                            .filter_map(|e| e.ok().map(|e| e.path()))
                            .filter(|p| {
                                if p.extension().and_then(|e| e.to_str()) != Some("cinch")
                                    || p.file_name() == target.file_name()
                                {
                                    return false;
                                }
                                let stem = match p.file_stem().and_then(|s| s.to_str()) {
                                    Some(s) if !s.starts_with(".cinch_mutate_bundle_") => s,
                                    _ => return false,
                                };
                                main_text.contains(&format!("import {stem}"))
                            })
                            .collect();
                        siblings.sort();
                        if !siblings.is_empty() {
                            let mut combined = String::new();
                            for sib in &siblings {
                                if let Ok(text) = fs::read_to_string(sib) {
                                    combined.push_str(&text);
                                    if !combined.ends_with('\n') {
                                        combined.push('\n');
                                    }
                                }
                            }
                            combined.push_str(&main_text);
                            let bundle_path = dir.join(format!(".cinch_mutate_bundle_{}.cinch", std::process::id()));
                            if fs::write(&bundle_path, &combined).is_ok() {
                                if let Some(slot) = mutate_args.last_mut() {
                                    *slot = bundle_path.to_string_lossy().into_owned();
                                }
                                bundled_temp = Some(bundle_path);
                            }
                        }
                    }
                }
            }
            let mut command = vec![compiler.to_string(), "--interfaces".into(), metadata.into(),
                "--objects".into(), objects.into()];
            command.extend(profile);
            command.extend(mutate_args);
            command.extend(["--runtime".into(), runtime.into()]);
            let result = run_fn(&command, &env_map);
            if let Some(temp) = bundled_temp {
                let _ = fs::remove_file(temp);
            }
            return result;
        }
        if matches!(
            mode,
            "--emit-ir-with-interfaces" | "--check" | "--check-types" | "--emit-core"
                | "--emit-interfaces"
        ) {
            let mut cmd = vec![compiler.to_string()];
            cmd.extend(profile);
            cmd.extend(args.iter().cloned());
            let code = run_fn(&cmd, &env_map)?;
            if code == 0 && api && mode == "--check" && args.len() >= 2 {
                let source = Path::new(&args[args.len() - 2]);
                let build = source
                    .parent()
                    .and_then(|p| p.parent())
                    .and_then(|p| p.parent())
                    .ok_or("cannot find build dir")?
                    .join("build");
                let stem = source
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Main");
                let package = build.join(format!("{stem}.cpk"));
                let pkg_bytes =
                    fs::read(&package).map_err(|e| format!("read {}: {e}", package.display()))?;
                PackedInterfaces::parse(&pkg_bytes)?.write_documents(&build)?;
            }
            return Ok(code);
        }
        if mode == "--emit-object" {
            let mut cmd = vec![compiler.to_string(), args[0].clone()];
            cmd.extend(profile);
            cmd.extend(args[1..].iter().cloned());
            return run_fn(&cmd, &env_map);
        }
        if mode == "--emit-ir" {
            let mut cmd = vec![compiler.to_string(), emit.to_string()];
            cmd.extend(profile);
            if !args.iter().any(|a| a == "--objects") {
                cmd.push("--objects".into());
                cmd.push(objects.to_string());
            }
            cmd.extend(args[1..].iter().cloned());
            return run_fn(&cmd, &env_map);
        }
    }

    let mut objects_owned = objects.to_string();
    if args.len() >= 5
        && args[0] == "--compile-only"
        && args[1] == "--interfaces"
        && args[3] == "--objects"
    {
        objects_owned = args[4].clone();
        let mut trimmed = args[..3].to_vec();
        trimmed.extend_from_slice(&args[5..]);
        args = trimmed;
    }
    if args.len() != 7 || args[0] != "--compile-only" || args[1] != "--interfaces" {
        return Ok(1);
    }
    let manifest = Path::new(&args[2]);
    let source = Path::new(&args[3]);
    let ir = Path::new(&args[4]);
    let exe = Path::new(&args[5]);
    let report = Path::new(&args[6]);

    let mode = if api { "--emit-ir-with-interfaces" } else { emit };
    let mut fe_cmd = vec![compiler.to_string(), mode.to_string()];
    fe_cmd.extend(profile);
    fe_cmd.extend([
        "--interfaces".into(),
        args[2].clone(),
        "--objects".into(),
        objects_owned.clone(),
        args[3].clone(),
        args[4].clone(),
    ]);
    let code = run_fn(&fe_cmd, &env_map)?;
    if code != 0 {
        return Ok(code);
    }
    if api {
        publish_interfaces(manifest, source, ir)?;
    }
    let configuration = bootstrap::read_json(Path::new(&objects_owned));
    let obj_path = configuration
        .get_str("object")
        .ok_or("objects configuration missing 'object'")?;
    let clang = env_map
        .get("CINCH_CLANG")
        .cloned()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "clang".into());
    let mut link = vec![
        clang,
        ir.to_string_lossy().into_owned(),
        obj_path.to_string(),
        runtime.to_string(),
        "-o".into(),
        exe.to_string_lossy().into_owned(),
    ];
    if sys::host_system() == "Linux" {
        link.extend(["-ldl".into(), "-lpthread".into(), "-lm".into()]);
    }
    let link_code = run_fn(&link, &env_map)?;
    fs::write(report, format!("clang-exit: {link_code}\n"))
        .map_err(|e| format!("write {}: {e}", report.display()))?;
    let build_manifest = ir.with_file_name(format!(
        "{}.manifest.json",
        ir.file_name().unwrap().to_string_lossy()
    ));
    if link_code == 0 && api && build_manifest.is_file() {
        let bm = bootstrap::read_json(&build_manifest);
        let entry = bm
            .get_str("entry")
            .ok_or("invalid entry name in the staged build manifest")?;
        if entry.is_empty()
            || Path::new(entry).file_name().and_then(|s| s.to_str()) != Some(entry)
            || matches!(entry, "." | "..")
        {
            return Err("invalid entry name in the staged build manifest".into());
        }
        let dest = source
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .ok_or("cannot resolve build dir")?
            .join("build")
            .join(format!("{entry}.manifest.json"));
        fs::copy(&build_manifest, &dest)
            .map_err(|e| format!("copy {} -> {}: {e}", build_manifest.display(), dest.display()))?;
    }
    Ok(link_code)
}

pub fn compile_client(
    compiler: &str,
    objects: &str,
    runtime: &str,
    args: &[String],
    ir_only: bool,
) -> Result<i32, String> {
    compile_client_with_runner(compiler, objects, runtime, args, ir_only, |cmd, env_map| {
        let status = Command::new(&cmd[0])
            .args(&cmd[1..])
            .env_clear()
            .envs(env_map)
            .status()
            .map_err(|e| format!("spawn {}: {e}", cmd[0]))?;
        Ok(status.code().unwrap_or(1))
    })
}

pub fn target_artifacts_match(output: &Path, record: &Json) -> bool {
    let Some(map) = record.as_object() else {
        return false;
    };
    let resolved = sys::resolve_path(output).to_string_lossy().into_owned();
    if map.get("directory").and_then(|v| v.as_str()) != Some(resolved.as_str()) {
        return false;
    }
    let Some(hashes) = map.get("sha256").and_then(|v| v.as_object()) else {
        return false;
    };
    for req in ["objects.json", "library.cpk", "library.o"] {
        if !hashes.contains_key(req) {
            return false;
        }
    }
    for (name, digest_val) in hashes {
        let Some(exp) = digest_val.as_str() else {
            return false;
        };
        let p = output.join(name);
        if !p.is_file() || sha256::file_hash(&p).ok().as_deref() != Some(exp) {
            return false;
        }
    }
    true
}

fn checked_json(path: &Path) -> Result<Json, String> {
    let bytes = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    json::parse_unique(&bytes).map_err(|e| format!("parse {}: {e}", path.display()))
}

fn checked_toml(path: &Path) -> Result<Json, String> {
    toml::read_file(path)
}

fn selected_provider_identity(objects: &Path, receipt_path: &Path) -> Result<Json, String> {
    let receipt = checked_json(receipt_path)?;
    if receipt.get_str("status") != Some("built") {
        return Err("selected stage receipt is not built".into());
    }
    let inputs = receipt.get("inputs").ok_or("stage receipt missing inputs")?;
    let digest = sha256::file_hash(objects).map_err(|e| format!("hash {}: {e}", objects.display()))?;
    if inputs.get_str("object_configuration_sha256") != Some(&digest) {
        return Err("target inputs differ from the selected stage receipt".into());
    }
    inputs.get("library_provider").cloned().ok_or("stage receipt missing library_provider".into())
}

/// The returned LLVM path/digest are admitted through the stage and producer receipts.
pub fn selected_library_ir(
    ctx: &BootstrapContext,
    objects: &Path,
    stage_receipt: Option<&Path>,
) -> Result<crate::base_artifact::LibraryIr, String> {
    let configuration = checked_json(objects)?;
    let identity = match stage_receipt {
        Some(receipt) => selected_provider_identity(objects, receipt)?,
        None => ctx.runtime_provider()?.identity,
    };
    let provider = crate::base_artifact::selected_provider(ctx, &configuration, &identity)?;
    crate::base_artifact::library_ir(provider.provider())
}

fn validate_target_library(
    output: &Path,
    package: &Json,
    provider: &crate::bootstrap::ProviderInfo,
    triple: &str,
    reclaim: bool,
    entry: &[u8],
) -> Result<Json, String> {
    let metadata = bootstrap_objects::packed_provider_metadata(&output.join("library.cpk"), package)?;
    let native_package = fs::read(&provider.interface_package).map_err(|e| format!("read provider package: {e}"))?;
    let native = PackedInterfaces::parse(&native_package)?.full_metadata()?;
    let word_size = if triple == "wasm32-unknown-unknown" { 32 } else { 64 };
    let endian = if triple == "powerpc64-unknown-linux-gnu" { "big" } else { "little" };
    if metadata.get_i64("schema") != Some(1)
        || metadata.get("runtime_abi") != native.get("runtime_abi")
        || metadata.get_str("target") != Some(triple)
        || metadata.get_i64("word_size") != Some(word_size)
        || metadata.get_str("endian") != Some(endian)
        || metadata.get_bool("reclaim") != Some(reclaim)
        || metadata.get_bool("self_describing") != Some(true)
    {
        return Err("base library producer emitted a different target, ABI or ownership mode".into());
    }
    let obj_name = bootstrap_objects::provider_object_file(output, None);
    for (name, field) in [(obj_name, "object_content_hash"), ("library.ll", "ir_content_hash")] {
        let bytes = fs::read(output.join(name)).map_err(|e| format!("read target {name}: {e}"))?;
        if metadata.get_str(field) != Some(crate::bootstrap_interfaces::content_hash(&bytes).as_str()) {
            return Err(format!("target {name} differs from its packed ABI"));
        }
    }
    let original_sources: BTreeMap<_, _> = native.get("interfaces").and_then(Json::as_array)
        .ok_or("provider has no source interfaces")?.iter()
        .map(|row| Ok((row.get_str("module").ok_or("provider interface has no module")?,
            row.get("interface").and_then(|i| i.get_str("source_hash")).ok_or("provider interface has no source hash")?)))
        .collect::<Result<_, String>>()?;
    for row in metadata.get("interfaces").and_then(Json::as_array).ok_or("target has no source interfaces")? {
        let module = row.get_str("module").ok_or("target interface has no module")?;
        let actual = row.get("interface").and_then(|i| i.get_str("source_hash"));
        let entry_hash = crate::bootstrap_interfaces::content_hash(entry);
        let expected = if module == "CinchBaseObject" { Some(entry_hash.as_str()) } else { original_sources.get(module).copied() };
        if expected.is_none() || actual != expected {
            return Err(format!("target interface source differs from the selected producer: {module}"));
        }
    }
    Ok(metadata)
}

// The native provider roots an implementation of Dispose for TCP sockets.
// Its presence alone pulls bounded TCP into the artifact, before the test
// program is considered. Project only the generated base entry and root
// requests. User imports and the producer's target checks remain intact.
fn wasm_base_inputs(entry: &[u8], mut roots: Json) -> Result<(Vec<u8>, Vec<u8>), String> {
    let source = std::str::from_utf8(entry).map_err(|e| e.to_string())?;
    let projected: String = source.split_inclusive('\n')
        .filter(|line| !line.starts_with("import effect/net as BaseM"))
        .collect();
    let sections = roots.as_object_mut().ok_or("expected provider roots object")?;
    for (name, key) in [("units", "symbol"), ("dictionaries", "symbol"), ("methods", "class")] {
        if let Some(rows) = sections.get_mut(name) {
            rows.as_array_mut().ok_or("expected provider root array")?.retain(|row| {
                !row.get_str(key).is_some_and(|s| s.starts_with("effect/net."))
            });
        }
    }
    Ok((projected.into_bytes(), bootstrap_objects::canonical(&roots)))
}

#[test]
fn wasm_base_excludes_native_socket_roots_only() {
    let roots = json::parse_unique(r#"{"schema":1,"dictionaries":[{"symbol":"effect/net.Dispose_SocketHandle"},{"symbol":"effect/network.Other"}],"units":[]}"#).unwrap();
    let input = b"import effect/net as BaseM2\nimport effect/network as BaseM3\nexport marker\n";
    let (entry, projected) = wasm_base_inputs(input, roots).unwrap();
    assert_eq!(entry, b"import effect/network as BaseM3\nexport marker\n");
    let text = String::from_utf8(projected).unwrap();
    assert!(!text.contains("SocketHandle"));
    assert!(text.contains("effect/network.Other"));
}

pub fn test_target_inputs(
    ctx: &BootstrapContext,
    directory: &Path,
    objects: &Path,
    triple_arg: &str,
    reclaim: bool,
    stage_receipt: Option<&Path>,
) -> Result<i32, String> {
    let supported = [
        "aarch64-apple-darwin", "x86_64-apple-darwin",
        "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
        "i686-unknown-linux-gnu", "armv6-unknown-linux-gnueabihf",
        "riscv64-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu",
        "powerpc64-unknown-linux-gnu", "s390x-unknown-linux-gnu",
        "mips-unknown-linux-gnu", "mipsel-unknown-linux-gnu",
        "mips64-unknown-linux-gnuabi64", "mips64el-unknown-linux-gnuabi64",
        "loongarch64-unknown-linux-gnu",
        "x86_64-unknown-freebsd", "aarch64-unknown-freebsd",
        "i386-unknown-freebsd", "armv7-unknown-freebsd-eabihf",
        "x86_64-unknown-openbsd", "aarch64-unknown-openbsd",
        "i386-unknown-openbsd", "armv7-unknown-openbsd-eabihf",
        "powerpc64-unknown-openbsd", "riscv64-unknown-openbsd",
        "x86_64-unknown-netbsd", "aarch64-unknown-netbsd",
        "i386-unknown-netbsd", "armv7-unknown-netbsd-eabihf",
        "x86_64-unknown-dragonfly",
        "x86_64-unknown-illumos", "x86_64-pc-solaris",
        "x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc", "i686-pc-windows-msvc",
        "powerpc64-ibm-aix",
        "wasm32-unknown-unknown", "wasm64-unknown-unknown",
    ];
    let configuration = checked_json(objects)?;
    let triple = if triple_arg == "native" {
        configuration.get_str("target").ok_or("objects missing target")?
    } else { triple_arg };
    if !supported.contains(&triple) { return Err(format!("unsupported target {triple:?}")); }
    let identity = match stage_receipt {
        Some(receipt) => selected_provider_identity(objects, receipt)?,
        None => {
            let selected = ctx.runtime_provider()?;
            if configuration != selected.configuration {
                return Err("target inputs differ from the selected base library".into());
            }
            selected.identity
        }
    };
    let admitted_provider = crate::base_artifact::selected_provider(ctx, &configuration, &identity)?;
    let provider = admitted_provider.provider();
    let native = provider.object.parent().ok_or("invalid provider object path")?;
    let producer = native.join("cinch");
    let roots = native.join("roots.json");
    let current = identity.get_str("kind") == Some("current-base-artifact");
    let entry_owned;
    let p = native.join("library/CinchBaseObject.cinch");
    let entry: &[u8] = if p.is_file() {
        entry_owned = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        &entry_owned
    } else if current {
        bootstrap_objects::ARTIFACT_ENTRY
    } else {
        bootstrap_objects::ENTRY
    };
    let (package, producer_base) = if current {
        let base_dir = native.join("base");
        (checked_toml(&base_dir.join("package.toml"))?, base_dir)
    } else {
        let snapshot = bootstrap_objects::source_snapshot(ctx, identity.get("producer").ok_or("missing producer lock")?)?;
        let prelude_dir = bootstrap::base_library_root(&snapshot);
        (checked_toml(&prelude_dir.join("package.toml"))?, prelude_dir)
    };
    let projected = if matches!(triple, "wasm32-unknown-unknown" | "wasm64-unknown-unknown") {
        Some(wasm_base_inputs(entry, checked_json(&roots)?)?)
    } else {
        None
    };
    let entry = projected.as_ref().map_or(entry, |(source, _)| source.as_slice());
    let clang_name = env::var("CINCH_CLANG").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "clang".into());
    let clang = sys::which(&clang_name).ok_or("missing clang for the requested target")?;
    let version = Command::new(&clang).arg("--version").output().map_err(|e| format!("clang --version: {e}"))?;
    if !version.status.success() { return Err("clang --version failed".into()); }
    let key_json = Json::Array(vec![
        identity.clone(), configuration.clone(), Json::Str(sha256::digest(entry)),
        Json::Str(clang.to_string_lossy().into_owned()),
        Json::Str(String::from_utf8_lossy(&version.stdout).into_owned()),
    ]);
    let key_json = match &projected {
        Some((_, requests)) => Json::Array(vec![key_json, Json::Str(sha256::digest(requests))]),
        None => key_json,
    };
    let key = sha256::digest(key_json.to_canonical().as_bytes());
    let mut root = directory.join("target-libraries");
    if let Some(shared) = stage_receipt.and_then(Path::parent).and_then(Path::parent).map(|p| p.join("target-libraries")) {
        let _ = fs::create_dir_all(&shared);
        if sys::is_writable(&shared) { root = shared; }
    }
    let mut output = root.join(key).join(triple);
    if !reclaim { output = output.join("no-reclaim"); }
    let project = output.join("library");
    fs::create_dir_all(&project).map_err(|e| format!("create {}: {e}", project.display()))?;
    let manifest = output.join("library.cpk");
    let config = output.join("objects.json");
    let lock = OpenOptions::new().create(true).append(true).open(output.join(".lock"))
        .map_err(|e| format!("open target lock: {e}"))?;
    flock_file(&lock, LOCK_EX).map_err(|e| format!("flock target lock: {e}"))?;
    let receipt = output.join("artifacts.json");
    let record = bootstrap::read_json(&receipt);
    let reusable = target_artifacts_match(&output, &record)
        && record.get("producer") == Some(&identity)
        && record.get_str("target") == Some(triple)
        && record.get_bool("reclaim") == Some(reclaim)
        && record.get("sha256").and_then(|s| s.get_str("library.ll")).is_some();
    if !reusable {
        let source = project.join("CinchBaseObject.cinch");
        fs::write(&source, entry).map_err(|e| format!("write {}: {e}", source.display()))?;
        let roots = if let Some((_, requests)) = &projected {
            let path = output.join("target-roots.json");
            fs::write(&path, requests).map_err(|e| format!("write {}: {e}", path.display()))?;
            path
        } else {
            roots
        };
        let mut command = vec![
            producer.to_string_lossy().into_owned(), "emit-object".into(), source.to_string_lossy().into_owned(),
            "--target".into(), triple.into(), "--interface-package-only".into(),
            "--interface-package-private".into(), "CinchBaseObject".into(), "--opt-level".into(), "2".into(),
        ];
        if !reclaim { command.push("--no-reclaim".into()); }
        command.extend(["--object-roots".into(), roots.to_string_lossy().into_owned(),
            "-o".into(), output.join("library.o").to_string_lossy().into_owned()]);
        let environment = BTreeMap::from([
            ("CINCH_CLANG".into(), clang.to_string_lossy().into_owned()),
            ("CINCH_BASE".into(), producer_base.to_string_lossy().into_owned()),
        ]);
        let code = ctx.run_cmd(&command, &project, &output.join("build.log"), false, Some(&environment))?;
        if code != 0 { return Err(format!("building {triple} base library failed (exit {code}): {}", output.join("build.log").display())); }
        validate_target_library(&output, &package, &provider, triple, reclaim, entry)?;
        let library = output.join("library.o");
        bootstrap::write_json(&config, &json::obj([
            ("schema", Json::Int(1)), ("target", Json::Str(triple.into())),
            ("object", Json::Str(library.to_string_lossy().into_owned())),
            ("metadata", Json::Str(manifest.to_string_lossy().into_owned())),
            ("object_sha256", Json::Str(sha256::file_hash(&library).map_err(|e| e.to_string())?)),
            ("metadata_sha256", Json::Str(sha256::file_hash(&manifest).map_err(|e| e.to_string())?)),
        ]))?;
        let mut hashes = BTreeMap::new();
        for name in ["objects.json", "library.cpk", "library.o", "library.ll"] {
            hashes.insert(name.into(), Json::Str(sha256::file_hash(&output.join(name)).map_err(|e| format!("hash {name}: {e}"))?));
        }
        bootstrap::write_json(&receipt, &json::obj([
            ("directory", Json::Str(sys::resolve_path(&output).to_string_lossy().into_owned())),
            ("producer", identity.clone()), ("target", Json::Str(triple.into())),
            ("reclaim", Json::Bool(reclaim)), ("sha256", Json::Object(hashes)),
        ]))?;
    } else {
        validate_target_library(&output, &package, &provider, triple, reclaim, entry)?;
    }
    let actual = checked_json(&config)?;
    if actual.get_str("target") != Some(triple)
        || actual.get_str("object") != Some(output.join("library.o").to_string_lossy().as_ref())
        || actual.get_str("metadata") != Some(manifest.to_string_lossy().as_ref())
        || actual.get_str("object_sha256") != Some(sha256::file_hash(&output.join("library.o")).map_err(|e| e.to_string())?.as_str())
        || actual.get_str("metadata_sha256") != Some(sha256::file_hash(&manifest).map_err(|e| e.to_string())?.as_str())
    { return Err("target configuration differs from its admitted artifacts".into()); }
    // Admission must still hold after the producer has consumed its retained source closure.
    crate::base_artifact::selected_provider(ctx, &configuration, &identity)?;
    println!("{}", json::obj([
        ("interfaces", Json::Str(manifest.to_string_lossy().into_owned())),
        ("objects", Json::Str(config.to_string_lossy().into_owned())),
    ]).to_python_default());
    Ok(0)
}

pub fn supports_source_mode(compiler: &Path, mode: &str) -> bool {
    let Ok(temp) = sys::TempDir::new("cinch-probe-") else {
        return false;
    };
    let Ok(env_map) = bootstrap::environment() else {
        return false;
    };
    Command::new(compiler)
        .args([mode, "missing.cinch", "unused.ll"])
        .current_dir(temp.path())
        .env_clear()
        .envs(&env_map)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()
        .and_then(|s| s.code())
        == Some(2)
}

pub fn supports_check_types(compiler: &Path) -> bool {
    supports_source_mode(compiler, "--check-types")
}

pub fn standalone_inputs(
    directory: &Path,
    compiler: &Path,
    manifest: &Path,
    objects: &Path,
    runtime: &Path,
) -> Result<String, String> {
    fs::create_dir_all(directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
    for (name, source) in [
        ("cinch", compiler),
        ("base.cpk", manifest),
        ("base-objects.json", objects),
        ("libcinchruntime.a", runtime),
    ] {
        let path = directory.join(name);
        let canonical_src = fs::canonicalize(source)
            .map_err(|e| format!("canonicalize {}: {e}", source.display()))?;
        if path.symlink_metadata().is_ok() {
            if let Ok(existing) = fs::canonicalize(&path) {
                if existing == canonical_src {
                    continue;
                }
            }
            let _ = fs::remove_file(&path);
        }
        std::os::unix::fs::symlink(&canonical_src, &path)
            .map_err(|e| format!("symlink {}: {e}", path.display()))?;
    }
    Ok(directory.to_string_lossy().into_owned())
}

pub fn write_wrapper(
    wrapper: &Path,
    compiler: &Path,
    objects: &Path,
    runtime: &Path,
    library_artifact: Option<&Path>,
) -> Result<(), String> {
    let ir_only = supports_source_mode(compiler, "--emit-ir-only");
    let receipt = compiler
        .parent()
        .map(|p| p.join("stage.json"))
        .unwrap_or_else(|| PathBuf::from("stage.json"));
    let stage_receipt = if receipt.is_file() {
        let inputs = bootstrap::read_json(&receipt);
        if inputs
            .get("inputs")
            .and_then(|i| i.get("library_provider"))
            .is_some()
        {
            Some(sys::resolve_path(&receipt))
        } else {
            None
        }
    } else {
        None
    };
    let self_bin = env::current_exe()
        .ok()
        .map(|p| sys::resolve_path(&p))
        .or_else(|| sys::find_sibling_bin("cinch-stage-targets"))
        .unwrap_or_else(|| PathBuf::from("cinch-stage-targets"));
    let wrapper_dir = sys::resolve_path(wrapper.parent().unwrap_or_else(|| Path::new(".")));
    let mut script = String::from("#!/bin/sh\nset -eu\n");
    script.push_str(&format!(
        "exec {} __frontend --compiler {} --objects {} --runtime {} --ir-only {} --wrapper-dir {}",
        sys::shlex_quote(&self_bin.to_string_lossy()),
        sys::shlex_quote(&compiler.to_string_lossy()),
        sys::shlex_quote(&objects.to_string_lossy()),
        sys::shlex_quote(&runtime.to_string_lossy()),
        if ir_only { "true" } else { "false" },
        sys::shlex_quote(&wrapper_dir.to_string_lossy()),
    ));
    if let Some(receipt) = library_artifact {
        script.push_str(&format!(" --library-artifact {}", sys::shlex_quote(&sys::resolve_path(receipt).to_string_lossy())));
    }
    if let Some(ref sr) = stage_receipt {
        script.push_str(&format!(
            " --stage-receipt {}",
            sys::shlex_quote(&sr.to_string_lossy())
        ));
    }
    script.push_str(" -- \"$@\"\n");
    fs::write(wrapper, script).map_err(|e| format!("write {}: {e}", wrapper.display()))?;
    sys::set_mode(wrapper, 0o755).map_err(|e| format!("chmod {}: {e}", wrapper.display()))?;
    Ok(())
}

pub fn selected_stage_inputs(
    ctx: &BootstrapContext,
    stage: u32,
    directory: &Path,
    compiler: &Path,
) -> Result<(Vec<u8>, Vec<u8>, PathBuf, PathBuf), String> {
    if stage < 2 {
        let provider = ctx.runtime_provider()?;
        let package = provider.interface_package;
        let mut cfg = provider
            .configuration
            .as_object()
            .cloned()
            .unwrap_or_default();
        cfg.insert(
            "metadata".into(),
            Json::Str(sys::resolve_path(&package).to_string_lossy().into_owned()),
        );
        cfg.insert(
            "metadata_sha256".into(),
            Json::Str(sha256::file_hash(&package).map_err(|e| format!("hash pkg: {e}"))?),
        );
        let manifest_bytes =
            fs::read(&package).map_err(|e| format!("read {}: {e}", package.display()))?;
        let cfg_bytes = Json::Object(cfg).to_canonical().into_bytes();
        return Ok((manifest_bytes, cfg_bytes, provider.object, provider.runtime));
    }

    let receipt = bootstrap::read_json(&directory.join("stage.json"));
    if receipt.get_str("status") != Some("built") {
        return Err(format!("missing build receipt for stage {stage}"));
    }
    let inputs = receipt.get("inputs").ok_or("receipt missing inputs")?;
    let manifest = directory.join("base.cpk");
    let objects = directory.join("base-objects.json");
    let config = bootstrap::read_json(&objects);
    for key in ["object", "metadata", "object_sha256", "metadata_sha256"] {
        if config.get(key).is_none() {
            return Err(format!("incomplete object configuration for stage {stage}"));
        }
    }
    let library = PathBuf::from(config.get_str("object").unwrap());
    let metadata = PathBuf::from(config.get_str("metadata").unwrap());
    let runtime = library.with_file_name("libcinchruntime.a");

    let checks: [(&Path, Option<&str>); 6] = [
        (compiler, receipt.get_str("executable_sha256")),
        (&manifest, inputs.get_str("interface_set_sha256")),
        (&objects, inputs.get_str("object_configuration_sha256")),
        (&library, config.get_str("object_sha256")),
        (&metadata, config.get_str("metadata_sha256")),
        (&runtime, inputs.get_str("runtime_archive_sha256")),
    ];
    for (path, expected) in checks {
        if !path.is_file() || sha256::file_hash(path).ok().as_deref() != expected {
            return Err(format!(
                "stage {stage} input differs from its receipt: {}",
                path.display()
            ));
        }
    }
    let manifest_bytes =
        fs::read(&manifest).map_err(|e| format!("read {}: {e}", manifest.display()))?;
    let object_bytes =
        fs::read(&objects).map_err(|e| format!("read {}: {e}", objects.display()))?;
    Ok((manifest_bytes, object_bytes, library, runtime))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetRow {
    pub target: String,
    pub exit: i32,
    pub passed: usize,
    pub failed: Vec<String>,
    pub failed_count: usize,
    pub standalone_invocations: Option<usize>,
    pub selected_invocations: Option<usize>,
}

impl TargetRow {
    pub fn to_json(&self) -> Json {
        let mut map = BTreeMap::new();
        map.insert("target".into(), Json::Str(self.target.clone()));
        map.insert("exit".into(), Json::Int(self.exit as i128));
        map.insert("passed".into(), Json::Int(self.passed as i128));
        map.insert(
            "failed".into(),
            Json::Array(self.failed.iter().cloned().map(Json::Str).collect()),
        );
        map.insert("failed_count".into(), Json::Int(self.failed_count as i128));
        if let Some(s) = self.standalone_invocations {
            map.insert("standalone_invocations".into(), Json::Int(s as i128));
        }
        if let Some(s) = self.selected_invocations {
            map.insert("selected_invocations".into(), Json::Int(s as i128));
        }
        Json::Object(map)
    }
}

pub fn parse_cargo_test_output(target: &str, exit: i32, text: &str) -> TargetRow {
    let mut last_summary: Option<(usize, usize)> = None;
    let mut failed = Vec::new();
    let mut ok_lines = 0usize;

    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if let Some(rest) = line
            .strip_prefix("test result: ok. ")
            .or_else(|| line.strip_prefix("test result: FAILED. "))
        {
            if let Some((p, f)) = parse_summary_counts(rest) {
                last_summary = Some((p, f));
            }
        } else if let Some(rest) = line.strip_prefix("test ") {
            if let Some(name) = rest.strip_suffix(" ... FAILED") {
                if !name.is_empty() && !name.contains(char::is_whitespace) {
                    failed.push(name.to_string());
                }
            } else if let Some(name) = rest.strip_suffix(" ... ok") {
                if !name.is_empty() && !name.contains(char::is_whitespace) {
                    ok_lines += 1;
                }
            }
        }
    }

    let (passed, failed_count) = match last_summary {
        Some((p, f)) => (p, f),
        None => (ok_lines, failed.len()),
    };

    TargetRow {
        target: target.to_string(),
        exit,
        passed,
        failed,
        failed_count,
        standalone_invocations: None,
        selected_invocations: None,
    }
}

fn parse_summary_counts(rest: &str) -> Option<(usize, usize)> {
    let (p_str, after_p) = rest.split_once(" passed; ")?;
    let (f_str, _) = after_p.split_once(" failed;")?;
    Some((p_str.parse().ok()?, f_str.parse().ok()?))
}

pub fn setup_target_env(
    ctx: &BootstrapContext,
    stage: u32,
    out: &Path,
    tree: &Path,
    compiler_opt: Option<&Path>,
) -> Result<BTreeMap<String, String>, String> {
    let directory = ctx.build.join(format!("stage{stage}"));
    let (compiler, (manifest_bytes, object_bytes, library, runtime)) = match compiler_opt {
        None => {
            let c = directory.join("cinch");
            let inputs = selected_stage_inputs(ctx, stage, &directory, &c)?;
            (c, inputs)
        }
        Some(c) => {
            let inputs = selected_stage_inputs(ctx, 0, &directory, c)?;
            (c.to_path_buf(), inputs)
        }
    };
    let manifest = out.join("base.cpk");
    fs::write(&manifest, &manifest_bytes)
        .map_err(|e| format!("write {}: {e}", manifest.display()))?;
    let objects = out.join("base-objects.json");
    fs::write(&objects, &object_bytes)
        .map_err(|e| format!("write {}: {e}", objects.display()))?;
    let wrapper = out.join("frontend");
    write_wrapper(&wrapper, &compiler, &objects, &runtime, ctx.library_artifact.as_deref())?;

    let stage_receipt = directory.join("stage.json");
    let selected_receipt = (compiler_opt.is_none() && stage >= 2).then_some(stage_receipt.as_path());
    let library_ir = selected_library_ir(ctx, &objects, selected_receipt)?;
    let mut env_map: BTreeMap<String, String> = bootstrap::environment()?
        .into_iter()
        .filter(|(k, _)| !k.starts_with("CINCH_TEST_") && !k.starts_with("CINCH_TYPED_MUTATION_"))
        .collect();
    let standalone = standalone_inputs(&out.join("standalone"), &compiler, &manifest, &objects, &runtime)?;
    env_map.insert("CINCH_TEST_STANDALONE".into(), standalone);
    env_map.insert(
        "CINCH_TEST_CHECK_TYPES".into(),
        if supports_check_types(&compiler) {
            "1".into()
        } else {
            "0".into()
        },
    );
    let wrapper_str = wrapper.to_string_lossy().into_owned();
    env_map.insert("CINCH_TEST_COMPILER".into(), wrapper_str.clone());
    env_map.insert("CINCH_TEST_TARGET_INPUTS".into(), wrapper_str);
    env_map.insert(
        "CINCH_TEST_INTERFACES".into(),
        manifest.to_string_lossy().into_owned(),
    );
    // Pure mutation verification uses the admitted raw compiler, not the
    // object-emitting wrapper. Only its two real staged consumers receive it.
    env_map.insert("CINCH_TYPED_MUTATION_STAGED".into(), compiler.to_string_lossy().into_owned());
    env_map.insert("CINCH_TYPED_MUTATION_INTERFACES".into(), manifest.to_string_lossy().into_owned());
    env_map.insert(
        "CINCH_TEST_OBJECTS".into(),
        objects.to_string_lossy().into_owned(),
    );
    env_map.insert(
        "CINCH_TEST_RUNTIME_ARCHIVE".into(),
        runtime.to_string_lossy().into_owned(),
    );
    env_map.insert(
        "CINCH_TEST_LIBRARY_OBJECT".into(),
        library.to_string_lossy().into_owned(),
    );
    env_map.insert(
        "CINCH_TEST_SOURCE_ROOT".into(),
        tree.join("seed").to_string_lossy().into_owned(),
    );
    env_map.insert("CINCH_TEST_LIBRARY_IR".into(), library_ir.path.to_string_lossy().into_owned());
    env_map.insert("CINCH_TEST_LIBRARY_IR_SHA256".into(), library_ir.sha256);
    Ok(env_map)
}

fn target_environment(target: &str, environment: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let staged_mutation = matches!(target,
        "typed_mutation_installed" | "bootstrap_native_dictionary_evaluator");
    environment.iter()
        .filter(|(key, _)| staged_mutation || !key.starts_with("CINCH_TYPED_MUTATION_"))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

pub fn run_in_slot(
    target: &str,
    env_map: &BTreeMap<String, String>,
    out: &Path,
    cargo_target: &Path,
    tree: &Path,
) -> Result<TargetRow, String> {
    let fixtures = out.join("fixtures").join(target);
    fs::create_dir_all(&fixtures).map_err(|e| format!("create {}: {e}", fixtures.display()))?;
    let log = out.join(format!("{target}.log"));
    let mut e = target_environment(target, env_map);
    e.insert("TMPDIR".into(), fixtures.to_string_lossy().into_owned());
    e.insert(
        "CINCH_TEST_API_EMIT_INTERFACES".into(),
        if target.starts_with("interface_") {
            "1".into()
        } else {
            "0".into()
        },
    );
    let file = fs::File::create(&log).map_err(|e| format!("create {}: {e}", log.display()))?;
    let stderr_file = file.try_clone().map_err(|e| format!("clone log fd: {e}"))?;
    let mut command = Command::new("cargo");
    command.args([
        "test",
        "--target-dir",
        &cargo_target.to_string_lossy(),
        "--test",
        target,
        "--",
        "--include-ignored",
        "--test-threads=1",
    ]);
    if let Some(filter) = env_map.get("CINCH_STAGE_TEST_FILTER") {
        command.arg(filter);
    }
    command
        .current_dir(tree.join("seed"))
        .env_clear()
        .envs(&e)
        .stdout(Stdio::from(file))
        .stderr(Stdio::from(stderr_file));
    let mut child = crate::sys::spawn_retry_etxtbsy(&mut command)
        .map_err(|e| format!("run cargo test {target}: {e}"))?;
    let status = child
        .wait()
        .map_err(|e| format!("wait cargo test {target}: {e}"))?;
    let code = status.code().unwrap_or(1);
    let text = fs::read(&log)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let mut row = parse_cargo_test_output(target, code, &text);
    if env_map.contains_key("CINCH_STAGE_TEST_FILTER") && row.passed == 0 && row.failed_count == 0 {
        row.exit = 1;
        row.failed.push("test filter selected no tests".into());
        row.failed_count = 1;
    }
    Ok(row)
}

pub fn run_target_with_slot(
    target: &str,
    env_map: &BTreeMap<String, String>,
    out: &Path,
    cargo_target: &Path,
    tree: &Path,
) -> Result<TargetRow, String> {
    let _guard = build_slots::acquire_slot(&format!("target {target}"), Duration::from_millis(250))?;
    run_in_slot(target, env_map, out, cargo_target, tree)
}

pub fn run_with_receipts(
    target: &str,
    env_map: &BTreeMap<String, String>,
    out: &Path,
    cargo_target: &Path,
    tree: &Path,
    receipts: &Path,
) -> Result<TargetRow, String> {
    let directory = receipts.join(target);
    let corpus = directory.join("standalone");
    let mut e = env_map.clone();
    e.insert(
        "CINCH_TEST_INVOCATIONS".into(),
        directory.to_string_lossy().into_owned(),
    );
    e.insert(
        "CINCH_TEST_CORPUS_REPORTS".into(),
        corpus.to_string_lossy().into_owned(),
    );
    let mut row = run_target_with_slot(target, &e, out, cargo_target, tree)?;
    let mut standalone_inv = 0usize;
    if let Ok(entries) = fs::read_dir(&corpus) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Some(runs) = bootstrap::read_json(&p).get("runs").and_then(|v| v.as_array())
                {
                    standalone_inv += runs.len();
                }
            }
        }
    }
    let mut direct_inv = 0usize;
    if let Ok(entries) = fs::read_dir(&directory) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                direct_inv += 1;
            }
        }
    }
    row.standalone_invocations = Some(standalone_inv);
    row.selected_invocations = Some(direct_inv + standalone_inv);
    Ok(row)
}

pub fn prebuild_targets(
    targets: &[String],
    env_map: &BTreeMap<String, String>,
    out: &Path,
    cargo_target: &Path,
    tree: &Path,
) {
    let mut cmd = Command::new("cargo");
    cmd.args([
        "test",
        "--no-run",
        "--target-dir",
        &cargo_target.to_string_lossy(),
    ]);
    for target in targets {
        cmd.args(["--test", target]);
    }
    if let Ok(file) = fs::File::create(out.join("prebuild.log")) {
        if let Ok(stderr_file) = file.try_clone() {
            let _ = cmd
                .current_dir(tree.join("seed"))
                .env_clear()
                .envs(env_map.iter().filter(|(key, _)| !key.starts_with("CINCH_TYPED_MUTATION_")))
                .stdout(Stdio::from(file))
                .stderr(Stdio::from(stderr_file))
                .status();
        }
    }
}

pub fn all_targets(tree: &Path) -> Result<Vec<String>, String> {
    let tests_dir = tree.join("seed/tests");
    let mut targets = Vec::new();
    for entry in fs::read_dir(&tests_dir).map_err(|e| format!("read {}: {e}", tests_dir.display()))? {
        let entry = entry.map_err(|e| format!("read_dir: {e}"))?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if TOOLING_TARGETS.contains(&stem) {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap_or_default();
        if source.contains("mod common;") || source.contains("mod corpus_frontend;") {
            targets.push(stem.to_string());
        }
    }
    targets.sort();
    Ok(targets)
}

pub fn integration_targets(tree: &Path) -> Result<Vec<String>, String> {
    let env_map = bootstrap::environment()?;
    let out = Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1", "--no-deps"])
        .current_dir(tree.join("seed"))
        .env_clear()
        .envs(&env_map)
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let metadata = json::parse(&text).map_err(|e| format!("parse cargo metadata: {e}"))?;
    let packages = metadata
        .get("packages")
        .and_then(|v| v.as_array())
        .ok_or("cargo metadata missing packages")?;
    let pkg = packages
        .iter()
        .find(|p| p.get_str("name") == Some("cinch"))
        .ok_or("cinch package not found in cargo metadata")?;
    let mut targets = Vec::new();
    if let Some(arr) = pkg.get("targets").and_then(|v| v.as_array()) {
        for target in arr {
            let is_test = target
                .get("kind")
                .and_then(|v| v.as_array())
                .map_or(false, |ks| ks.iter().any(|k| k.as_str() == Some("test")));
            if is_test {
                if let Some(name) = target.get_str("name") {
                    targets.push(name.to_string());
                }
            }
        }
    }
    targets.sort();
    Ok(targets)
}

pub struct RunTargetsArgs {
    pub stage: u32,
    pub out: PathBuf,
    pub jobs: usize,
    pub cargo_target: Option<PathBuf>,
    pub tree: PathBuf,
    pub compiler: Option<PathBuf>,
    pub all: bool,
    pub all_integration: bool,
    pub allow_dirty: bool,
    pub targets: Vec<String>,
    pub test_filter: Option<String>,
}

pub fn run_targets(ctx: &BootstrapContext, args: RunTargetsArgs) -> Result<i32, String> {
    if !args.allow_dirty {
        let mut command = if args.tree.join(".jj/repo").is_file() && !args.tree.join(".git").exists() {
            let mut command = Command::new("jj");
            command.args(["diff", "--summary", "--"]);
            command
        } else {
            let mut command = Command::new("git");
            command.args(["-c", "core.fsmonitor=false", "status", "--porcelain", "--"]);
            command
        };
        let output = command
            .args(["compiler", "seed", "tooling", "tools", "flake.nix", "devenv.nix", ".github"])
            .current_dir(&args.tree)
            .output()
            .map_err(|error| format!("cannot inspect working tree: {error}"))?;
        if !output.status.success() {
            return Err(format!("cannot inspect working tree: {}", String::from_utf8_lossy(&output.stderr)));
        }
        let dirty = String::from_utf8_lossy(&output.stdout);
        if !dirty.trim().is_empty() {
            eprintln!("refusing to measure a dirty tree: {}", dirty.lines().take(8).collect::<Vec<_>>().join(" "));
            eprintln!("commit the change or pass --allow-dirty");
            return Ok(2);
        }
    }

    let targets = if args.all_integration {
        integration_targets(&args.tree)?
    } else if args.all {
        all_targets(&args.tree)?
    } else {
        args.targets
    };
    if targets.is_empty() {
        return Err("name targets, pass --all, or pass --all-integration".into());
    }

    let lock_path = ctx.build.join(".lock");
    let _suite_lock = if sys::is_writable(&ctx.build) || !ctx.build.exists() {
        if let Some(parent) = lock_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&lock_path)
            .map_err(|e| format!("open {}: {e}", lock_path.display()))?;
        if flock_file(&f, LOCK_SH | LOCK_NB).is_err() {
            eprintln!("refusing to measure: a build holds {}", lock_path.display());
            return Ok(3);
        }
        Some(f)
    } else {
        None
    };

    fs::create_dir_all(&args.out).map_err(|e| format!("create {}: {e}", args.out.display()))?;
    let out_resolved = sys::resolve_path(&args.out);
    let cargo_target = args
        .cargo_target
        .unwrap_or_else(|| args.tree.join("seed/target"));
    let compiler_resolved = args.compiler.as_deref().map(sys::resolve_path);

    let mut env_map = setup_target_env(
        ctx,
        args.stage,
        &out_resolved,
        &args.tree,
        compiler_resolved.as_deref(),
    )?;
    if let Some(filter) = args.test_filter {
        env_map.insert("CINCH_STAGE_TEST_FILTER".into(), filter);
    } else {
        env_map.remove("CINCH_STAGE_TEST_FILTER");
    }
    prebuild_targets(&targets, &env_map, &out_resolved, &cargo_target, &args.tree);

    let receipts_dir = if args.all_integration {
        let dir = out_resolved.join(format!("invocations-{}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        Some(dir)
    } else {
        None
    };

    let queue = Arc::new(Mutex::new(0usize));
    let rows = Arc::new(Mutex::new(Vec::<TargetRow>::new()));
    let first_err: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let workers = args.jobs.max(1).min(targets.len());

    thread::scope(|scope| {
        for _ in 0..workers {
            let queue = Arc::clone(&queue);
            let rows = Arc::clone(&rows);
            let first_err = Arc::clone(&first_err);
            let targets = &targets;
            let env_map = &env_map;
            let out_resolved = &out_resolved;
            let cargo_target = &cargo_target;
            let tree = &args.tree;
            let receipts_dir = &receipts_dir;
            scope.spawn(move || loop {
                let idx = {
                    let mut g = queue.lock().unwrap();
                    if *g >= targets.len() {
                        break;
                    }
                    let cur = *g;
                    *g += 1;
                    cur
                };
                let target = &targets[idx];
                let res = match receipts_dir {
                    Some(ref r) => run_with_receipts(target, env_map, out_resolved, cargo_target, tree, r),
                    None => run_target_with_slot(target, env_map, out_resolved, cargo_target, tree),
                };
                match res {
                    Ok(row) => {
                        println!(
                            "{}: exit={} passed={} failed={}",
                            row.target, row.exit, row.passed, row.failed_count
                        );
                        rows.lock().unwrap().push(row);
                    }
                    Err(e) => {
                        let mut err_g = first_err.lock().unwrap();
                        if err_g.is_none() {
                            *err_g = Some(e);
                        }
                    }
                }
            });
        }
    });

    if let Some(err) = Arc::try_unwrap(first_err).unwrap().into_inner().unwrap() {
        return Err(err);
    }
    let mut final_rows = Arc::try_unwrap(rows).unwrap().into_inner().unwrap();
    final_rows.sort_by(|a, b| a.target.cmp(&b.target));
    let summary_json = Json::Array(final_rows.iter().map(|r| r.to_json()).collect());
    fs::write(
        out_resolved.join("summary.json"),
        summary_json.to_pretty_indent(1),
    )
    .map_err(|e| format!("write summary.json: {e}"))?;
    let passing = final_rows.iter().filter(|r| r.exit == 0).count();
    println!("targets passing: {passing} / {}", final_rows.len());
    Ok(if passing == final_rows.len() { 0 } else { 1 })
}

// ---------------------------------------------------------------- verify_stage3 audited gate

fn matches_digest(path: Option<&Path>, expected: Option<&str>) -> bool {
    let (Some(p), Some(exp)) = (path, expected) else {
        return false;
    };
    if exp.is_empty() || !p.is_file() {
        return false;
    }
    sha256::file_hash(p).ok().as_deref() == Some(exp)
}

pub fn published_stage3_status(
    row: &Json,
    directory: &Path,
    interfaces_hash: &str,
    native_assertions: Option<&Json>,
    wrapper_name: &str,
) -> (String, String) {
    let status = row.get_str("status").unwrap_or("");
    if status == "running" {
        return (
            "running".into(),
            "Running the original target on the matching Stage3.".into(),
        );
    }
    if status == "failed" {
        return (
            "blocked".into(),
            "The original target reported a failure on the matching Stage3.".into(),
        );
    }
    let log_str = row.get_str("log");
    let log_path = log_str.map(Path::new);
    if row.get_i64("exit_code") != Some(0) || !matches_digest(log_path, row.get_str("log_sha256")) {
        return (
            "recheck".into(),
            "The selected run has no verified successful test log.".into(),
        );
    }
    let text = fs::read(log_path.unwrap())
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let mut summaries = Vec::new();
    let mut names = BTreeSet::new();
    let mut has_skipping = false;
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.starts_with("skipping ") {
            has_skipping = true;
        }
        if let Some(rest) = line.strip_prefix("test result: ok. ") {
            if let Some((p_str, after)) = rest.split_once(" passed; ") {
                if after.starts_with("0 failed; 0 ignored; 0 measured; 0 filtered out;") {
                    if let Ok(p) = p_str.parse::<usize>() {
                        summaries.push(p);
                    }
                }
            }
        } else if let Some(rest) = line.strip_prefix("test ") {
            if let Some((name, _)) = rest.split_once(" ...") {
                if !name.is_empty() && !name.contains(char::is_whitespace) {
                    names.insert(name.to_string());
                }
            }
        }
    }
    if names.is_empty() || summaries.len() != 1 || summaries[0] != names.len() {
        return (
            "recheck".into(),
            "The log does not account for all original test cases.".into(),
        );
    }

    let row_name = row.get_str("name").unwrap_or("");
    let receipts = row
        .get("invocation_receipts")
        .and_then(|v| v.as_object());
    let mut selected = BTreeSet::new();
    let expected_wrapper = directory.join(wrapper_name).to_string_lossy().into_owned();
    if let Some(rcpts) = receipts {
        for (filename, expected_val) in rcpts {
            let expected = expected_val.as_str();
            let path = directory.join("invocations").join(row_name).join(filename);
            if Path::new(filename).file_name().and_then(|s| s.to_str()) != Some(filename.as_str())
                || !matches_digest(Some(&path), expected)
            {
                return (
                    "recheck".into(),
                    "A selected-frontend invocation receipt is missing or changed.".into(),
                );
            }
            let record = bootstrap::read_json(&path);
            let inv = record.get("invocation");
            let inv_compiler = inv.and_then(|i| i.get_str("compiler"));
            let inv_ifaces = inv.and_then(|i| i.get_str("interfaces")).map(Path::new);
            if inv_compiler != Some(expected_wrapper.as_str())
                || !matches_digest(inv_ifaces, Some(interfaces_hash))
            {
                return (
                    "recheck".into(),
                    "A receipt does not match the audited compiler wrapper and interface set."
                        .into(),
                );
            }
            if let Some(test_name) = record.get_str("test") {
                selected.insert(test_name.to_string());
            }
        }
    }

    let native = native_assertions.and_then(|n| n.get(row_name));
    let reviewed = matches_digest(
        row.get_str("source").map(Path::new),
        native.and_then(|n| n.get_str("source_sha256")),
    );
    if reviewed
        && native.and_then(|n| n.get_bool("require_no_skips")) == Some(true)
        && has_skipping
    {
        return (
            "recheck".into(),
            "The required Rust API assertions include a skipped test.".into(),
        );
    }
    let mut direct = BTreeSet::new();
    if reviewed {
        if let Some(cases) = native
            .and_then(|n| n.get("cases"))
            .and_then(|c| c.as_object())
        {
            for name in &names {
                if !selected.contains(name) && cases.contains_key(name) {
                    direct.insert(name.clone());
                }
            }
        }
    }
    let mut covered = selected.clone();
    covered.extend(direct.iter().cloned());
    if selected.is_empty() || covered != names {
        let matching = selected.intersection(&names).count();
        return (
            "recheck".into(),
            format!(
                "{matching} of {} cases recorded a matching Cinch invocation. Remaining cases need a coverage review.",
                names.len()
            ),
        );
    }
    if !direct.is_empty() {
        let sel_s = if selected.len() == 1 { "" } else { "s" };
        let dir_s = if direct.len() == 1 { "" } else { "s" };
        return (
            "verified".into(),
            format!(
                "{} case{sel_s} passed with matching Stage3 invocations. The same run passed {} reviewed direct Rust API assertion{dir_s}.",
                selected.len(),
                direct.len()
            ),
        );
    }
    (
        "verified".into(),
        format!(
            "All {} original cases passed with matching Stage3 invocation receipts.",
            names.len()
        ),
    )
}

#[allow(clippy::type_complexity)]
fn stage3_artifacts(
    ctx: &BootstrapContext,
) -> Result<(PathBuf, PathBuf, PathBuf, PathBuf, BTreeMap<PathBuf, String>), String> {
    let stage = ctx.build.join("stage3");
    let receipt = bootstrap::read_json(&stage.join("stage.json"));
    let inputs = receipt
        .get("inputs")
        .cloned()
        .unwrap_or_else(|| Json::Object(BTreeMap::new()));
    let provider = inputs
        .get("library_provider")
        .cloned()
        .unwrap_or_else(|| Json::Object(BTreeMap::new()));
    let library_matches = if provider.get_str("kind") == Some("current-base-artifact") {
        if ctx.library_artifact.is_none() {
            return Err("this Stage3 requires its explicit --library-artifact receipt".into());
        }
        provider == ctx.runtime_provider()?.identity
    } else {
        ctx.library_artifact.is_none()
            && provider.get("producer")
                == Some(&bootstrap::read_json(
                    &ctx.root.join("compiler/pins/library-provider.lock.json"),
                ))
            && provider.get_str("roots_sha256")
                == sha256::file_hash(&ctx.root.join("compiler/pins/library-object-roots.json"))
                    .ok()
                    .as_deref()
    };
    let objects = stage.join("base-objects.json");
    let configuration = bootstrap::read_json(&objects);
    let selected = crate::base_artifact::selected_provider(ctx, &configuration, &provider)?;
    let live_src_sha = bootstrap::source_hash(&ctx.collect_compiler_sources(selected.runtime_artifact())?);
    if inputs.get_str("source_sha256") != Some(live_src_sha.as_str())
        || inputs.get_i64("built_by_stage") != Some(2)
        || inputs.get_i64("protocol") != Some(bootstrap::PROTOCOL)
        || inputs.get("host") != Some(&ctx.host)
        || !bootstrap::cached(&stage, &inputs)
        || !library_matches
    {
        return Err("Stage3 frontend tests require the current checked compiler and library".into());
    }
    let compiler = stage.join("cinch");
    let manifest = stage.join("base.cpk");
    let obj_path = PathBuf::from(configuration.get_str("object").ok_or("missing object")?);
    let meta_path = PathBuf::from(configuration.get_str("metadata").ok_or("missing metadata")?);
    let runtime = selected.runtime_archive().to_path_buf();
    let runtime_parent = runtime.parent().unwrap();
    let mut hashes = BTreeMap::new();
    if let Some(arts) = provider.get("artifacts").and_then(|v| v.as_object()) {
        for (name, dig) in arts {
            if let Some(s) = dig.as_str() {
                hashes.insert(runtime_parent.join(name), s.to_string());
            }
        }
    }
    let insert_req = |map: &mut BTreeMap<PathBuf, String>, p: PathBuf, v: Option<&str>| {
        if let Some(s) = v {
            map.insert(p, s.to_string());
        }
    };
    insert_req(
        &mut hashes,
        ctx.build.join("stage2/cinch"),
        inputs.get_str("builder_sha256"),
    );
    insert_req(&mut hashes, compiler.clone(), receipt.get_str("executable_sha256"));
    insert_req(&mut hashes, manifest.clone(), inputs.get_str("interface_set_sha256"));
    insert_req(
        &mut hashes,
        objects.clone(),
        inputs.get_str("object_configuration_sha256"),
    );
    insert_req(&mut hashes, obj_path, configuration.get_str("object_sha256"));
    insert_req(&mut hashes, meta_path, configuration.get_str("metadata_sha256"));
    insert_req(&mut hashes, runtime.clone(), inputs.get_str("runtime_archive_sha256"));
    if let Some(h) = inputs.get_str("interface_package_sha256") {
        hashes.insert(stage.join("base.cpk"), h.to_string());
    }
    if let Some(h) = inputs.get_str("packed_object_configuration_sha256") {
        hashes.insert(stage.join("base-objects.json"), h.to_string());
    }
    if inputs.get_str("builder_sha256") != receipt.get_str("executable_sha256")
        || hashes
            .iter()
            .any(|(p, exp)| sha256::file_hash(p).ok().as_deref() != Some(exp.as_str()))
    {
        return Err("Stage3 frontend test artifacts changed".into());
    }
    Ok((compiler, manifest, objects, runtime, hashes))
}

pub fn verify_stage3(
    ctx: &BootstrapContext,
    evidence: &Path,
    cargo_target: &Path,
    jobs: usize,
) -> Result<i32, String> {
    if jobs < 1 {
        return Err("Stage3 verification needs at least one worker".into());
    }
    let scope_path = ctx
        .root
        .join("compiler/evidence/current/current-frontend-acceptance-scope.json");
    let scope = bootstrap::read_json(&scope_path);
    let str_vec = |k: &str| -> Vec<String> {
        scope
            .get(k)
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    };
    let api = str_vec("interface_api_targets");
    let portable = str_vec("portable_targets");
    let mut targets = portable;
    targets.extend(api.iter().cloned());
    let mut required = str_vec("original_targets");
    required.extend(str_vec("new_targets_beyond_original"));
    let t_set: BTreeSet<&str> = targets.iter().map(String::as_str).collect();
    let r_set: BTreeSet<&str> = required.iter().map(String::as_str).collect();
    if targets.is_empty()
        || targets.len() != required.len()
        || r_set.len() != required.len()
        || t_set != r_set
        || Some(targets.len() as i64) != scope.get_i64("current_total_targets")
    {
        return Err("Stage3 test scope must cover every preserved portable target exactly once".into());
    }
    let native_assertions = scope
        .get("native_api_assertions")
        .cloned()
        .unwrap_or_else(|| Json::Object(BTreeMap::new()));
    if let Some(na_map) = native_assertions.as_object() {
        for (target, review) in na_map {
            let test = ctx.root.join("seed/tests").join(format!("{target}.rs"));
            if !t_set.contains(target.as_str())
                || !matches_digest(Some(&test), review.get_str("source_sha256"))
            {
                return Err(format!(
                    "Stage3 direct Rust assertions need a source review for {target}"
                ));
            }
        }
    }
    let (compiler, manifest, objects, runtime, mut hashes) = stage3_artifacts(ctx)?;
    if evidence.exists() {
        return Err(format!("evidence directory already exists: {}", evidence.display()));
    }
    fs::create_dir_all(evidence).map_err(|e| format!("create {}: {e}", evidence.display()))?;
    let fixtures = evidence.join("fixtures");
    fs::create_dir_all(&fixtures).map_err(|e| format!("create {}: {e}", fixtures.display()))?;
    let wrapper = evidence.join("frontend");
    write_wrapper(&wrapper, &compiler, &objects, &runtime, ctx.library_artifact.as_deref())?;
    hashes.insert(
        wrapper.clone(),
        sha256::file_hash(&wrapper).map_err(|e| format!("hash wrapper: {e}"))?,
    );

    let mut env_map: BTreeMap<String, String> = bootstrap::environment()?
        .into_iter()
        .filter(|(k, _)| !k.starts_with("CINCH_TEST_") && !k.starts_with("CINCH_TYPED_MUTATION_"))
        .collect();
    env_map.insert(
        "CINCH_TEST_STANDALONE".into(),
        standalone_inputs(&evidence.join("standalone"), &compiler, &manifest, &objects, &runtime)?,
    );
    env_map.insert(
        "CINCH_TEST_CHECK_TYPES".into(),
        if supports_check_types(&compiler) {
            "1".into()
        } else {
            "0".into()
        },
    );
    let wrapper_str = wrapper.to_string_lossy().into_owned();
    env_map.insert("CINCH_TEST_COMPILER".into(), wrapper_str.clone());
    env_map.insert("CINCH_TEST_TARGET_INPUTS".into(), wrapper_str);
    env_map.insert(
        "CINCH_TEST_INTERFACES".into(),
        manifest.to_string_lossy().into_owned(),
    );
    env_map.insert("CINCH_TYPED_MUTATION_STAGED".into(), compiler.to_string_lossy().into_owned());
    env_map.insert("CINCH_TYPED_MUTATION_INTERFACES".into(), manifest.to_string_lossy().into_owned());
    env_map.insert(
        "CINCH_TEST_OBJECTS".into(),
        objects.to_string_lossy().into_owned(),
    );
    env_map.insert(
        "CINCH_TEST_LIBRARY_OBJECT".into(),
        bootstrap::read_json(&objects)
            .get_str("object")
            .unwrap_or("")
            .to_string(),
    );
    env_map.insert(
        "CINCH_TEST_RUNTIME_ARCHIVE".into(),
        runtime.to_string_lossy().into_owned(),
    );
    let library_ir = selected_library_ir(ctx, &objects, Some(&compiler.with_file_name("stage.json")))?;
    hashes.insert(library_ir.path.clone(), library_ir.sha256.clone());
    env_map.insert("CINCH_TEST_LIBRARY_IR".into(), library_ir.path.to_string_lossy().into_owned());
    env_map.insert("CINCH_TEST_LIBRARY_IR_SHA256".into(), library_ir.sha256);
    env_map.insert(
        "CINCH_TEST_SOURCE_ROOT".into(),
        ctx.root.join("seed").to_string_lossy().into_owned(),
    );
    env_map.insert("TMPDIR".into(), fixtures.to_string_lossy().into_owned());

    let scope_sha = sha256::file_hash(&scope_path).map_err(|e| format!("hash scope: {e}"))?;
    let iface_sha = hashes[&manifest].clone();
    let mut report_map = BTreeMap::new();
    report_map.insert("stage".into(), Json::Int(3));
    report_map.insert("compiler_sha256".into(), Json::Str(hashes[&compiler].clone()));
    report_map.insert("interfaces_sha256".into(), Json::Str(iface_sha.clone()));
    report_map.insert("scope_sha256".into(), Json::Str(scope_sha.clone()));
    report_map.insert("total_targets".into(), Json::Int(targets.len() as i128));
    report_map.insert("rows".into(), Json::Array(Vec::new()));
    report_map.insert("status".into(), Json::Str("running".into()));
    let pkg_path = compiler.with_file_name("base.cpk");
    if let Some(h) = hashes.get(&pkg_path) {
        report_map.insert("interface_package_sha256".into(), Json::Str(h.clone()));
    }
    let po_path = compiler.with_file_name("base-objects.json");
    if let Some(h) = hashes.get(&po_path) {
        report_map.insert(
            "packed_object_configuration_sha256".into(),
            Json::Str(h.clone()),
        );
    }
    let report_path = evidence.join("results.json");
    bootstrap::write_json(&report_path, &Json::Object(report_map.clone()))?;

    let api_set: BTreeSet<String> = api.into_iter().collect();
    let queue = Arc::new(Mutex::new(0usize));
    let state = Arc::new(Mutex::new((BTreeMap::<String, Json>::new(), report_map)));
    let seed_dir = ctx.root.join("seed");
    let workers = jobs.min(targets.len()).max(1);

    thread::scope(|scope_t| {
        for _ in 0..workers {
            let queue = Arc::clone(&queue);
            let state = Arc::clone(&state);
            let targets = &targets;
            let api_set = &api_set;
            let env_map = &env_map;
            let seed_dir = &seed_dir;
            let iface_sha = &iface_sha;
            let native_assertions = &native_assertions;
            let report_path = &report_path;
            scope_t.spawn(move || loop {
                let idx = {
                    let mut g = queue.lock().unwrap();
                    if *g >= targets.len() {
                        break;
                    }
                    let cur = *g;
                    *g += 1;
                    cur
                };
                let target = &targets[idx];
                let is_api = api_set.contains(target);
                let invocations = evidence.join("invocations").join(target);
                let log = evidence.join(format!("{target}.log"));
                let fix = evidence.join("fixtures").join(target);
                let _ = fs::create_dir_all(&fix);
                let mut e = target_environment(target, env_map);
                e.insert("TMPDIR".into(), fix.to_string_lossy().into_owned());
                e.insert(
                    "CINCH_TEST_INVOCATIONS".into(),
                    invocations.to_string_lossy().into_owned(),
                );
                e.insert(
                    "CINCH_TEST_API_EMIT_INTERFACES".into(),
                    if is_api { "1".into() } else { "0".into() },
                );
                let code = match fs::File::create(&log)
                    .and_then(|f| f.try_clone().map(|f2| (f, f2)))
                {
                    Ok((out_f, err_f)) => Command::new("cargo")
                        .args([
                            "test",
                            "--locked",
                            "--target-dir",
                            &cargo_target.to_string_lossy(),
                            "--test",
                            target,
                            "--",
                            "--include-ignored",
                            "--nocapture",
                            "--test-threads=1",
                        ])
                        .current_dir(seed_dir)
                        .env_clear()
                        .envs(&e)
                        .stdout(Stdio::from(out_f))
                        .stderr(Stdio::from(err_f))
                        .status()
                        .ok()
                        .and_then(|s| s.code())
                        .unwrap_or(1),
                    Err(_) => 1,
                };
                let mut receipts = BTreeMap::new();
                if let Ok(entries) = fs::read_dir(&invocations) {
                    let mut json_files: Vec<PathBuf> = entries
                        .flatten()
                        .map(|e| e.path())
                        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
                        .collect();
                    json_files.sort();
                    for p in json_files {
                        if let (Some(n), Ok(h)) = (p.file_name().and_then(|s| s.to_str()), sha256::file_hash(&p)) {
                            receipts.insert(n.to_string(), Json::Str(h));
                        }
                    }
                }
                let log_sha = sha256::file_hash(&log).unwrap_or_default();
                let mut row_map = BTreeMap::new();
                row_map.insert("name".into(), Json::Str(target.clone()));
                row_map.insert("exit_code".into(), Json::Int(code as i128));
                row_map.insert(
                    "status".into(),
                    Json::Str(if code != 0 { "failed".into() } else { "passed".into() }),
                );
                row_map.insert("log".into(), Json::Str(log.to_string_lossy().into_owned()));
                row_map.insert("log_sha256".into(), Json::Str(log_sha));
                row_map.insert(
                    "source".into(),
                    Json::Str(seed_dir.join("tests").join(format!("{target}.rs")).to_string_lossy().into_owned()),
                );
                row_map.insert("invocation_receipts".into(), Json::Object(receipts));
                let row_val = Json::Object(row_map.clone());
                let (cov, detail) = published_stage3_status(
                    &row_val,
                    evidence,
                    iface_sha,
                    Some(native_assertions),
                    "frontend",
                );
                println!("{target}: {cov} ({detail})");
                row_map.insert("coverage".into(), Json::Str(cov));
                row_map.insert("detail".into(), Json::Str(detail));

                let mut guard = state.lock().unwrap();
                guard.0.insert(target.clone(), Json::Object(row_map));
                let ordered: Vec<Json> = targets
                    .iter()
                    .filter_map(|name| guard.0.get(name).cloned())
                    .collect();
                guard.1.insert("rows".into(), Json::Array(ordered));
                let _ = bootstrap::write_json(report_path, &Json::Object(guard.1.clone()));
            });
        }
    });

    if sha256::file_hash(&scope_path).ok().as_deref() != Some(scope_sha.as_str())
        || hashes
            .iter()
            .any(|(p, exp)| sha256::file_hash(p).ok().as_deref() != Some(exp.as_str()))
    {
        return Err("Stage3 frontend test artifacts changed during the suite".into());
    }
    let (_, mut final_report) = Arc::try_unwrap(state).unwrap().into_inner().unwrap();
    let passed = final_report
        .get("rows")
        .and_then(|v| v.as_array())
        .map_or(false, |rows| {
            rows.iter()
                .all(|r| r.get_str("coverage") == Some("verified"))
        });
    final_report.insert(
        "status".into(),
        Json::Str(if passed { "passed".into() } else { "failed".into() }),
    );
    bootstrap::write_json(&report_path, &Json::Object(final_report))?;
    Ok(if passed { 0 } else { 1 })
}
