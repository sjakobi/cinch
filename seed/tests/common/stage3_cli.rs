#![allow(dead_code)]

//! Helpers for routing stripped Rust-seed integration tests directly through
//! the Stage 3 self-hosted Cinch compiler binary.

use cinch::json_util::{parse_json, Json};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Locate the Stage 3 self-hosted compiler executable.
/// In a stage run, CINCH_TEST_COMPILER is the compilation wrapper. CLI
/// subcommands such as doc and fmt need the matching standalone binary.
pub fn stage3_compiler() -> PathBuf {
    if let Some(dir) = std::env::var_os("CINCH_TEST_STANDALONE") {
        let cli = PathBuf::from(dir).join("cinch");
        assert!(cli.is_file(), "missing staged CLI at {}", cli.display());
        return cli;
    }
    if let Some(p) = std::env::var_os("CINCH_TEST_COMPILER") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return pb;
        }
    }
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap_or(manifest_dir);
    for candidate in [
        repo_root.join("build/modules/cinch"),
        repo_root.join("build/bootstrap/stage3/cinch"),
    ] {
        if candidate.is_file() {
            return candidate;
        }
    }
    panic!(
        "Stage 3 compiler not found (checked CINCH_TEST_COMPILER, build/modules/cinch, build/bootstrap/stage3/cinch)"
    );
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocBlock {
    pub summary: String,
    pub markdown: String,
    pub legacy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocDecl {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub signature: String,
    pub line: usize,
    pub doc: Option<DocBlock>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleDoc {
    pub module: String,
    pub file: String,
    pub doc: Option<DocBlock>,
    pub declarations: Vec<DocDecl>,
    pub diagnostics: Vec<String>,
    pub orphans: Vec<String>,
}

fn parse_doc_block(val: &Json) -> Option<DocBlock> {
    match val {
        Json::Null => None,
        Json::Obj(_) => Some(DocBlock {
            summary: val.get("summary").and_then(Json::as_str).unwrap_or("").to_string(),
            markdown: val.get("markdown").and_then(Json::as_str).unwrap_or("").to_string(),
            legacy: val.get("legacy").and_then(Json::as_bool).unwrap_or(false),
        }),
        _ => None,
    }
}

/// Extract canonical documentation metadata by invoking `<stage3> doc extract`.
pub fn doc_extract(
    source: &str,
    module_name: Option<&str>,
    file_name: &str,
) -> Result<ModuleDoc, String> {
    let dir = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    let safe_file = Path::new(file_name)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "module.cinch".to_string());
    let tmp_file = dir.path().join(if safe_file.ends_with(".cinch") {
        safe_file
    } else {
        format!("{safe_file}.cinch")
    });
    std::fs::write(&tmp_file, source).map_err(|e| format!("write {}: {e}", tmp_file.display()))?;

    let mut cmd = Command::new(stage3_compiler());
    cmd.arg("doc").arg("extract").arg(&tmp_file);
    if let Some(m) = module_name {
        cmd.arg("--module").arg(m);
    }
    let out = cmd.output().map_err(|e| format!("run stage3 doc extract: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "stage3 doc extract failed (exit {:?}): {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let json = parse_json(&stdout).map_err(|e| format!("parse doc extract JSON: {e}\n{stdout}"))?;

    let module = json.get("module").and_then(Json::as_str).unwrap_or("").to_string();
    let file = json.get("file").and_then(Json::as_str).unwrap_or("").to_string();
    let doc = json.get("doc").and_then(parse_doc_block);
    let diagnostics = json
        .get("diagnostics")
        .and_then(|v| match v {
            Json::Arr(xs) => Some(
                xs.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();
    let orphans = json
        .get("orphans")
        .and_then(|v| match v {
            Json::Arr(xs) => Some(
                xs.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();
    let declarations = json
        .get("declarations")
        .and_then(|v| match v {
            Json::Arr(xs) => Some(
                xs.iter()
                    .map(|d| DocDecl {
                        id: d.get("id").and_then(Json::as_str).unwrap_or("").to_string(),
                        name: d.get("name").and_then(Json::as_str).unwrap_or("").to_string(),
                        kind: d.get("kind").and_then(Json::as_str).unwrap_or("").to_string(),
                        signature: d
                            .get("signature")
                            .and_then(Json::as_str)
                            .unwrap_or("")
                            .to_string(),
                        line: d
                            .get("line")
                            .and_then(Json::as_num)
                            .map(|n| n as usize)
                            .unwrap_or(0),
                        doc: d.get("doc").and_then(parse_doc_block),
                    })
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();

    Ok(ModuleDoc {
        module,
        file,
        doc,
        declarations,
        diagnostics,
        orphans,
    })
}

/// Flatten declarations for compatibility with existing `cinchdoc::flatten` callers.
pub fn doc_flatten<'a>(decls: &'a [DocDecl], out: &mut Vec<&'a DocDecl>) {
    out.extend(decls.iter());
}

/// Render documentation Markdown for a module source via `<stage3> doc render`.
pub fn doc_render(source: &str, file_name: &str) -> Result<String, String> {
    let dir = tempfile::tempdir().map_err(|e| format!("tempdir: {e}"))?;
    let safe_file = Path::new(file_name)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "module.cinch".to_string());
    let tmp_file = dir.path().join(if safe_file.ends_with(".cinch") {
        safe_file
    } else {
        format!("{safe_file}.cinch")
    });
    std::fs::write(&tmp_file, source).map_err(|e| format!("write {}: {e}", tmp_file.display()))?;
    let out = Command::new(stage3_compiler())
        .arg("doc")
        .arg("render")
        .arg(&tmp_file)
        .output()
        .map_err(|e| format!("run stage3 doc render: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "stage3 doc render failed (exit {:?}): {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Frame one JSON-RPC message with an LSP `Content-Length` header.
pub fn lsp_frame(body: &str) -> String {
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
}

/// Read one `Content-Length`-framed JSON-RPC body from `reader`.
pub fn lsp_read_frame<R: std::io::BufRead>(reader: &mut R) -> Option<String> {
    let mut content_length: Option<usize> = None;
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
            content_length = rest.trim().parse::<usize>().ok();
        }
    }
    let len = content_length?;
    let mut buf = vec![0u8; len];
    std::io::Read::read_exact(reader, &mut buf).ok()?;
    String::from_utf8(buf).ok()
}

/// Client driving the real Stage 3 `<stage3> lsp` process over stdio JSON-RPC.
pub struct Stage3LspClient {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    stdout: std::io::BufReader<std::process::ChildStdout>,
    next_id: i64,
}

impl Stage3LspClient {
    pub fn spawn() -> Self {
        let mut cmd = Command::new(stage3_compiler());
        if let Some(ifaces) = std::env::var_os("CINCH_TEST_INTERFACES") {
            let pb = PathBuf::from(ifaces);
            if pb.is_file() {
                cmd.arg("--interfaces").arg(pb);
            }
        }
        let mut child = cmd
            .arg("lsp")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn stage3 lsp");
        let stdin = child.stdin.take().expect("lsp stdin");
        let stdout = std::io::BufReader::new(child.stdout.take().expect("lsp stdout"));
        Self {
            child,
            stdin,
            stdout,
            next_id: 1,
        }
    }

    pub fn send_raw(&mut self, body: &str) {
        use std::io::Write;
        let framed = lsp_frame(body);
        self.stdin.write_all(framed.as_bytes()).expect("write lsp frame");
        self.stdin.flush().expect("flush lsp frame");
    }

    pub fn recv_raw(&mut self) -> Option<String> {
        lsp_read_frame(&mut self.stdout)
    }

    pub fn request_json(&mut self, method: &str, params: Json) -> Json {
        let id = self.next_id;
        self.next_id += 1;
        let body = Json::obj(vec![
            ("jsonrpc", Json::Str("2.0".to_string())),
            ("id", Json::Num(id as f64)),
            ("method", Json::Str(method.to_string())),
            ("params", params),
        ])
        .to_text();
        self.send_raw(&body);
        loop {
            let msg = self.recv_raw().unwrap_or_else(|| panic!("lsp closed waiting for {method}"));
            let parsed = parse_json(&msg).expect("lsp response JSON");
            if parsed.get("id").is_some() {
                return parsed;
            }
        }
    }

    pub fn notify(&mut self, method: &str, params: Json) {
        let body = Json::obj(vec![
            ("jsonrpc", Json::Str("2.0".to_string())),
            ("method", Json::Str(method.to_string())),
            ("params", params),
        ])
        .to_text();
        self.send_raw(&body);
    }

    pub fn shutdown(mut self) {
        let _ = self.request_json("shutdown", Json::Null);
        self.notify("exit", Json::Null);
        let _ = self.child.wait();
    }
}

impl Drop for Stage3LspClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Run a sequence of lines through `<stage3> repl --plain` and return `(exit_code, stdout, stderr)`.
pub fn run_repl_script(lines: &[&str]) -> (i32, String, String) {
    use std::io::Write;
    let mut child = Command::new(stage3_compiler())
        .args(["repl", "--plain"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn stage3 repl --plain");
    {
        let stdin = child.stdin.as_mut().expect("repl stdin");
        for line in lines {
            writeln!(stdin, "{line}").expect("write repl line");
        }
    }
    let out = child.wait_with_output().expect("wait stage3 repl");
    (
        out.status.code().unwrap_or(1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}
