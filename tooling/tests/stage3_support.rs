#![allow(dead_code)]
use std::{collections::BTreeMap, env, fs, io::{BufRead, BufReader, Read, Write}, ops::Index, path::PathBuf, process::{Child, ChildStdin, Command, Output, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, mpsc::{self, Receiver}}, thread, time::Duration};

#[derive(Clone, Debug, PartialEq)]
pub enum Json { Null, Bool(bool), Num(i64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }
impl Json {
    pub fn str(&self) -> &str { if let Self::Str(s) = self { s } else { panic!("expected string: {self:?}") } }
    pub fn arr(&self) -> &[Json] { if let Self::Arr(a) = self { a } else { panic!("expected array: {self:?}") } }
    pub fn num(&self) -> i64 { if let Self::Num(n) = self { *n } else { panic!("expected integer: {self:?}") } }
    pub fn encode(&self) -> String { match self {
        Self::Null => "null".into(), Self::Bool(v) => v.to_string(), Self::Num(v) => v.to_string(),
        Self::Str(v) => { let mut s = String::from("\""); for c in v.chars() { match c { '"' => s.push_str("\\\""), '\\' => s.push_str("\\\\"), '\n' => s.push_str("\\n"), '\r' => s.push_str("\\r"), '\t' => s.push_str("\\t"), c if c < ' ' => s.push_str(&format!("\\u{:04x}", c as u32)), c => s.push(c) } } s.push('"'); s },
        Self::Arr(v) => format!("[{}]", v.iter().map(Self::encode).collect::<Vec<_>>().join(",")),
        Self::Obj(v) => format!("{{{}}}", v.iter().map(|(k,v)| format!("{}:{}", text(k).encode(), v.encode())).collect::<Vec<_>>().join(",")),
    } }
}
impl Index<&str> for Json { type Output = Json; fn index(&self, key: &str) -> &Json { match self { Self::Obj(o) => o.get(key).unwrap_or_else(|| panic!("missing {key}: {self:?}")), _ => panic!("expected object: {self:?}") } } }
impl Index<usize> for Json { type Output = Json; fn index(&self, i: usize) -> &Json { &self.arr()[i] } }
pub fn text(s: &str) -> Json { Json::Str(s.into()) }
pub fn obj(items: &[(&str, Json)]) -> Json { Json::Obj(items.iter().map(|(k,v)| (k.to_string(), v.clone())).collect()) }
pub fn array(items: &[Json]) -> Json { Json::Arr(items.to_vec()) }
pub fn parse(s: &str) -> Json {
    struct Parser<'a> { s: &'a [u8], i: usize }
    impl Parser<'_> {
        fn ws(&mut self) { while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() { self.i += 1; } }
        fn byte(&mut self, b: u8) { self.ws(); assert_eq!(self.s.get(self.i), Some(&b), "invalid JSON at {}", self.i); self.i += 1; }
        fn string(&mut self) -> String {
            self.byte(b'"'); let mut out = Vec::new();
            loop { let b = self.s[self.i]; self.i += 1; match b {
                b'"' => return String::from_utf8(out).unwrap(),
                b'\\' => { let b = self.s[self.i]; self.i += 1; match b {
                    b'"' | b'\\' | b'/' => out.push(b), b'n' => out.push(b'\n'), b'r' => out.push(b'\r'), b't' => out.push(b'\t'), b'b' => out.push(8), b'f' => out.push(12),
                    b'u' => { let mut cp = self.hex(); if (0xd800..=0xdbff).contains(&cp) { self.byte(b'\\'); self.byte(b'u'); let low = self.hex(); assert!((0xdc00..=0xdfff).contains(&low)); cp = 0x10000 + ((cp - 0xd800) << 10) + low - 0xdc00; } let mut buf = [0;4]; out.extend_from_slice(char::from_u32(cp).unwrap().encode_utf8(&mut buf).as_bytes()); },
                    _ => panic!("invalid JSON escape"),
                } },
                b if b < 32 => panic!("invalid control character"), b => out.push(b),
            } }
        }
        fn hex(&mut self) -> u32 { let h = std::str::from_utf8(&self.s[self.i..self.i+4]).unwrap(); self.i += 4; u32::from_str_radix(h,16).unwrap() }
        fn value(&mut self) -> Json { self.ws(); match self.s[self.i] {
            b'"' => Json::Str(self.string()),
            b'[' => { self.i += 1; let mut a = Vec::new(); self.ws(); if self.s[self.i] != b']' { loop { a.push(self.value()); self.ws(); if self.s[self.i] == b']' { break; } self.byte(b','); } } self.byte(b']'); Json::Arr(a) },
            b'{' => { self.i += 1; let mut o = BTreeMap::new(); self.ws(); if self.s[self.i] != b'}' { loop { let k = self.string(); self.byte(b':'); assert!(o.insert(k,self.value()).is_none(), "duplicate JSON key"); self.ws(); if self.s[self.i] == b'}' { break; } self.byte(b','); } } self.byte(b'}'); Json::Obj(o) },
            b'n' => { assert_eq!(&self.s[self.i..self.i+4],b"null"); self.i += 4; Json::Null },
            b't' => { assert_eq!(&self.s[self.i..self.i+4],b"true"); self.i += 4; Json::Bool(true) },
            b'f' => { assert_eq!(&self.s[self.i..self.i+5],b"false"); self.i += 5; Json::Bool(false) },
            _ => { let start = self.i; if self.s[self.i] == b'-' { self.i += 1; } while self.i < self.s.len() && self.s[self.i].is_ascii_digit() { self.i += 1; } Json::Num(std::str::from_utf8(&self.s[start..self.i]).unwrap().parse().unwrap()) },
        } }
    }
    let mut p = Parser { s: s.as_bytes(), i: 0 }; let v = p.value(); p.ws(); assert_eq!(p.i,s.len(), "trailing JSON"); v
}

pub fn root() -> PathBuf { env::var_os("CINCH_TEST_ROOT").map(PathBuf::from).expect("run through tooling/tests/run_stage3_*.sh") }
pub fn stage_dir() -> PathBuf { env::var_os("CINCH_BOOTSTRAP_BUILD").map(PathBuf::from).unwrap_or_else(|| root().join("build/bootstrap")).join("stage3") }
pub fn compiler() -> PathBuf { let p = stage_dir().join("cinch"); assert!(p.is_file(), "Stage 3 compiler missing: {}", p.display()); p }
pub fn base() -> PathBuf { let p = stage_dir().join("base.cpk"); assert!(p.is_file(), "Stage 3 base package missing: {}", p.display()); p }
pub fn assert_leak_free(stderr: &str) { let lines: Vec<_> = stderr.lines().filter(|l| l.contains("cinch-leak:")).collect(); assert!(!lines.is_empty(), "missing leak-check report: {stderr}"); for line in lines { assert!(line.split_whitespace().any(|w| w == "leaked=0"), "RC leak: {line}"); } }
pub fn contains(s: &str, needle: &str) { assert!(s.contains(needle), "missing {needle:?} in {s:?}"); }
pub fn run(mut cmd: Command) -> Output {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().expect("start command");
    let mut stdout = child.stdout.take().unwrap(); let mut stderr = child.stderr.take().unwrap();
    let out = thread::spawn(move || { let mut b = Vec::new(); stdout.read_to_end(&mut b).unwrap(); b });
    let err = thread::spawn(move || { let mut b = Vec::new(); stderr.read_to_end(&mut b).unwrap(); b });
    let (tx,rx) = mpsc::channel(); let pid = child.id();
    let waiter = thread::spawn(move || { let result = child.wait(); let _ = tx.send(result); });
    let result = rx.recv_timeout(Duration::from_secs(60));
    if result.is_err() { let _ = Command::new("kill").args(["-KILL", &pid.to_string()]).status(); }
    waiter.join().unwrap();
    Output { status: result.expect("command exceeded 60s").unwrap(), stdout: out.join().unwrap(), stderr: err.join().unwrap() }
}
static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);
pub struct Temp(pub PathBuf);
impl Temp { pub fn new() -> Self { let p = env::temp_dir().join(format!("cinch-stage3-{}-{}", std::process::id(), NEXT_TEMP.fetch_add(1,Ordering::Relaxed))); fs::create_dir(&p).unwrap(); Self(p) } pub fn source(&self, name: &str, body: &str) -> String { let p = self.0.join(name); fs::write(&p, body).unwrap(); p.to_str().unwrap().into() } }
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

pub struct Lsp { child: Child, input: Option<ChildStdin>, messages: Receiver<Result<Json,String>>, stderr: Option<thread::JoinHandle<String>>, notes: Vec<Json>, next_id: i64, closed: bool }
impl Lsp {
    pub fn new() -> Self {
        Self::with_args(&[])
    }
    pub fn with_args(args: &[&str]) -> Self {
        let mut child = Command::new(compiler())
            .args(args)
            .arg("--interfaces")
            .arg(base())
            .arg("lsp")
            .env("CINCH_LEAK_CHECK", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take(); let stdout = child.stdout.take().unwrap(); let mut stderr = child.stderr.take().unwrap();
        let (tx,rx) = mpsc::channel();
        thread::spawn(move || { let mut reader = BufReader::new(stdout); loop {
            let result = (|| -> Result<Json,String> { let mut length = None; loop { let mut line = String::new(); if reader.read_line(&mut line).map_err(|e| e.to_string())? == 0 { return Err("LSP stdout closed".into()); } if line.trim().is_empty() { break; } if let Some((key,value)) = line.split_once(':') { if key.eq_ignore_ascii_case("Content-Length") { length = Some(value.trim().parse::<usize>().map_err(|e| e.to_string())?); } } } let mut body = vec![0;length.ok_or("missing Content-Length")?]; reader.read_exact(&mut body).map_err(|e| e.to_string())?; Ok(parse(&String::from_utf8(body).map_err(|e|e.to_string())?)) })();
            let failed = result.is_err(); if tx.send(result).is_err() || failed { break; }
        } });
        let stderr = Some(thread::spawn(move || { let mut s = String::new(); stderr.read_to_string(&mut s).unwrap(); s }));
        Self { child,input,messages:rx,stderr,notes:Vec::new(),next_id:0,closed:false }
    }
    fn send(&mut self, payload: Json) { let body = payload.encode(); let input = self.input.as_mut().unwrap(); write!(input,"Content-Length: {}\r\n\r\n{}",body.len(),body).unwrap(); input.flush().unwrap(); }
    fn recv(&self) -> Json { self.messages.recv_timeout(Duration::from_secs(15)).expect("LSP response timeout").expect("LSP protocol error") }
    pub fn request(&mut self, method: &str, params: Json) -> Json { self.next_id += 1; let id = Json::Num(self.next_id); self.send(obj(&[("jsonrpc",text("2.0")),("id",id.clone()),("method",text(method)),("params",params)])); loop { let msg = self.recv(); if let Json::Obj(o) = &msg { if o.get("id") == Some(&id) { return msg; } } self.notes.push(msg); } }
    pub fn notify(&mut self, method: &str, params: Json) { self.send(obj(&[("jsonrpc",text("2.0")),("method",text(method)),("params",params)])); }
    pub fn initialize(&mut self) -> Json { let r = self.request("initialize",obj(&[("processId",Json::Null),("rootUri",text("file:///workspace")),("capabilities",obj(&[]))])); self.notify("initialized",obj(&[])); r }
    fn diagnostics(&mut self, uri: &str) -> Json { let matches = |m: &Json| if let Json::Obj(o) = m { o.get("method") == Some(&text("textDocument/publishDiagnostics")) && m["params"]["uri"].str() == uri } else { false }; if let Some(i) = self.notes.iter().position(matches) { return self.notes.remove(i); } loop { let m = self.recv(); if matches(&m) { return m; } self.notes.push(m); } }
    pub fn open(&mut self, uri: &str, source: &str) -> Json { self.notify("textDocument/didOpen",obj(&[("textDocument",obj(&[("uri",text(uri)),("languageId",text("cinch")),("version",Json::Num(1)),("text",text(source))]))])); self.diagnostics(uri) }
    pub fn change(&mut self, uri: &str, source: &str) -> Json { self.notify("textDocument/didChange",obj(&[("textDocument",obj(&[("uri",text(uri)),("version",Json::Num(2))])),("contentChanges",array(&[obj(&[("text",text(source))])]))])); self.diagnostics(uri) }
    pub fn close_doc(&mut self, uri: &str) -> Json { self.notify("textDocument/didClose",doc(uri)); self.diagnostics(uri) }
    pub fn at(&mut self, method: &str, uri: &str, source: &str, needle: &str, offset: usize) -> Json { let (line,col) = position(source,needle,offset); self.request(method,obj(&[("textDocument",obj(&[("uri",text(uri))])),("position",obj(&[("line",Json::Num(line as i64)),("character",Json::Num(col as i64))]))])) }
    pub fn goals(&mut self, uri: &str) -> Json { self.request("cinch/proofGoals",doc(uri))["result"]["goals"].clone() }
    pub fn goal(&mut self, uri: &str, source: &str, needle: &str, offset: usize) -> Json { let r = self.at("cinch/proofGoal",uri,source,needle,offset); assert_eq!(r["result"]["goals"].arr().len(),1,"{r:?}"); r["result"]["goals"][0].clone() }
    pub fn hover(&mut self, uri: &str, source: &str, needle: &str, offset: usize) -> String { self.at("textDocument/hover",uri,source,needle,offset)["result"]["contents"]["value"].str().into() }
    pub fn close(&mut self) {
        assert!(!self.closed);
        assert_eq!(self.request("shutdown",Json::Null)["result"],Json::Null);
        self.notify("exit",Json::Null);
        self.input.take();
        let pid = self.child.id();
        let (tx,rx) = mpsc::channel();
        thread::scope(|scope| {
            let child = &mut self.child;
            scope.spawn(move || { let _ = tx.send(child.wait()); });
            if rx.recv_timeout(Duration::from_secs(15)).is_err() {
                let _ = Command::new("kill").args(["-KILL",&pid.to_string()]).status();
                panic!("LSP shutdown timeout");
            }
        });
        assert!(self.child.try_wait().unwrap().unwrap().success());
        self.closed = true;
        let stderr = self.stderr.take().unwrap().join().unwrap();
        assert_leak_free(&stderr);
    }
}
impl Drop for Lsp { fn drop(&mut self) { if !self.closed { if thread::panicking() { let _ = self.child.kill(); let _ = self.child.wait(); } else { self.close(); } } } }
pub fn doc(uri: &str) -> Json { obj(&[("textDocument",obj(&[("uri",text(uri))]))]) }
pub fn position(src: &str, needle: &str, offset: usize) -> (usize,usize) { for (line,s) in src.lines().enumerate() { if let Some(col) = s.find(needle) { return (line,s[..col].chars().count()+offset); } } panic!("source missing {needle:?}") }
