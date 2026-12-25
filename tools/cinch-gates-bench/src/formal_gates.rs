//! Unified CI formal verification gate runner (`cinch-formal-gates`).

use crate::json::{self, JsonValue};
use crate::kernel_abi;
use crate::tcb;
use crate::util::{canonicalize_or_self, resolve_cinch_bin, run_cmd, which, TempDir};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const WAVE_VERIFIED_IMPL_MODULES: &[&str] = &[
    "Engine.Ring.Spsc",
    "Net.Tls.Ktls",
    "Net.Tls.Fast",
    "Net.Aeron.Protocol",
    "Net.Quic.Varint",
    "Net.Http.V2.Frame",
    "Net.Http.WebSocket.Frame",
    "Effect.Net",
];

pub const WAVE_VERIFY_CODEGEN_MODULES: &[&str] = &[
    "Net.Aeron.Protocol",
    "Net.Quic.Varint",
    "Net.Http.V2.Frame",
    "Net.Http.WebSocket.Frame",
    "Net.Tls.Fast",
];

#[derive(Debug, Clone)]
pub struct FormalGatesConfig {
    pub cinch: String,
    pub repo_root: PathBuf,
    pub wave_sweep: bool,
    pub entries: Vec<PathBuf>,
    pub verify_prims: Vec<PathBuf>,
    pub out_dir: Option<PathBuf>,
    pub manifests: Vec<PathBuf>,
    pub allowlist: PathBuf,
    pub strict_jpl: bool,
    pub run_bins: Vec<PathBuf>,
    pub cinchifs: Vec<PathBuf>,
    pub abi_spec: Option<PathBuf>,
    pub abi_target: Option<String>,
    pub json_mode: bool,
    pub json_out: Option<PathBuf>,
}

fn gate_prim_verify_strict(
    cinch_bin: &str,
    entries: &[PathBuf],
    verify_files: &[PathBuf],
    out_dir: Option<&Path>,
) -> (JsonValue, Vec<PathBuf>) {
    let mut details: Vec<JsonValue> = Vec::new();
    let mut discovered_manifests: Vec<PathBuf> = Vec::new();
    let mut passed = true;

    for entry in entries {
        let mut args = vec![
            "build".to_string(),
            "--prim-verify=strict".to_string(),
            entry.to_string_lossy().into_owned(),
        ];
        let mut build_cwd: Option<PathBuf> = None;
        let stem = entry
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Main".to_string());
        if let Some(od) = out_dir {
            let _ = fs::create_dir_all(od);
            args.push("-o".to_string());
            args.push(od.join(&stem).to_string_lossy().into_owned());
            build_cwd = Some(if od.file_name().and_then(|s| s.to_str()) == Some("build") {
                od.parent().unwrap_or(od).to_path_buf()
            } else {
                od.to_path_buf()
            });
        }
        let (rc, stdout, stderr) = match run_cmd(cinch_bin, &args, build_cwd.as_deref(), &[]) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let ok = rc == 0;
        if !ok {
            passed = false;
        }
        details.push(JsonValue::object(vec![
            ("kind", JsonValue::from("build-strict")),
            ("target", JsonValue::from(entry.to_string_lossy().into_owned())),
            ("returncode", JsonValue::from(rc)),
            ("stdout", JsonValue::from(stdout.trim())),
            ("stderr", JsonValue::from(stderr.trim())),
            ("passed", JsonValue::Bool(ok)),
        ]));

        let mut candidate_dirs: Vec<PathBuf> = Vec::new();
        if let Some(od) = out_dir {
            candidate_dirs.push(od.to_path_buf());
        }
        if let Some(ref cwd) = build_cwd {
            candidate_dirs.push(cwd.join("build"));
        }
        candidate_dirs.push(PathBuf::from("build"));

        let mut found = false;
        for sdir in candidate_dirs {
            if !sdir.is_dir() {
                continue;
            }
            for name in [format!("{stem}.manifest.json"), "Main.manifest.json".to_string()] {
                let cand = sdir.join(name);
                if cand.is_file() {
                    if !discovered_manifests.contains(&cand) {
                        discovered_manifests.push(cand);
                    }
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
        }
    }

    for vf in verify_files {
        let args = vec![
            "verify-prims".to_string(),
            "--policy=jpl".to_string(),
            "--audit-unsafe".to_string(),
            vf.to_string_lossy().into_owned(),
        ];
        let (rc, stdout, stderr) = match run_cmd(cinch_bin, &args, None, &[]) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let ok = rc == 0;
        if !ok {
            passed = false;
        }
        details.push(JsonValue::object(vec![
            ("kind", JsonValue::from("verify-prims-jpl")),
            ("target", JsonValue::from(vf.to_string_lossy().into_owned())),
            ("returncode", JsonValue::from(rc)),
            ("stdout", JsonValue::from(stdout.trim())),
            ("stderr", JsonValue::from(stderr.trim())),
            ("passed", JsonValue::Bool(ok)),
        ]));
    }

    let gate = JsonValue::object(vec![
        ("gate", JsonValue::from("prim_verify_strict")),
        ("passed", JsonValue::Bool(passed)),
        ("checks", JsonValue::Array(details)),
    ]);
    (gate, discovered_manifests)
}

fn gate_tcb_allowlist(manifests: &[PathBuf], allowlist: &Path, strict_jpl: bool) -> JsonValue {
    if manifests.is_empty() {
        return JsonValue::object(vec![
            ("gate", JsonValue::from("tcb_allowlist")),
            ("passed", JsonValue::Bool(true)),
            ("skipped", JsonValue::Bool(true)),
            ("reason", JsonValue::from("no manifests provided")),
        ]);
    }
    let refs: Vec<&Path> = manifests.iter().map(|p| p.as_path()).collect();
    match tcb::audit_manifests(&refs, allowlist, strict_jpl) {
        Ok((ok, payload)) => JsonValue::object(vec![
            ("gate", JsonValue::from("tcb_allowlist")),
            ("passed", JsonValue::Bool(ok)),
            ("returncode", JsonValue::from(if ok { 0 } else { 1 })),
            ("report", payload),
            ("stderr", JsonValue::from("")),
        ]),
        Err((rc, err)) => JsonValue::object(vec![
            ("gate", JsonValue::from("tcb_allowlist")),
            ("passed", JsonValue::Bool(false)),
            ("returncode", JsonValue::from(rc)),
            ("report", JsonValue::Object(vec![])),
            ("stderr", JsonValue::from(err)),
        ]),
    }
}

fn gate_rc_leak_check(run_bins: &[PathBuf]) -> JsonValue {
    if run_bins.is_empty() {
        return JsonValue::object(vec![
            ("gate", JsonValue::from("rc_leak_check")),
            ("passed", JsonValue::Bool(true)),
            ("skipped", JsonValue::Bool(true)),
            ("reason", JsonValue::from("no binaries provided")),
        ]);
    }
    let mut passed = true;
    let mut checks: Vec<JsonValue> = Vec::new();
    let extra_env = [("CINCH_RC_DEBUG", "1"), ("CINCH_LEAK_CHECK", "1")];

    for b in run_bins {
        let (rc, stdout, stderr) = match run_cmd(&b.to_string_lossy(), &[], None, &extra_env) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let combined = format!("{stdout}\n{stderr}").to_lowercase();
        let leak_detected = combined.contains("leak")
            && !combined.contains("0 leak")
            && !combined.contains("leaks: 0")
            && !combined.contains("no leak")
            && !combined.contains("leaked=0");
        let ok = rc == 0 && !leak_detected;
        if !ok {
            passed = false;
        }
        checks.push(JsonValue::object(vec![
            ("binary", JsonValue::from(b.to_string_lossy().into_owned())),
            ("returncode", JsonValue::from(rc)),
            ("leak_detected", JsonValue::Bool(leak_detected)),
            ("stdout", JsonValue::from(stdout.trim())),
            ("stderr", JsonValue::from(stderr.trim())),
            ("passed", JsonValue::Bool(ok)),
        ]));
    }

    JsonValue::object(vec![
        ("gate", JsonValue::from("rc_leak_check")),
        ("passed", JsonValue::Bool(passed)),
        ("checks", JsonValue::Array(checks)),
    ])
}

fn gate_kernel_abi_and_cache_line(
    cinch_bin: &str,
    cinchifs: &[PathBuf],
    abi_spec: Option<&Path>,
    clang_target: Option<&str>,
) -> JsonValue {
    if cinchifs.is_empty() {
        return JsonValue::object(vec![
            ("gate", JsonValue::from("kernel_abi_and_cache_line")),
            ("passed", JsonValue::Bool(true)),
            ("skipped", JsonValue::Bool(true)),
        ]);
    }
    let mut passed = true;
    let mut checks: Vec<JsonValue> = Vec::new();

    let clang_bin = which("clang")
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "clang".to_string());
    let custom_specs = match abi_spec {
        Some(sp) => match kernel_abi::load_custom_specs(sp) {
            Ok(s) => s,
            Err(e) => {
                passed = false;
                checks.push(JsonValue::object(vec![
                    ("kind", JsonValue::from("verify_kernel_abi")),
                    ("returncode", JsonValue::from(2)),
                    ("passed", JsonValue::Bool(false)),
                    ("stderr", JsonValue::from(e)),
                ]));
                BTreeMap::new()
            }
        },
        None => BTreeMap::new(),
    };

    if checks.is_empty() {
        let mut abi_ok = true;
        let mut abi_rc = 0;
        let mut abi_err = String::new();
        for cf in cinchifs {
            match kernel_abi::verify_cinchif(
                cf,
                &clang_bin,
                &custom_specs,
                clang_target,
                None,
                &[],
                false,
            ) {
                Ok(rep) => {
                    if !rep.get("passed").and_then(|v| v.as_bool()).unwrap_or(false) {
                        abi_ok = false;
                        abi_rc = 1;
                    }
                }
                Err(e) => {
                    abi_ok = false;
                    abi_rc = 2;
                    abi_err = format!("verify_kernel_abi: error checking {}: {e}", cf.display());
                    break;
                }
            }
        }
        if !abi_ok {
            passed = false;
        }
        checks.push(JsonValue::object(vec![
            ("kind", JsonValue::from("verify_kernel_abi")),
            ("returncode", JsonValue::from(abi_rc)),
            ("passed", JsonValue::Bool(abi_ok)),
            ("stderr", JsonValue::from(abi_err)),
        ]));
    }

    for cf in cinchifs {
        let args = vec![
            "verify-prims".to_string(),
            format!("--audit-cache-line={}", cf.display()),
        ];
        let (rc, stdout, stderr) = match run_cmd(cinch_bin, &args, None, &[]) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let ok = rc == 0;
        if !ok {
            passed = false;
        }
        checks.push(JsonValue::object(vec![
            ("kind", JsonValue::from("audit_cache_line")),
            ("file", JsonValue::from(cf.to_string_lossy().into_owned())),
            ("returncode", JsonValue::from(rc)),
            ("passed", JsonValue::Bool(ok)),
            ("stdout", JsonValue::from(stdout.trim())),
            ("stderr", JsonValue::from(stderr.trim())),
        ]));
    }

    JsonValue::object(vec![
        ("gate", JsonValue::from("kernel_abi_and_cache_line")),
        ("passed", JsonValue::Bool(passed)),
        ("checks", JsonValue::Array(checks)),
    ])
}

// =========================================================================
// Wave 1-7 Formal Verification Sweep (`--wave-sweep`)
// =========================================================================

fn gate_wave_proof_modules(cinch_bin: &str, repo_root: &Path) -> JsonValue {
    let prelude = repo_root.join("packages/stdlib");
    let mut checks: Vec<JsonValue> = Vec::new();
    let mut passed = true;

    let tmp = match TempDir::new("cinch_proof_sweep_") {
        Ok(t) => t,
        Err(e) => {
            return JsonValue::object(vec![
                ("gate", JsonValue::from("wave_proof_modules")),
                ("passed", JsonValue::Bool(false)),
                ("error", JsonValue::from(e)),
                ("checks", JsonValue::Array(vec![])),
            ]);
        }
    };

    for (idx, mod_name) in WAVE_VERIFIED_IMPL_MODULES.iter().enumerate() {
        let mut pf = prelude.clone();
        for part in mod_name.split('.') {
            pf.push(part);
        }
        pf.set_extension("cinch");

        let sub = tmp.path().join(format!("m{idx}"));
        let _ = fs::create_dir_all(&sub);
        let main_file = sub.join("Main.cinch");
        let _ = fs::write(
            &main_file,
            format!("module Main where\n  import {mod_name}\n  main :: Int\n  main = 0\n"),
        );

        let args = vec!["check".to_string(), main_file.to_string_lossy().into_owned()];
        let (rc, stdout, stderr) = match run_cmd(cinch_bin, &args, Some(&sub), &[]) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let ok = rc == 0;
        if !ok {
            passed = false;
        }
        checks.push(JsonValue::object(vec![
            ("file", JsonValue::from(pf.to_string_lossy().into_owned())),
            ("module", JsonValue::from(*mod_name)),
            ("returncode", JsonValue::from(rc)),
            ("stdout", JsonValue::from(stdout.trim())),
            ("stderr", JsonValue::from(stderr.trim())),
            ("passed", JsonValue::Bool(ok)),
        ]));
    }

    JsonValue::object(vec![
        ("gate", JsonValue::from("wave_proof_modules")),
        ("passed", JsonValue::Bool(passed)),
        ("checks", JsonValue::Array(checks)),
    ])
}

fn extract_key_u64(text: &str, key: &str) -> Option<u64> {
    let needle = format!("{key}=");
    let idx = text.find(&needle)?;
    let rest = &text[idx + needle.len()..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse::<u64>().ok()
}

fn gate_wave_verify_codegen(cinch_bin: &str, repo_root: &Path) -> JsonValue {
    let mut checks: Vec<JsonValue> = Vec::new();
    let mut passed = true;

    for mod_name in WAVE_VERIFY_CODEGEN_MODULES {
        let args = vec![
            "verify-codegen".to_string(),
            format!("--module={mod_name}"),
        ];
        let (rc, stdout, stderr) = match run_cmd(cinch_bin, &args, Some(repo_root), &[]) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let summary_line = stdout
            .lines()
            .find(|ln| ln.contains("verify-codegen summary:"));
        let parsed = summary_line.and_then(|ln| {
            let functions = extract_key_u64(ln, "functions")?;
            let verified = extract_key_u64(ln, "verified")?;
            let disproved = extract_key_u64(ln, "disproved")?;
            Some((functions, verified, disproved))
        });
        let (functions, verified, disproved, matched) = match parsed {
            Some((f, v, d)) => (f, v, d, true),
            None => (0, 0, 1, false),
        };
        let ok = rc == 0 && matched && verified > 0 && disproved == 0;
        if !ok {
            passed = false;
        }
        checks.push(JsonValue::object(vec![
            ("module", JsonValue::from(*mod_name)),
            ("functions", JsonValue::from(functions)),
            ("verified", JsonValue::from(verified)),
            ("disproved", JsonValue::from(disproved)),
            ("returncode", JsonValue::from(rc)),
            ("stderr", JsonValue::from(stderr.trim())),
            ("passed", JsonValue::Bool(ok)),
        ]));
    }

    JsonValue::object(vec![
        ("gate", JsonValue::from("wave_verify_codegen")),
        ("passed", JsonValue::Bool(passed)),
        ("checks", JsonValue::Array(checks)),
    ])
}

fn read_u32_le(buf: &[u8], off: usize) -> Option<u32> {
    let slice = buf.get(off..off + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Decode a module's canonical `.cinchif` JSON document from a `CINCHPK4` `.cpk` binary artifact.
pub fn decode_cpk_module_doc(cpk_path: &Path, target_module: &str) -> Result<Option<JsonValue>, String> {
    let data = fs::read(cpk_path).map_err(|e| format!("read {}: {e}", cpk_path.display()))?;
    if data.len() < 88 || &data[..8] != b"CINCHPK4" {
        return Ok(None);
    }
    let total_len = read_u32_le(&data, 8).unwrap_or(0) as usize;
    let fmt = read_u32_le(&data, 12).unwrap_or(0);
    if total_len != data.len() || fmt != 4 {
        return Ok(None);
    }

    let mut sections: Vec<&[u8]> = Vec::with_capacity(9);
    for i in 0..9 {
        let start = read_u32_le(&data, 16 + 8 * i).ok_or("truncated section table")? as usize;
        let len = read_u32_le(&data, 20 + 8 * i).ok_or("truncated section table")? as usize;
        let end = start.checked_add(len).ok_or("section overflow")?;
        let slice = data.get(start..end).ok_or("section out of bounds")?;
        sections.push(slice);
    }
    let sec_strings = sections[0];
    let sec_modules = sections[1];
    let sec_docs = sections[7];

    let str_count = read_u32_le(sec_strings, 0).ok_or("truncated string table")? as usize;
    let spans_end = 4 + str_count * 8;
    let str_data = sec_strings
        .get(spans_end..)
        .ok_or("string table spans out of bounds")?;

    let get_str = |sid: u32| -> Result<String, String> {
        let off_pos = 4 + (sid as usize) * 8;
        let s_off = read_u32_le(sec_strings, off_pos).ok_or("bad string id")? as usize;
        let s_len = read_u32_le(sec_strings, off_pos + 4).ok_or("bad string id")? as usize;
        let bytes = str_data
            .get(s_off..s_off + s_len)
            .ok_or("string slice out of bounds")?;
        String::from_utf8(bytes.to_vec()).map_err(|e| format!("invalid utf-8 in cpk string: {e}"))
    };

    fn decode_val<F>(buf: &[u8], pos: usize, get_str: &F) -> Result<(JsonValue, usize), String>
    where
        F: Fn(u32) -> Result<String, String>,
    {
        let tag = read_u32_le(buf, pos).ok_or("unexpected EOF decoding cpk value")?;
        let mut p = pos + 4;
        match tag {
            0 => Ok((JsonValue::Null, p)),
            1 => Ok((JsonValue::Bool(false), p)),
            2 => Ok((JsonValue::Bool(true), p)),
            3 => {
                let lo = read_u32_le(buf, p).ok_or("EOF reading u64 lo")? as u64;
                let hi = read_u32_le(buf, p + 4).ok_or("EOF reading u64 hi")? as u64;
                Ok((JsonValue::UInt(lo | (hi << 32)), p + 8))
            }
            4 => {
                let sid = read_u32_le(buf, p).ok_or("EOF reading string id")?;
                Ok((JsonValue::Str(get_str(sid)?), p + 4))
            }
            5 => {
                let cnt = read_u32_le(buf, p).ok_or("EOF reading array count")? as usize;
                p += 4;
                let mut arr = Vec::with_capacity(cnt);
                for _ in 0..cnt {
                    let (v, next) = decode_val(buf, p, get_str)?;
                    arr.push(v);
                    p = next;
                }
                Ok((JsonValue::Array(arr), p))
            }
            6 => {
                let cnt = read_u32_le(buf, p).ok_or("EOF reading object count")? as usize;
                p += 4;
                let mut obj = Vec::with_capacity(cnt);
                for _ in 0..cnt {
                    let k_id = read_u32_le(buf, p).ok_or("EOF reading key id")?;
                    p += 4;
                    let key = get_str(k_id)?;
                    let (v, next) = decode_val(buf, p, get_str)?;
                    obj.push((key, v));
                    p = next;
                }
                Ok((JsonValue::Object(obj), p))
            }
            9 => {
                let root_id = read_u32_le(buf, p).ok_or("EOF reading packed_body_root")?;
                Ok((
                    JsonValue::object(vec![("packed_body_root", JsonValue::from(root_id as u64))]),
                    p + 4,
                ))
            }
            other => Err(format!("unsupported CINCHPK4 document tag: {other}")),
        }
    }

    let mod_count = sec_modules.len() / 36;
    for idx in 0..mod_count {
        let base = idx * 36;
        let name_at = read_u32_le(sec_modules, base).unwrap_or(0) as usize;
        let name_len = read_u32_le(sec_modules, base + 4).unwrap_or(0) as usize;
        let doc_at = read_u32_le(sec_modules, base + 24).unwrap_or(0) as usize;
        let doc_len = read_u32_le(sec_modules, base + 28).unwrap_or(0) as usize;
        let name_bytes = str_data
            .get(name_at..name_at + name_len)
            .ok_or("module name slice out of bounds")?;
        let mod_name = std::str::from_utf8(name_bytes).unwrap_or("");
        if mod_name == target_module {
            let doc_slice = sec_docs
                .get(doc_at..doc_at + doc_len)
                .ok_or("module doc slice out of bounds")?;
            let (doc, _) = decode_val(doc_slice, 0, &get_str)?;
            return Ok(if doc.as_object().is_some() {
                Some(doc)
            } else {
                None
            });
        }
    }
    Ok(None)
}

fn gate_wave_cache_line_audit(cinch_bin: &str, repo_root: &Path) -> JsonValue {
    let spsc_src = repo_root.join("packages/stdlib/engine/ring/spsc.cinch");
    if !spsc_src.is_file() {
        return JsonValue::object(vec![
            ("gate", JsonValue::from("wave_cache_line_audit")),
            ("passed", JsonValue::Bool(false)),
            (
                "error",
                JsonValue::from(format!("missing {}", spsc_src.display())),
            ),
            ("checks", JsonValue::Array(vec![])),
        ]);
    }

    let tmp = match TempDir::new("cinch_cache_line_sweep_") {
        Ok(t) => t,
        Err(e) => {
            return JsonValue::object(vec![
                ("gate", JsonValue::from("wave_cache_line_audit")),
                ("passed", JsonValue::Bool(false)),
                ("error", JsonValue::from(e)),
                ("checks", JsonValue::Array(vec![])),
            ]);
        }
    };

    let main_file = tmp.path().join("Main.cinch");
    let _ = fs::write(
        &main_file,
        "module Main where\n  import Engine.Ring.Spsc\n  main :: Int\n  main = 0\n",
    );
    let chk_args = vec!["check".to_string(), main_file.to_string_lossy().into_owned()];
    let chk = match run_cmd(cinch_bin, &chk_args, Some(tmp.path()), &[]) {
        Ok(p) => p,
        Err(e) => {
            return JsonValue::object(vec![
                ("gate", JsonValue::from("wave_cache_line_audit")),
                ("passed", JsonValue::Bool(false)),
                ("source", JsonValue::from(spsc_src.to_string_lossy().into_owned())),
                ("error", JsonValue::from(e)),
                ("checks", JsonValue::Array(vec![])),
            ]);
        }
    };
    let cpk_path = tmp.path().join("build/Main.cpk");
    if chk.returncode != 0 || !cpk_path.is_file() {
        return JsonValue::object(vec![
            ("gate", JsonValue::from("wave_cache_line_audit")),
            ("passed", JsonValue::Bool(false)),
            ("source", JsonValue::from(spsc_src.to_string_lossy().into_owned())),
            ("returncode", JsonValue::from(chk.returncode)),
            (
                "error",
                JsonValue::from("failed to check Engine.Ring.Spsc and produce build/Main.cpk"),
            ),
            ("stdout", JsonValue::from(chk.stdout.trim())),
            ("stderr", JsonValue::from(chk.stderr.trim())),
            ("checks", JsonValue::Array(vec![])),
        ]);
    }

    let doc = match decode_cpk_module_doc(&cpk_path, "Engine.Ring.Spsc") {
        Ok(Some(d)) => d,
        Ok(None) => {
            return JsonValue::object(vec![
                ("gate", JsonValue::from("wave_cache_line_audit")),
                ("passed", JsonValue::Bool(false)),
                ("source", JsonValue::from(spsc_src.to_string_lossy().into_owned())),
                (
                    "error",
                    JsonValue::from("Engine.Ring.Spsc interface missing from build/Main.cpk"),
                ),
                ("checks", JsonValue::Array(vec![])),
            ]);
        }
        Err(e) => {
            return JsonValue::object(vec![
                ("gate", JsonValue::from("wave_cache_line_audit")),
                ("passed", JsonValue::Bool(false)),
                ("source", JsonValue::from(spsc_src.to_string_lossy().into_owned())),
                ("error", JsonValue::from(e)),
                ("checks", JsonValue::Array(vec![])),
            ]);
        }
    };

    let cinchif = tmp.path().join("Engine.Ring.Spsc.cinchif");
    let _ = fs::write(&cinchif, doc.to_string_compact());

    let audit_args = vec![
        "verify-prims".to_string(),
        format!("--audit-cache-line={}", cinchif.display()),
    ];
    let (rc, stdout, stderr) = match run_cmd(cinch_bin, &audit_args, None, &[]) {
        Ok(p) => (p.returncode, p.stdout, p.stderr),
        Err(e) => (-1, String::new(), e),
    };
    let structs = extract_key_u64(&stdout, "structs").unwrap_or(0);
    let cursor_pairs = extract_key_u64(&stdout, "cursor_pairs").unwrap_or(0);
    let violations = extract_key_u64(&stdout, "violations").unwrap_or(0);
    let ok = rc == 0 && structs > 0 && violations == 0;

    JsonValue::object(vec![
        ("gate", JsonValue::from("wave_cache_line_audit")),
        ("passed", JsonValue::Bool(ok)),
        (
            "checks",
            JsonValue::Array(vec![JsonValue::object(vec![
                ("source", JsonValue::from(spsc_src.to_string_lossy().into_owned())),
                ("structs_checked", JsonValue::from(structs)),
                ("cursor_pairs_checked", JsonValue::from(cursor_pairs)),
                ("violations", JsonValue::from(violations)),
                ("returncode", JsonValue::from(rc)),
                ("stdout", JsonValue::from(stdout.trim())),
                ("stderr", JsonValue::from(stderr.trim())),
                ("passed", JsonValue::Bool(ok)),
            ])]),
        ),
    ])
}

fn gate_wave_prim_verify_jpl(cinch_bin: &str, repo_root: &Path) -> JsonValue {
    let targets = [
        repo_root.join("packages/stdlib/prim/simd-ext.cinch"),
        repo_root.join("packages/stdlib/prim/wide.cinch"),
        repo_root.join("packages/stdlib/text/crc64.cinch"),
    ];
    let mut checks: Vec<JsonValue> = Vec::new();
    let mut passed = true;

    for target in targets {
        if !target.is_file() {
            passed = false;
            checks.push(JsonValue::object(vec![
                ("file", JsonValue::from(target.to_string_lossy().into_owned())),
                ("policy", JsonValue::from("jpl")),
                ("passed", JsonValue::Bool(false)),
                ("error", JsonValue::from(format!("missing {}", target.display()))),
            ]));
            continue;
        }
        let args = vec![
            "verify-prims".to_string(),
            "--policy=jpl".to_string(),
            "--json".to_string(),
            target.to_string_lossy().into_owned(),
        ];
        let (rc, stdout, stderr) = match run_cmd(cinch_bin, &args, None, &[]) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let payload = if !stdout.trim().is_empty() {
            json::parse(&stdout).ok()
        } else {
            None
        };
        let get_u = |k: &str| {
            payload
                .as_ref()
                .and_then(|p| p.get(k))
                .and_then(|v| v.as_u64())
                .unwrap_or(0)
        };
        let verified = get_u("verified");
        let obligations = get_u("obligations_total");
        let disproved = get_u("disproved");
        let rejected = get_u("rejected_by_policy");
        let unverified = get_u("unverified");

        let ok = rc == 0
            && obligations > 0
            && verified == obligations
            && disproved == 0
            && rejected == 0
            && unverified == 0;
        if !ok {
            passed = false;
        }
        checks.push(JsonValue::object(vec![
            ("file", JsonValue::from(target.to_string_lossy().into_owned())),
            ("policy", JsonValue::from("jpl")),
            ("obligations_total", JsonValue::from(obligations)),
            ("verified", JsonValue::from(verified)),
            ("disproved", JsonValue::from(disproved)),
            ("rejected_by_policy", JsonValue::from(rejected)),
            ("unverified", JsonValue::from(unverified)),
            ("returncode", JsonValue::from(rc)),
            ("stderr", JsonValue::from(stderr.trim())),
            ("passed", JsonValue::Bool(ok)),
        ]));
    }

    JsonValue::object(vec![
        ("gate", JsonValue::from("wave_prim_verify_jpl")),
        ("passed", JsonValue::Bool(passed)),
        ("checks", JsonValue::Array(checks)),
    ])
}

fn gate_wave_audit_unsafe(cinch_bin: &str, repo_root: &Path) -> JsonValue {
    let targets = [
        repo_root.join("packages/stdlib/prim/atomic.cinch"),
        repo_root.join("packages/stdlib/prim/sys/io/linux.cinch"),
        repo_root.join("packages/stdlib/prim/sys/io/darwin.cinch"),
    ];
    let mut checks: Vec<JsonValue> = Vec::new();
    let mut passed = true;

    for t in targets {
        if !t.is_file() {
            passed = false;
            checks.push(JsonValue::object(vec![
                ("file", JsonValue::from(t.to_string_lossy().into_owned())),
                ("passed", JsonValue::Bool(false)),
                ("error", JsonValue::from("file not found")),
            ]));
            continue;
        }
        let args = vec![
            "verify-prims".to_string(),
            "--audit-unsafe".to_string(),
            t.to_string_lossy().into_owned(),
        ];
        let (rc, stdout, stderr) = match run_cmd(cinch_bin, &args, None, &[]) {
            Ok(p) => (p.returncode, p.stdout, p.stderr),
            Err(e) => (-1, String::new(), e),
        };
        let line = stdout.lines().find(|ln| ln.contains("boundary-audit"));
        let parsed = line.and_then(|ln| {
            Some((
                extract_key_u64(ln, "unsafe")?,
                extract_key_u64(ln, "atomics")?,
                extract_key_u64(ln, "mem")?,
                extract_key_u64(ln, "asm")?,
                extract_key_u64(ln, "syscalls")?,
                extract_key_u64(ln, "violations")?,
            ))
        });
        let (u, atom, mem, asm, sys, viols, matched) = match parsed {
            Some((u, a, m, s, c, v)) => (u, a, m, s, c, v, true),
            None => (0, 0, 0, 0, 0, 0, false),
        };
        let ok = rc == 0 && matched && viols == 0;
        if !ok {
            passed = false;
        }
        checks.push(JsonValue::object(vec![
            ("file", JsonValue::from(t.to_string_lossy().into_owned())),
            ("unsafe", JsonValue::from(u)),
            ("atomics", JsonValue::from(atom)),
            ("mem", JsonValue::from(mem)),
            ("asm", JsonValue::from(asm)),
            ("syscalls", JsonValue::from(sys)),
            ("violations", JsonValue::from(viols)),
            ("returncode", JsonValue::from(rc)),
            ("stderr", JsonValue::from(stderr.trim())),
            ("passed", JsonValue::Bool(ok)),
        ]));
    }

    JsonValue::object(vec![
        ("gate", JsonValue::from("wave_audit_unsafe")),
        ("passed", JsonValue::Bool(passed)),
        ("checks", JsonValue::Array(checks)),
    ])
}

pub fn print_wave_sweep_table(summary: &JsonValue) {
    println!("Cinch Wave 1-7 Formal Verification Sweep");
    println!("{}", "=".repeat(106));
    println!(
        "{:<44} {:<38} {:>10} {:>10}",
        "Gate / Target", "Scope / Metric", "Violations", "Status"
    );
    println!("{}", "-".repeat(106));
    let Some(gates) = summary.get("gates").and_then(|v| v.as_array()) else {
        return;
    };
    for g in gates {
        let gname = g.get("gate").and_then(|v| v.as_str()).unwrap_or("");
        let checks = g.get("checks").and_then(|v| v.as_array()).unwrap_or(&[]);

        if gname == "wave_cache_line_audit" {
            for chk in checks {
                let label = "cache-line: Engine/Ring/Spsc.cinch";
                let sc = chk
                    .get("structs_checked")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let cp = chk
                    .get("cursor_pairs_checked")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let viols = chk.get("violations").and_then(|v| v.as_u64()).unwrap_or(0);
                let metric = format!("structs={sc} pairs={cp} (128B)");
                let st = if chk.get("passed").and_then(|v| v.as_bool()).unwrap_or(false) {
                    "PASS"
                } else {
                    "FAIL"
                };
                println!("{label:<44} {metric:<38} {viols:>10} {st:>10}");
            }
        } else if gname == "wave_prim_verify_jpl" {
            for chk in checks {
                let f = chk.get("file").and_then(|v| v.as_str()).unwrap_or("");
                let rel = f.split("packages/stdlib/").last().unwrap_or(f);
                let label = format!("prim-jpl: {rel}");
                let ver = chk.get("verified").and_then(|v| v.as_u64()).unwrap_or(0);
                let tot = chk
                    .get("obligations_total")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let viols = chk.get("disproved").and_then(|v| v.as_u64()).unwrap_or(0)
                    + chk
                        .get("rejected_by_policy")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0)
                    + chk.get("unverified").and_then(|v| v.as_u64()).unwrap_or(0);
                let metric = format!("verified={ver}/{tot} (LRAT KernelCert)");
                let st = if chk.get("passed").and_then(|v| v.as_bool()).unwrap_or(false) {
                    "PASS"
                } else {
                    "FAIL"
                };
                println!("{label:<44} {metric:<38} {viols:>10} {st:>10}");
            }
        } else if gname == "wave_proof_modules" {
            for chk in checks {
                let f = chk.get("file").and_then(|v| v.as_str()).unwrap_or("");
                let rel = f.split("packages/stdlib/").last().unwrap_or(f);
                let label = format!("impl-proof: {rel}");
                let ok = chk.get("passed").and_then(|v| v.as_bool()).unwrap_or(false);
                let viols = if ok { 0 } else { 1 };
                let st = if ok { "PASS" } else { "FAIL" };
                println!(
                    "{label:<44} {:<38} {viols:>10} {st:>10}",
                    "SizeOf/OffsetOf + LRAT rewrites + GADT"
                );
            }
        } else if gname == "wave_verify_codegen" {
            for chk in checks {
                let m = chk.get("module").and_then(|v| v.as_str()).unwrap_or("");
                let label = format!("verify-codegen: {m}");
                let ver = chk.get("verified").and_then(|v| v.as_u64()).unwrap_or(0);
                let funcs = chk.get("functions").and_then(|v| v.as_u64()).unwrap_or(0);
                let viols = chk.get("disproved").and_then(|v| v.as_u64()).unwrap_or(1);
                let metric = format!("verified={ver}/{funcs} (Core->LLVM LRAT)");
                let st = if chk.get("passed").and_then(|v| v.as_bool()).unwrap_or(false) {
                    "PASS"
                } else {
                    "FAIL"
                };
                println!("{label:<44} {metric:<38} {viols:>10} {st:>10}");
            }
        } else if gname == "wave_audit_unsafe" {
            for chk in checks {
                let f = chk.get("file").and_then(|v| v.as_str()).unwrap_or("");
                let rel = f.split("packages/stdlib/").last().unwrap_or(f);
                let label = format!("unsafe-audit: {rel}");
                let u = chk.get("unsafe").and_then(|v| v.as_u64()).unwrap_or(0);
                let atom = chk.get("atomics").and_then(|v| v.as_u64()).unwrap_or(0);
                let mem = chk.get("mem").and_then(|v| v.as_u64()).unwrap_or(0);
                let sys = chk.get("syscalls").and_then(|v| v.as_u64()).unwrap_or(0);
                let viols = chk.get("violations").and_then(|v| v.as_u64()).unwrap_or(1);
                let metric = format!("unsafe={u} atom={atom} mem={mem} sys={sys}");
                let st = if chk.get("passed").and_then(|v| v.as_bool()).unwrap_or(false) {
                    "PASS"
                } else {
                    "FAIL"
                };
                println!("{label:<44} {metric:<38} {viols:>10} {st:>10}");
            }
        }
    }
    println!("{}", "=".repeat(106));
    let overall = summary
        .get("passed")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    println!(
        "Overall Wave Sweep: {}",
        if overall { "PASS" } else { "FAIL" }
    );
}

pub fn run_formal_gates(cfg: &FormalGatesConfig) -> i32 {
    let repo_root = canonicalize_or_self(&cfg.repo_root);
    let cinch_bin = resolve_cinch_bin(Some(&cfg.cinch), &repo_root);

    let mut gates: Vec<JsonValue> = Vec::new();
    let mut manifests = cfg.manifests.clone();

    if !cfg.entries.is_empty() || !cfg.verify_prims.is_empty() {
        let (g1, discovered) = gate_prim_verify_strict(
            &cinch_bin,
            &cfg.entries,
            &cfg.verify_prims,
            cfg.out_dir.as_deref(),
        );
        gates.push(g1);
        for m in discovered {
            if !manifests.contains(&m) {
                manifests.push(m);
            }
        }
    } else if !cfg.wave_sweep {
        gates.push(JsonValue::object(vec![
            ("gate", JsonValue::from("prim_verify_strict")),
            ("passed", JsonValue::Bool(true)),
            ("skipped", JsonValue::Bool(true)),
        ]));
    }

    if !manifests.is_empty() || !cfg.wave_sweep {
        gates.push(gate_tcb_allowlist(
            &manifests,
            &cfg.allowlist,
            cfg.strict_jpl,
        ));
    }

    if cfg.wave_sweep {
        gates.push(gate_wave_cache_line_audit(&cinch_bin, &repo_root));
        gates.push(gate_wave_prim_verify_jpl(&cinch_bin, &repo_root));
        gates.push(gate_wave_proof_modules(&cinch_bin, &repo_root));
        gates.push(gate_wave_verify_codegen(&cinch_bin, &repo_root));
        gates.push(gate_wave_audit_unsafe(&cinch_bin, &repo_root));
    }

    if !cfg.run_bins.is_empty() || !cfg.wave_sweep {
        gates.push(gate_rc_leak_check(&cfg.run_bins));
    }

    if !cfg.cinchifs.is_empty() {
        gates.push(gate_kernel_abi_and_cache_line(
            &cinch_bin,
            &cfg.cinchifs,
            cfg.abi_spec.as_deref(),
            cfg.abi_target.as_deref(),
        ));
    }

    let overall = gates
        .iter()
        .all(|g| g.get("passed").and_then(|v| v.as_bool()).unwrap_or(false));
    let summary = JsonValue::object(vec![
        ("passed", JsonValue::Bool(overall)),
        ("cinch", JsonValue::from(cinch_bin)),
        ("wave_sweep", JsonValue::Bool(cfg.wave_sweep)),
        ("gates", JsonValue::Array(gates)),
    ]);

    if let Some(ref json_out) = cfg.json_out {
        if let Some(parent) = json_out.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        let _ = fs::write(json_out, format!("{}\n", summary.to_string_pretty()));
    }

    if cfg.json_mode {
        println!("{}", summary.to_string_pretty());
    } else if cfg.wave_sweep {
        print_wave_sweep_table(&summary);
        println!("\n--- JSON Summary ---");
        println!("{}", summary.to_string_pretty());
    } else if let Some(gs) = summary.get("gates").and_then(|v| v.as_array()) {
        for g in gs {
            let name = g.get("gate").and_then(|v| v.as_str()).unwrap_or("");
            let skipped = g.get("skipped").and_then(|v| v.as_bool()).unwrap_or(false);
            let ok = g.get("passed").and_then(|v| v.as_bool()).unwrap_or(false);
            if skipped {
                println!("[SKIP] {name}");
            } else if ok {
                println!("[PASS] {name}");
            } else {
                println!("[FAIL] {name}");
                println!("{}", g.to_string_pretty());
            }
        }
    }

    if overall {
        0
    } else {
        1
    }
}
