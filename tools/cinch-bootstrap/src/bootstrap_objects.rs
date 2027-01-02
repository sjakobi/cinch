//! Build the pinned library dependency bundle, never compiler implementations
//! (1:1 port of tooling/bootstrap_objects.py).
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use crate::bootstrap::{BootstrapContext, ProviderInfo};
use crate::bootstrap_interfaces::{content_hash, interface_hash, validate_contract, verify_dependencies};
use crate::json::{self, Json};
use crate::pack_interfaces::{self, PackedInterfaces};
use crate::sha256;
use crate::sys::{self, flock_file, LOCK_EX, LOCK_SH};
use crate::toml;

pub const ENTRY: &[u8] =
    b"export marker\nmarker: Unit -> Unit\nmarker unit = unit\n";

pub const ARTIFACT_ENTRY: &[u8] = concat!(
    "-- | Root a complete explicit base artifact without introducing an implementation override.\n",
    "export marker\n",
    "-- | Retain one closed executable artifact root.\nmarker: Unit -> Unit\nmarker unit = unit\n",
)
.as_bytes();

fn root_modules_set(roots: &Json) -> BTreeSet<String> {
    let mut mods = BTreeSet::new();
    for section in ["units", "dictionaries"] {
        if let Some(arr) = roots.get(section).and_then(Json::as_array) {
            for row in arr {
                if let Some((m, _)) = row.get_str("symbol").and_then(|s| s.split_once('.')) {
                    mods.insert(m.to_string());
                }
            }
        }
    }
    if let Some(arr) = roots.get("methods").and_then(Json::as_array) {
        for row in arr {
            if let Some((m, _)) = row.get_str("class").and_then(|s| s.split_once('.')) {
                mods.insert(m.to_string());
            }
        }
    }
    mods
}

pub fn artifact_entry_for_roots(
    roots: &Json,
    base_modules: &BTreeSet<String>,
    extra_sources: &BTreeMap<String, Vec<u8>>,
) -> Vec<u8> {
    let mut mods: BTreeSet<String> = root_modules_set(roots)
        .into_iter()
        .filter(|m| base_modules.contains(m))
        .collect();
    for m in ["data/string"] {
        if base_modules.contains(m) {
            mods.insert(m.to_string());
        }
    }
    for src in extra_sources.values() {
        for imp in crate::stdlib_closure::imported_modules(src) {
            if base_modules.contains(&imp) {
                mods.insert(imp);
            }
        }
    }
    let mut text = String::new();
    for (idx, m) in mods.iter().enumerate() {
        text.push_str(&format!("import {m} as BaseM{idx}\n"));
    }
    if !mods.is_empty() {
        text.push('\n');
    }
    text.push_str(std::str::from_utf8(ARTIFACT_ENTRY).unwrap());
    text.into_bytes()
}

pub fn provider_entry_for_roots(
    repo_root: &Path,
    prelude_pkg: &Path,
    roots: &[u8],
) -> Result<Vec<u8>, String> {
    let roots_text = std::str::from_utf8(roots).map_err(|e| format!("roots UTF-8: {e}"))?;
    let roots_doc = json::parse_unique(roots_text).map_err(|e| e.0)?;
    let pkg_text = fs::read_to_string(prelude_pkg)
        .map_err(|e| format!("read {}: {e}", prelude_pkg.display()))?;
    let package = toml::parse(&pkg_text)
        .map_err(|e| format!("parse {}: {e}", prelude_pkg.display()))?;
    let mut base_mods = BTreeSet::new();
    for module in package
        .get("modules")
        .and_then(Json::as_array)
        .ok_or("base package has no modules")?
    {
        let name = module_name(module).ok_or("base module has no name or path")?;
        base_mods.insert(name.to_owned());
    }
    let mut compiler_sources = BTreeMap::new();
    let comp_cinch_dir = repo_root.join("compiler/cinch");
    if comp_cinch_dir.is_dir() {
        for path in sys::walk_files(&comp_cinch_dir)
            .map_err(|e| format!("walk {}: {e}", comp_cinch_dir.display()))?
        {
            if path.extension().and_then(|s| s.to_str()) == Some("cinch") {
                if let Ok(bytes) = fs::read(&path) {
                    compiler_sources.insert(path.to_string_lossy().into_owned(), bytes);
                }
            }
        }
    }
    let comp_main = repo_root.join("compiler/Main.cinch");
    if comp_main.is_file() {
        if let Ok(bytes) = fs::read(&comp_main) {
            compiler_sources.insert(comp_main.to_string_lossy().into_owned(), bytes);
        }
    }
    let compiler_sources = if !compiler_sources.is_empty()
        && repo_root.join("packages/stdlib/package.toml").is_file()
    {
        crate::stdlib_closure::resolve_stdlib_closure(repo_root, &compiler_sources)?
    } else {
        compiler_sources
    };
    Ok(artifact_entry_for_roots(&roots_doc, &base_mods, &compiler_sources))
}

fn valid_artifact_entry_bytes(entry_bytes: &[u8], allowed: &BTreeSet<&str>) -> bool {
    if entry_bytes == ARTIFACT_ENTRY {
        return true;
    }
    let Ok(text) = std::str::from_utf8(entry_bytes) else {
        return false;
    };
    let tail = std::str::from_utf8(ARTIFACT_ENTRY).unwrap();
    let Some(prefix) = text.strip_suffix(tail) else {
        return false;
    };
    for line in prefix.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Some(rest) = line.strip_prefix("import ") else {
            return false;
        };
        let Some((mod_name, alias)) = rest.split_once(" as ") else {
            return false;
        };
        if !allowed.contains(mod_name.trim()) || !alias.trim().starts_with("BaseM") {
            return false;
        }
    }
    true
}

pub fn canonical(value: &Json) -> Vec<u8> {
    value.to_canonical().into_bytes()
}

fn is_plain_identity_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

pub fn identity_encoding(symbol: &str) -> String {
    let mut out = String::new();
    for ch in symbol.chars() {
        if is_plain_identity_char(ch) {
            out.push(ch);
        } else {
            let mut buf = [0u8; 4];
            let bytes = ch.encode_utf8(&mut buf).as_bytes();
            for &b in bytes {
                out.push_str(&format!("${b:02x}"));
            }
        }
    }
    out
}

pub fn defining_symbol(encoded: &str) -> Option<String> {
    let body = encoded.strip_prefix("i.")?;
    if body.is_empty()
        || !body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$')
    {
        return None;
    }
    let bytes = body.as_bytes();
    let mut raw = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'$' {
            if index + 3 > bytes.len() {
                return None;
            }
            let pair = std::str::from_utf8(&bytes[index + 1..index + 3]).ok()?;
            if !pair
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            {
                return None;
            }
            let val = u8::from_str_radix(pair, 16).ok()?;
            raw.push(val);
            index += 3;
        } else {
            raw.push(bytes[index]);
            index += 1;
        }
    }
    let symbol = String::from_utf8(raw).ok()?;
    if identity_encoding(&symbol) == body {
        Some(symbol)
    } else {
        None
    }
}

fn strip_runtime_ir_prefix(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("bootstrap.runtime-ir:")?;
    let colon1 = rest.find(':')?;
    if colon1 == 0 || !rest[..colon1].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let after1 = &rest[colon1 + 1..];
    let colon2 = after1.find(':')?;
    if colon2 == 0 || !after1[..colon2].bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    after1[colon2 + 1..].strip_prefix(' ')
}

fn parse_rot_bracket(s: &str) -> Option<&str> {
    let inner = s.strip_prefix('[')?.strip_suffix(']')?;
    if inner.bytes().all(|b| matches!(b, b'R' | b'O' | b'T')) {
        Some(inner)
    } else {
        None
    }
}

pub fn requested_roots(diagnostics: &str) -> Json {
    let mut units: BTreeSet<(String, String)> = BTreeSet::new();
    let mut dictionaries: BTreeSet<(String, String)> = BTreeSet::new();
    let mut methods: BTreeSet<(String, u64, String)> = BTreeSet::new();

    for line in diagnostics.lines() {
        let Some(body) = strip_runtime_ir_prefix(line) else {
            continue;
        };
        if let Some(rest) =
            body.strip_prefix("checked external variant is absent from the runtime object: ")
        {
            if let Some((enc, cls_raw)) = rest.split_once(' ') {
                if let (Some(sym), Some(cls)) = (defining_symbol(enc), parse_rot_bracket(cls_raw)) {
                    units.insert((sym, cls.to_string()));
                }
            }
        } else if let Some(rest) =
            body.strip_prefix("checked factory variant is absent from the runtime object: ")
        {
            if let Some((enc, cls_raw)) = rest.split_once(' ') {
                if let (Some(sym), Some(cls)) = (defining_symbol(enc), parse_rot_bracket(cls_raw)) {
                    dictionaries.insert((sym, cls.to_string()));
                }
            }
        } else if let Some(rest) =
            body.strip_prefix("method representation has no planned declaring-class slot: ")
        {
            if let Some((lhs, own_raw)) = rest.split_once(' ') {
                if let (Some((enc, slot_str)), Some(own)) =
                    (lhs.split_once(':'), parse_rot_bracket(own_raw))
                {
                    if !slot_str.is_empty() && slot_str.bytes().all(|b| b.is_ascii_digit()) {
                        if let (Some(sym), Ok(slot)) = (defining_symbol(enc), slot_str.parse::<u64>())
                        {
                            methods.insert((sym, slot, own.to_string()));
                        }
                    }
                }
            }
        }
    }

    let units_json: Vec<Json> = units
        .into_iter()
        .map(|(sym, cls)| {
            json::obj([
                ("symbol", Json::Str(sym)),
                ("classes", Json::Str(cls)),
            ])
        })
        .collect();
    let dicts_json: Vec<Json> = dictionaries
        .into_iter()
        .map(|(sym, cls)| {
            json::obj([
                ("symbol", Json::Str(sym)),
                ("classes", Json::Str(cls)),
            ])
        })
        .collect();
    let methods_json: Vec<Json> = methods
        .into_iter()
        .map(|(cls, slot, own)| {
            json::obj([
                ("class", Json::Str(cls)),
                ("slot", Json::Int(slot as i128)),
                ("own", Json::Str(own)),
            ])
        })
        .collect();

    json::obj([
        ("schema", Json::Int(1)),
        ("units", Json::Array(units_json)),
        ("dictionaries", Json::Array(dicts_json)),
        ("methods", Json::Array(methods_json)),
    ])
}

pub fn source_snapshot(ctx: &BootstrapContext, lock: &Json) -> Result<PathBuf, String> {
    let source_sha = lock
        .get_str("source_sha256")
        .ok_or("library lock missing source_sha256")?;
    let snapshot = ctx.build.join("library-sources").join(source_sha);
    if !snapshot.exists() {
        let parent = snapshot.parent().unwrap();
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        let lock_file = snapshot.with_extension("lock");
        let guard = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&lock_file)
            .map_err(|e| format!("open {}: {e}", lock_file.display()))?;
        flock_file(&guard, LOCK_EX).map_err(|e| format!("flock {}: {e}", lock_file.display()))?;
        if !snapshot.exists() {
            let revision = lock
                .get_str("revision")
                .ok_or("library lock missing revision")?;
            let archive = ctx.native_source_archive(revision)?;
            let temporary = snapshot.with_file_name(format!("{source_sha}.preparing"));
            if temporary.exists() {
                let _ = fs::remove_dir_all(&temporary);
            }
            fs::create_dir_all(&temporary)
                .map_err(|e| format!("create {}: {e}", temporary.display()))?;
            crate::tar::extract_safe(&archive, &temporary)?;
            let extracted_sources = ctx.seed_sources(&temporary)?;
            if crate::bootstrap::source_hash(&extracted_sources) != source_sha {
                return Err("library producer archive differs from its pinned source identity".into());
            }
            fs::rename(&temporary, &snapshot)
                .map_err(|e| format!("rename {} -> {}: {e}", temporary.display(), snapshot.display()))?;
        }
    }
    let current_sources = ctx.seed_sources(&snapshot)?;
    if crate::bootstrap::source_hash(&current_sources) != source_sha {
        return Err("the pinned library producer sources changed".into());
    }
    Ok(snapshot)
}

fn is_generated_tuple_symbol(symbol: &str, unit: &Json) -> bool {
    let Some(rest) = symbol.strip_prefix("Tuple.") else {
        return false;
    };
    let (digits, suffix) = match rest.split_once('@') {
        Some((d, s)) => (d, Some(s)),
        None => (rest, None),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Some(mut suffix) = suffix else { return true };
    let Some(params) = unit.get("params").and_then(Json::as_array) else { return false };
    if params.is_empty() || digits.parse::<usize>() != Ok(params.len()) {
        return false;
    }
    // A value class is a whole V<size>a<align> token, not one character.
    // Use the ABI's parameter boundaries and require an exact name match.
    for param in params {
        let Some(class) = param.as_str() else { return false };
        if !matches!(class, "R" | "O" | "T" | "W") {
            let Some((size, align)) = class.strip_prefix('V').and_then(|s| s.split_once('a')) else {
                return false;
            };
            if !size.bytes().all(|b| b.is_ascii_digit()) || size.parse::<u32>().is_err()
                || !align.bytes().all(|b| b.is_ascii_digit())
                || !align.parse::<u16>().is_ok_and(u16::is_power_of_two)
            {
                return false;
            }
        }
        let Some(rest) = suffix.strip_prefix(class) else { return false };
        suffix = rest;
    }
    suffix.is_empty()
}

#[test]
fn tuple_specializations_must_match_their_abi() {
    let unit = json::parse_unique(r#"{"params":["W","V32a8"]}"#).unwrap();
    assert!(is_generated_tuple_symbol("Tuple.2@WV32a8", &unit));
    for name in ["Tuple.3@WV32a8", "Tuple.2@WV32a4", "Tuple.2@WV32a8O", "Tuple.2@W"] {
        assert!(!is_generated_tuple_symbol(name, &unit));
    }
    let invalid = json::parse_unique(r#"{"params":["V32a0","W"]}"#).unwrap();
    assert!(!is_generated_tuple_symbol("Tuple.2@V32a0W", &invalid));
}

/// Reserved multiversion probes synthesized by seed/src/multiversion.rs.
/// These masks are the ISA ABI shared by seed/src/isa.rs, the runtime and
/// Cinch.Target, not arbitrary compiler implementation names.
fn is_generated_cpu_probe(unit: &Json, metadata: &Json) -> bool {
    let Some(symbol) = unit.get_str("symbol") else { return false; };
    let Some(digits) = symbol.strip_prefix("__cinch.cpu_has_isa_") else { return false; };
    if digits.is_empty() || digits.starts_with('0')
        || !digits.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return false;
    }
    let Ok(mask) = u64::from_str_radix(digits, 16) else { return false; };
    let allowed = match metadata.get_str("target").and_then(|target| target.split_once('-')) {
        Some(("aarch64", _)) => 0x7fff_ffff_ffff,
        Some(("x86_64", _)) => 0xffff_ffff_ffff,
        _ => return false,
    };
    mask != 0 && mask & !allowed == 0
        && unit.get_i64("arity") == Some(1)
        && unit.get_str("closure_entry").and_then(|entry| entry.strip_suffix(".object-closure")) == Some(symbol)
        && unit.get_str("result") == Some("R")
        && unit.get("params").and_then(Json::as_array).is_some_and(|params|
            params.len() == 1 && params[0].as_str() == Some("R"))
}

fn module_name(row: &Json) -> Option<&str> {
    row.get_str("name")
        .or_else(|| row.get_str("path").map(|p| p.strip_suffix(".cinch").unwrap_or(p)))
}

pub fn admitted_interface_identities(
    metadata: &Json,
    package: &Json,
) -> Result<Vec<(String, String)>, String> {
    let mut allowed: BTreeSet<String> = BTreeSet::new();
    if let Some(mods) = package.get("modules").and_then(|v| v.as_array()) {
        for row in mods {
            if let Some(name) = module_name(row) {
                allowed.insert(name.to_string());
            }
        }
    }
    allowed.insert("Prelude.Generated".into());
    allowed.insert("prelude/generated".into());
    if allowed
        .iter()
        .any(|name| name == "cinch" || name.starts_with("cinch/")
            || name == "__cinch" || name.starts_with("__cinch."))
    {
        return Err("base package contains compiler implementation modules".into());
    }
    let mut closure = allowed.clone();
    closure.insert("CinchBaseObject".into());

    let mut rows = Vec::new();
    let mut names = BTreeSet::new();
    if let Some(ifaces) = metadata.get("interfaces").and_then(|v| v.as_array()) {
        for row in ifaces {
            let name = row.get_str("module").ok_or("interface row missing module")?;
            let doc = row.get("interface").ok_or("interface row missing interface")?;
            if !closure.contains(name)
                || !names.insert(name.to_string())
                || doc.get_str("module") != Some(name)
            {
                return Err(format!(
                    "library object contains an unexpected or duplicate interface: {name}"
                ));
            }
            if let Some(imports) = doc.get("imports").and_then(|v| v.as_array()) {
                for dep in imports {
                    let dep_mod = dep.get_str("module").unwrap_or("");
                    if !closure.contains(dep_mod) {
                        return Err(
                            "library object depends on compiler implementation interfaces".into(),
                        );
                    }
                }
            }
            if allowed.contains(name) {
                let hash = row
                    .get_str("iface_hash")
                    .ok_or("interface row missing iface_hash")?;
                rows.push((name.to_string(), hash.to_string()));
            }
        }
    }
    if rows.is_empty() {
        return Err("library object has no checked base contracts".into());
    }
    if let Some(units) = metadata.get("units").and_then(|v| v.as_array()) {
        for unit in units {
            let symbol = unit.get_str("symbol").ok_or("unit missing symbol")?;
            let generated = symbol.starts_with("<builtin>.")
                || symbol.starts_with("cinch.prim.")
                || symbol.starts_with("cinch.runtime.")
                || is_generated_tuple_symbol(symbol, unit)
                || is_generated_cpu_probe(unit, metadata);
            if !generated
                && !closure
                    .iter()
                    .any(|name| symbol.starts_with(&format!("{name}.")))
            {
                return Err(format!(
                    "library object contains a compiler or unknown implementation unit: {symbol}"
                ));
            }
        }
    }
    rows.sort();
    Ok(rows)
}

/// Return `"library.a"` when a provider directory/receipt uses a modular static
/// archive, otherwise `"library.o"` for legacy monolithic pinned providers.
pub fn provider_object_file(directory: &Path, artifacts: Option<&BTreeMap<String, Json>>) -> &'static str {
    if artifacts.is_some_and(|a| a.contains_key("library.a")) || directory.join("library.a").is_file() {
        "library.a"
    } else {
        "library.o"
    }
}

fn provider_cached(directory: &Path, inputs: &Json) -> bool {
    let record = crate::bootstrap::read_json(&directory.join("provider.json"));
    if record.get_str("status") != Some("built") || record.get("inputs") != Some(inputs) {
        return false;
    }
    if !sys::is_executable(&directory.join("cinch")) {
        return false;
    }
    let Some(artifacts) = record.get("artifacts").and_then(|v| v.as_object()) else {
        return false;
    };
    let obj_name = provider_object_file(directory, Some(artifacts));
    for req in ["cinch", obj_name, "library.ll", "library.cpk", "libcinchruntime.a"] {
        if !artifacts.contains_key(req) {
            return false;
        }
    }
    for (name, expected) in artifacts {
        let Some(exp_str) = expected.as_str() else {
            return false;
        };
        let p = directory.join(name);
        if !p.is_file() {
            return false;
        }
        if sha256::file_hash(&p).ok().as_deref() != Some(exp_str) {
            return false;
        }
    }
    true
}

pub fn packed_provider_metadata(path: &Path, package: &Json) -> Result<Json, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut packed = PackedInterfaces::parse(&bytes)?;
    let metadata = packed.full_metadata()?;
    let expected = admitted_interface_identities(&metadata, package)?;
    let mut actual: Vec<(String, String)> = packed
        .documents()?
        .into_iter()
        .map(|(n, id, _)| (n, id))
        .collect();
    actual.sort();
    if actual != expected {
        return Err("packed interface package does not name the checked base contracts".into());
    }
    Ok(metadata)
}

pub fn fixture_interfaces(provider: &ProviderInfo, directory: &Path) -> Result<Json, String> {
    fs::create_dir_all(directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
    let bytes = fs::read(&provider.interface_package)
        .map_err(|e| format!("read {}: {e}", provider.interface_package.display()))?;
    let mut packed = PackedInterfaces::parse(&bytes)?;
    let mut rows = Vec::new();
    for (name, identity, document) in packed.documents()? {
        let path = directory.join(format!("{name}.cinchif"));
        fs::write(&path, pack_interfaces::canonical(&document))
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        let resolved = sys::resolve_path(&path);
        rows.push(Json::Array(vec![
            Json::Str(name),
            Json::Str(identity),
            Json::Str(resolved.to_string_lossy().into_owned()),
        ]));
    }
    Ok(json::obj([
        ("schema", Json::Int(1)),
        ("interfaces", Json::Array(rows)),
    ]))
}

pub fn artifact_provider(ctx: &BootstrapContext, receipt_path: &Path) -> Result<ProviderInfo, String> {
    admit_artifact(ctx, receipt_path, None)
}

/// Re-admit a retained producer epoch named by an already selected stage.
/// Its source fingerprint is receipt provenance, not a claim about today's checkout.
pub fn selected_artifact_provider(
    ctx: &BootstrapContext,
    receipt_path: &Path,
    expected_identity: &Json,
) -> Result<ProviderInfo, String> {
    if expected_identity.get_str("kind") != Some("current-base-artifact") {
        return Err("selected artifact has a different provider kind".into());
    }
    admit_artifact(ctx, receipt_path, Some(expected_identity))
}

fn admit_artifact(
    ctx: &BootstrapContext,
    receipt_path: &Path,
    selected: Option<&Json>,
) -> Result<ProviderInfo, String> {
    let refuse = |msg: &str| Err(format!("explicit library artifact: {msg}"));
    let read_document = |path: &Path| -> Result<Json, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{e}"))?;
        let doc = json::parse_unique(&text).map_err(|e| e.0)?;
        if !matches!(doc, Json::Object(_)) {
            return Err("artifact document is not an object".into());
        }
        Ok(doc)
    };

    let receipt_path = sys::resolve_path(receipt_path);
    let directory = receipt_path
        .parent()
        .ok_or_else(|| "explicit library artifact: invalid receipt path".to_string())?;
    let receipt = match read_document(&receipt_path) {
        Ok(doc) => doc,
        Err(e) => return refuse(&format!("invalid receipt or checked metadata: {e}")),
    };

    if receipt.get_i64("schema") != Some(1)
        || receipt.get_str("kind") != Some("current-base-artifact")
    {
        return refuse("unsupported receipt schema or kind");
    }
    if receipt.get("host") != Some(&ctx.host) {
        return refuse("different build host");
    }
    let host_machine = ctx.host.get_str("machine").unwrap_or("");
    let host_system = ctx.host.get_str("system").unwrap_or("");
    let arch = match host_machine {
        "x86_64" => "x86_64",
        "aarch64" | "arm64" => "aarch64",
        _ => return refuse("unsupported native artifact host"),
    };
    let sys_triple = match host_system {
        "Linux" => "unknown-linux-gnu",
        "Darwin" => "apple-darwin",
        _ => return refuse("unsupported native artifact host"),
    };
    let target = format!("{arch}-{sys_triple}");
    let abi = ctx
        .library_provider_lock()?
        .get_i64("runtime_abi")
        .ok_or("missing runtime_abi")?;
    if receipt.get_i64("runtime_abi") != Some(abi) || receipt.get_str("target") != Some(&target) {
        return refuse("target or runtime ABI differs from this compiler");
    }

    let Some(artifacts) = receipt.get("artifacts").and_then(|v| v.as_object()) else {
        return refuse("required artifact bytes are missing from the receipt");
    };
    let obj_name = provider_object_file(&directory, Some(artifacts));
    let required = [
        "cinch",
        obj_name,
        "library.ll",
        "library.cpk",
        "libcinchruntime.a",
        "base/package.toml",
        "roots.json",
        "library/CinchBaseObject.cinch",
    ];
    for req in required {
        if !artifacts.contains_key(req) {
            return refuse("required artifact bytes are missing from the receipt");
        }
    }
    for (name, digest_val) in artifacts {
        let path = sys::resolve_path(&directory.join(name));
        let digest_str = digest_val.as_str().unwrap_or("");
        if !path.starts_with(directory) || !path.is_file() || !sys::is_hex_len(digest_str, 64) {
            return refuse(&format!("invalid artifact path or digest: {name}"));
        }
        let actual = sha256::file_hash(&path)
            .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
        if actual != digest_str {
            return refuse(&format!("artifact digest mismatch: {name}"));
        }
    }
    if !sys::is_executable(&directory.join("cinch")) {
        return refuse("producer compiler is not executable");
    }
    let packed = directory.join("library.cpk");
    let package = toml::read_file(&directory.join("base/package.toml"))
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
    let metadata = packed_provider_metadata(&packed, &package)
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
    if metadata.get_i64("schema") != Some(1)
        || metadata.get_i64("runtime_abi") != Some(abi)
        || metadata.get_str("target") != Some(&target)
        || metadata.get_i64("word_size") != Some(64)
        || metadata.get_str("endian") != Some("little")
        || metadata.get_bool("reclaim") != Some(true)
        || metadata.get_bool("self_describing") != Some(true)
    {
        return refuse("incompatible object ABI or ownership descriptors");
    }
    let obj_bytes = fs::read(directory.join(obj_name))
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
    if metadata.get_str("object_content_hash") != Some(&content_hash(&obj_bytes)) {
        return refuse("object differs from its ABI metadata");
    }
    let ir_bytes = fs::read(directory.join("library.ll"))
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
    if metadata.get_str("ir_content_hash") != Some(&content_hash(&ir_bytes)) {
        return refuse("LLVM differs from its ABI metadata");
    }
    let runtime = receipt.get("runtime").and_then(|v| v.as_object());
    let runtime_ok = match runtime {
        Some(rt) => {
            rt.get("runtime_abi").and_then(|v| v.as_i64()) == Some(abi)
                && rt.get("sha256") == artifacts.get("libcinchruntime.a")
                && sys::is_hex_len(rt.get("source_sha256").and_then(|v| v.as_str()).unwrap_or(""), 64)
        }
        None => false,
    };
    if !runtime_ok {
        return refuse("runtime identity differs from the object");
    }
    let producer = receipt.get("producer").and_then(|v| v.as_object());
    let producer_ok = match producer {
        Some(p) => {
            p.get("mode").and_then(|v| v.as_str()) == Some("fresh-embedded")
                && p.get("compiler_sha256") == artifacts.get("cinch")
                && sys::is_hex_len(p.get("source_sha256").and_then(|v| v.as_str()).unwrap_or(""), 64)
        }
        None => false,
    };
    if !producer_ok {
        return refuse("producer identity is incomplete or inconsistent");
    }
    let base_library = crate::bootstrap::base_library_root(&ctx.root);
    if selected.is_none() {
        let live_pkg_hash = sha256::file_hash(&base_library.join("package.toml"))
            .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
        if artifacts["base/package.toml"].as_str() != Some(&live_pkg_hash) {
            return refuse("base package differs from current sources");
        }
    }
    let modules = package
        .get("modules")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "explicit library artifact: base source manifest is incomplete or duplicated".to_string())?;
    let sources = receipt
        .get("sources")
        .and_then(|v| v.as_object())
        .ok_or_else(|| "explicit library artifact: base source manifest is incomplete or duplicated".to_string())?;
    let mod_names: BTreeSet<&str> = modules.iter().filter_map(module_name).collect();
    let src_names: BTreeSet<&str> = sources.keys().map(String::as_str).collect();
    if mod_names.len() != modules.len() || src_names != mod_names {
        return refuse("base source manifest is incomplete or duplicated");
    }
    let mut documents = BTreeMap::new();
    let ifaces = metadata
        .get("interfaces")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "explicit library artifact: invalid metadata interfaces".to_string())?;
    for row in ifaces {
        let doc = row.get("interface").ok_or("missing interface")?;
        validate_contract(doc, abi)
            .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
        let m_name = row.get_str("module").unwrap_or("");
        if interface_hash(doc).ok().as_deref() != row.get_str("iface_hash") {
            return refuse(&format!("checked interface hash mismatch: {m_name}"));
        }
        documents.insert(m_name.to_string(), doc.clone());
    }
    verify_dependencies(&documents, &BTreeMap::new())
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;

    let units_set: BTreeSet<&str> = metadata
        .get("units")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|r| r.get_str("symbol")).collect())
        .unwrap_or_default();
    if !["data/string.repeat", "data/string.concat-all"].iter().all(|unit| units_set.contains(unit)) {
        return refuse("String construction bodies are absent from the object");
    }
    for module in modules {
        let name = module_name(module).unwrap_or("");
        let m_path = module.get_str("path").unwrap_or("");
        let relative = format!("base/{m_path}");
        let expected_src = json::obj([
            ("path", Json::Str(relative.clone())),
            (
                "sha256",
                artifacts.get(&relative).cloned().unwrap_or(Json::Null),
            ),
        ]);
        if !artifacts.contains_key(&relative) || sources.get(name) != Some(&expected_src) {
            return refuse(&format!("unretained base source: {name}"));
        }
        if selected.is_none() {
            let live_mod_hash = sha256::file_hash(&base_library.join(m_path))
                .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
            if artifacts[&relative].as_str() != Some(&live_mod_hash) {
                return refuse(&format!("base module differs from current sources: {name}"));
            }
        }
        if let Some(doc) = documents.get(name) {
            let retained_bytes = fs::read(directory.join(&relative))
                .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
            if doc.get_str("source_hash") != Some(&content_hash(&retained_bytes)) {
                return refuse(&format!("interface source hash mismatch: {name}"));
            }
        }
    }
    if !documents.contains_key("data/string") && !documents.contains_key("Data.String") {
        return refuse("base package interface set is missing string module");
    }
    let entry_bytes = fs::read(directory.join("library/CinchBaseObject.cinch"))
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
    if !valid_artifact_entry_bytes(&entry_bytes, &mod_names)
        || documents
            .get("CinchBaseObject")
            .and_then(|d| d.get_str("source_hash"))
            != Some(&content_hash(&entry_bytes))
    {
        return refuse("artifact root source differs from its checked interface");
    }
    let roots_sha256 = if selected.is_some() {
        sha256::file_hash(&directory.join("roots.json")).map_err(|e| e.to_string())?
    } else {
        sha256::digest(&current_library_roots(&ctx.root)?)
    };
    if artifacts["roots.json"].as_str() != Some(&roots_sha256) {
        return refuse("requested object roots differ from this compiler");
    }
    let roots = read_document(&directory.join("roots.json"))
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
    if let Some(unit_roots) = roots.get("units").and_then(|v| v.as_array()) {
        for root in unit_roots {
            let sym = root.get_str("symbol").unwrap_or("");
            let cls = root.get_str("classes").unwrap_or("");
            let variant = if cls.is_empty() {
                sym.to_string()
            } else {
                format!("{sym}@{cls}")
            };
            if !units_set.contains(variant.as_str()) {
                return refuse(&format!("requested unit specialization is absent: {variant}"));
            }
        }
    }
    let dicts = metadata.get("dictionaries").and_then(|v| v.as_object());
    if let Some(dict_roots) = roots.get("dictionaries").and_then(|v| v.as_array()) {
        for root in dict_roots {
            let sym = root.get_str("symbol").unwrap_or("");
            let cls = root.get_str("classes").unwrap_or("");
            let variant = if cls.is_empty() {
                sym.to_string()
            } else {
                format!("{sym}@{cls}")
            };
            if !dicts.map_or(false, |m| m.contains_key(&variant)) {
                return refuse(&format!(
                    "requested dictionary specialization is absent: {variant}"
                ));
            }
        }
    }
    let mut method_set: BTreeSet<(&str, i64, &str)> = BTreeSet::new();
    if let Some(fams) = metadata.get("method_families").and_then(|v| v.as_array()) {
        for fam in fams {
            let cls = fam.get_str("class").unwrap_or("");
            if let Some(slots) = fam.get("slots").and_then(|v| v.as_array()) {
                for slot in slots {
                    if let (Some(logical), Some(own)) =
                        (slot.get_i64("logical"), slot.get_str("own"))
                    {
                        method_set.insert((cls, logical, own));
                    }
                }
            }
        }
    }
    if let Some(method_roots) = roots.get("methods").and_then(|v| v.as_array()) {
        for root in method_roots {
            let cls = root.get_str("class").unwrap_or("");
            let slot = root.get_i64("slot").unwrap_or(-1);
            let own = root.get_str("own").unwrap_or("");
            if !method_set.contains(&(cls, slot, own)) {
                return refuse(&format!("requested method specialization is absent: {cls}"));
            }
        }
    }

    let receipt_sha = sha256::file_hash(&receipt_path)
        .map_err(|e| format!("explicit library artifact: invalid receipt or checked metadata: {e}"))?;
    let identity = json::obj([
        ("kind", receipt.get("kind").cloned().unwrap_or(Json::Null)),
        ("receipt_sha256", Json::Str(receipt_sha)),
        ("host", ctx.host.clone()),
        ("producer", receipt.get("producer").cloned().unwrap_or(Json::Null)),
        ("runtime", receipt.get("runtime").cloned().unwrap_or(Json::Null)),
        ("sources", receipt.get("sources").cloned().unwrap_or(Json::Null)),
        ("roots_sha256", Json::Str(roots_sha256)),
        ("artifacts", receipt.get("artifacts").cloned().unwrap_or(Json::Null)),
    ]);
    if selected.is_some_and(|expected| expected != &identity) {
        return refuse("provider identity differs from the selected stage epoch");
    }
    let configuration = json::obj([
        ("schema", Json::Int(1)),
        ("target", Json::Str(target)),
        (
            "object",
            Json::Str(directory.join(obj_name).to_string_lossy().into_owned()),
        ),
        (
            "metadata",
            Json::Str(packed.to_string_lossy().into_owned()),
        ),
        ("object_sha256", artifacts[obj_name].clone()),
        ("metadata_sha256", artifacts["library.cpk"].clone()),
    ]);
    Ok(ProviderInfo {
        runtime: directory.join("libcinchruntime.a"),
        object: directory.join(obj_name),
        configuration,
        identity,
        interface_package: packed,
    })
}

/// A new library API may have slots absent from the pinned producer.
/// Only the current source artifact can implement those extra requests.
/// Commit the exact merged bytes to its receipt and verify them on admission.
pub fn current_library_roots(root: &Path) -> Result<Vec<u8>, String> {
    let pins = root.join("compiler/pins");
    let base = fs::read(pins.join("library-object-roots.json")).map_err(|e| e.to_string())?;
    let additions = match fs::read_to_string(pins.join("current-library-object-roots.json")) {
        Ok(text) => json::parse_unique(&text).map_err(|e| e.0)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(base),
        Err(e) => return Err(e.to_string()),
    };
    let roots = json::parse_unique(std::str::from_utf8(&base).map_err(|e| e.to_string())?)
        .map_err(|e| e.0)?;
    let (merged, _) = crate::roots_merge::union_roots_json(&roots, &additions)?;
    Ok(format!("{}\n", merged.to_pretty()).into_bytes())
}

pub(crate) fn provider_snapshot(ctx: &BootstrapContext, lock: &Json) -> Result<PathBuf, String> {
    match &ctx.override_library_snapshot {
        Some(custom) => Ok(custom.clone()),
        None => source_snapshot(ctx, lock),
    }
}

pub fn provider(ctx: &BootstrapContext) -> Result<ProviderInfo, String> {
    let lock = ctx.library_provider_lock()?;
    let roots_path = ctx.root.join("compiler/pins/library-object-roots.json");
    let roots = fs::read(&roots_path)
        .map_err(|e| format!("read {}: {e}", roots_path.display()))?;
    let snapshot = provider_snapshot(ctx, &lock)?;
    let prelude_pkg = crate::bootstrap::base_library_root(&snapshot).join("package.toml");
    let entry_bytes = provider_entry_for_roots(&ctx.root, &prelude_pkg, &roots)?;
    let inputs = json::obj([
        ("protocol", Json::Int(3)),
        ("host", ctx.host.clone()),
        ("producer", lock.clone()),
        ("roots_sha256", Json::Str(sha256::digest(&roots))),
        ("entry_sha256", Json::Str(sha256::digest(&entry_bytes))),
    ]);
    let dir_id = sha256::digest(&canonical(&inputs));
    let directory = ctx.build.join("library-provider").join(dir_id);
    fs::create_dir_all(&directory).map_err(|e| format!("create {}: {e}", directory.display()))?;
    let lock_path = directory.join(".build.lock");
    let guard = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&lock_path)
        .map_err(|e| format!("open {}: {e}", lock_path.display()))?;
    flock_file(&guard, LOCK_SH).map_err(|e| format!("flock {}: {e}", lock_path.display()))?;
    if !provider_cached(&directory, &inputs) {
        flock_file(&guard, LOCK_EX).map_err(|e| format!("flock {}: {e}", lock_path.display()))?;
        if !provider_cached(&directory, &inputs) {
            build_provider(ctx, &directory, &inputs, &snapshot, &lock, &roots, &entry_bytes)?;
        }
    }
    provider_artifacts(&directory, &inputs)
}

fn build_provider(
    ctx: &BootstrapContext,
    directory: &Path,
    inputs: &Json,
    snapshot: &Path,
    lock: &Json,
    roots: &[u8],
    entry_bytes: &[u8],
) -> Result<(), String> {
    let log = directory.join("build.log");
    let toolchain_doc = json::obj([
        ("producer", lock.clone()),
        ("host", ctx.host.clone()),
    ]);
    let toolchain = sha256::digest(&canonical(&toolchain_doc));
    let target = ctx.build.join("library-cargo").join(&toolchain);
    let rev = lock.get_str("revision").unwrap_or("");
    let src_sha = lock.get_str("source_sha256");
    let seed_root = crate::bootstrap::seed_source_root(snapshot);
    let product = match ctx.prebuilt_compiler(rev, src_sha)? {
        Some(p) => {
            fs::write(&log, format!("prebuilt pinned compiler: {}\n", p.display()))
                .map_err(|e| format!("write {}: {e}", log.display()))?;
            p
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
            let code = ctx.run_cmd(&cmd, &seed_root, &log, false, None)?;
            if code != 0 {
                return Err(format!(
                    "library producer did not build (exit {code}): {}",
                    log.display()
                ));
            }
            target.join("release/cinch")
        }
    };
    let executable = directory.join("cinch.new");
    sys::copy_preserving_meta(&product, &executable)
        .map_err(|e| format!("copy {} -> {}: {e}", product.display(), executable.display()))?;
    fs::rename(&executable, directory.join("cinch"))
        .map_err(|e| format!("rename {}: {e}", executable.display()))?;

    let runtime_target = ctx.build.join("library-runtime").join(&toolchain);
    let rt_cmd = vec![
        "cargo".into(),
        "build".into(),
        "--locked".into(),
        "--release".into(),
        "--manifest-path".into(),
        seed_root.join("runtime/Cargo.toml").to_string_lossy().into_owned(),
        "--target-dir".into(),
        runtime_target.to_string_lossy().into_owned(),
    ];
    let code = ctx.run_cmd(&rt_cmd, &seed_root, &log, true, None)?;
    if code != 0 {
        return Err(format!(
            "library runtime did not build (exit {code}): {}",
            log.display()
        ));
    }
    sys::copy_preserving_meta(
        &runtime_target.join("release/libcinchruntime.a"),
        &directory.join("libcinchruntime.a"),
    )
    .map_err(|e| format!("copy libcinchruntime.a: {e}"))?;

    let library = directory.join("library");
    fs::create_dir_all(&library).map_err(|e| format!("create {}: {e}", library.display()))?;
    let source = library.join("CinchBaseObject.cinch");
    fs::write(&source, entry_bytes).map_err(|e| format!("write {}: {e}", source.display()))?;
    let requested = directory.join("roots.json");
    fs::write(&requested, roots).map_err(|e| format!("write {}: {e}", requested.display()))?;
    let producer = directory.join("cinch");
    let emit_cmd = vec![
        producer.to_string_lossy().into_owned(),
        "emit-object".into(),
        source.to_string_lossy().into_owned(),
        "--object-roots".into(),
        requested.to_string_lossy().into_owned(),
        "--interface-package-only".into(),
        "--interface-package-private".into(),
        "CinchBaseObject".into(),
        "-o".into(),
        directory.join("library.o").to_string_lossy().into_owned(),
    ];
    let mut emit_env = BTreeMap::new();
    emit_env.insert(
        "CINCH_BASE".to_string(),
        crate::bootstrap::base_library_root(snapshot).to_string_lossy().into_owned(),
    );
    let code = ctx.run_cmd(&emit_cmd, &library, &log, true, Some(&emit_env))?;
    if code != 0 {
        return Err(format!(
            "library object did not emit (exit {code}): {}",
            log.display()
        ));
    }

    let package = crate::bootstrap::read_toml(&crate::bootstrap::base_library_root(snapshot).join("package.toml"));
    let metadata = packed_provider_metadata(&directory.join("library.cpk"), &package)
        .map_err(|e| format!("invalid packed library producer output: {e}"))?;
    let expected_abi = lock.get_i64("runtime_abi");
    if metadata.get_i64("schema") != Some(1)
        || metadata.get_i64("runtime_abi") != expected_abi
        || metadata.get_i64("word_size") != Some(64)
        || metadata.get_str("endian") != Some("little")
        || metadata.get_bool("reclaim") != Some(true)
        || metadata.get_bool("self_describing") != Some(true)
    {
        return Err("library object has an incompatible runtime/descriptor ABI".into());
    }
    let mut artifacts = BTreeMap::new();
    for name in [
        "cinch",
        "library.o",
        "library.ll",
        "library.cpk",
        "libcinchruntime.a",
    ] {
        let h = sha256::file_hash(&directory.join(name))
            .map_err(|e| format!("hash {name}: {e}"))?;
        artifacts.insert(name.to_string(), Json::Str(h));
    }
    crate::bootstrap::write_json(
        &directory.join("provider.json"),
        &json::obj([
            ("status", Json::Str("built".into())),
            ("inputs", inputs.clone()),
            ("artifacts", Json::Object(artifacts)),
        ]),
    )?;
    Ok(())
}

fn provider_artifacts(directory: &Path, inputs: &Json) -> Result<ProviderInfo, String> {
    let record = crate::bootstrap::read_json(&directory.join("provider.json"));
    let artifacts = record
        .get("artifacts")
        .ok_or("provider.json missing artifacts")?
        .clone();
    let package = directory.join("library.cpk");
    let data = fs::read(&package).map_err(|e| format!("read {}: {e}", package.display()))?;
    let metadata = PackedInterfaces::parse(&data)?.metadata()?;
    let target = metadata
        .get_str("target")
        .ok_or("packed provider metadata missing target")?;
    let obj_name = provider_object_file(directory, artifacts.as_object());
    let obj_resolved = sys::resolve_path(&directory.join(obj_name));
    let pkg_resolved = sys::resolve_path(&package);
    let configuration = json::obj([
        ("schema", Json::Int(1)),
        ("target", Json::Str(target.into())),
        ("object", Json::Str(obj_resolved.to_string_lossy().into_owned())),
        ("metadata", Json::Str(pkg_resolved.to_string_lossy().into_owned())),
        (
            "object_sha256",
            artifacts.get(obj_name).cloned().unwrap_or(Json::Null),
        ),
        (
            "metadata_sha256",
            artifacts.get("library.cpk").cloned().unwrap_or(Json::Null),
        ),
    ]);
    let mut id_map = inputs.as_object().cloned().unwrap_or_default();
    id_map.insert("artifacts".into(), artifacts);
    Ok(ProviderInfo {
        runtime: directory.join("libcinchruntime.a"),
        object: directory.join(obj_name),
        configuration,
        identity: Json::Object(id_map),
        interface_package: package,
    })
}

/// Admit retained pinned bytes without silently selecting today's lane pin.
pub fn selected_pinned_provider(directory: &Path, identity: &Json) -> Result<ProviderInfo, String> {
    let directory = sys::resolve_path(directory);
    let mut inputs = identity.as_object().ok_or("selected provider identity is not an object")?.clone();
    let artifacts = inputs.remove("artifacts").ok_or("selected provider has no artifacts")?;
    for (name, digest) in artifacts.as_object().ok_or("selected provider artifacts are invalid")? {
        let path = sys::resolve_path(&directory.join(name));
        if !path.starts_with(&directory) || !sys::is_hex_len(digest.as_str().unwrap_or(""), 64) {
            return Err("selected pinned provider has an invalid artifact path or digest".into());
        }
    }
    let inputs = Json::Object(inputs);
    if !provider_cached(&directory, &inputs) {
        return Err("selected pinned provider differs from its retained receipt".into());
    }
    let roots = sha256::file_hash(&directory.join("roots.json")).map_err(|e| format!("selected roots: {e}"))?;
    if identity.get_str("roots_sha256") != Some(&roots) {
        return Err("selected pinned provider roots changed".into());
    }
    let provider = provider_artifacts(&directory, &inputs)?;
    if provider.identity != *identity {
        return Err("selected pinned provider identity changed".into());
    }
    Ok(provider)
}
