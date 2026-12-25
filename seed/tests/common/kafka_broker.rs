//! Native test broker transport. Kafka decoding, controls, errors and all
//! persistent state live in mock-broker.cinch; Rust only moves opaque frames.

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::Mode;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::os::unix::process::CommandExt;
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const MAX_FRAME: usize = 64 * 1024 * 1024;
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);
const FROZEN_MOCK_SHA256: &str = "d64a310f9fb01d38eb5ae19cfa435405bd687bb9a9567324188b9b1cb486beaa";

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// Assemble runtime package sources and caller-supplied generated entry modules.
/// Extra files use flat names, e.g. ("TestManaged.cinch", generated_source).
/// Explicit Mock overrides are never silently replaced by canonical sources.
/// CINCH_KAFKA_MOCK_SOURCE_SHA256 optionally pins a newer explicit snapshot;
/// without it an override must match the agreed frozen Mock snapshot.
pub fn project(tag: &str, extra: &[(&str, &str)]) -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut sources = BTreeMap::new();
    load_package(&root.join("packages/kafka-client"), &mut HashSet::new(), &mut sources)?;
    if let Some(path) = std::env::var_os("CINCH_KAFKA_MOCK_SOURCE") {
        let path = PathBuf::from(path);
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("read explicit Mock source {}: {error}", path.display()))?;
        let expected = std::env::var("CINCH_KAFKA_MOCK_SOURCE_SHA256")
            .unwrap_or_else(|_| FROZEN_MOCK_SHA256.to_owned());
        let actual = format!("{:x}", Sha256::digest(&bytes));
        if expected != actual {
            return Err(format!("explicit Mock source digest mismatch for {}: expected {expected}, got {actual}", path.display()));
        }
        let source = String::from_utf8(bytes).map_err(|error| format!("Mock source UTF-8: {error}"))?;
        sources.insert("kafka/client/mock/cluster.cinch".into(), source);
    } else if std::env::var_os("CINCH_KAFKA_MOCK_SOURCE_SHA256").is_some() {
        return Err("CINCH_KAFKA_MOCK_SOURCE_SHA256 requires CINCH_KAFKA_MOCK_SOURCE".into());
    }
    for name in ["mock-broker", "mock-control"] {
        let path = root.join(format!("packages/kafka-client/tests/{name}.cinch"));
        sources.insert(format!("{name}.cinch"), std::fs::read_to_string(&path)
            .map_err(|error| format!("read {}: {error}", path.display()))?);
    }
    for &(name, source) in extra {
        if Path::new(name).components().count() != 1 || !name.ends_with(".cinch") {
            return Err(format!("fixture source must have a flat .cinch name: {name}"));
        }
        if sources.insert(name.into(), source.into()).is_some() {
            return Err(format!("duplicate fixture source: {name}"));
        }
    }
    let borrowed: Vec<_> = sources.iter().map(|(name, source)| (name.as_str(), source.as_str())).collect();
    Ok(super::project(tag, &borrowed))
}

fn load_package(directory: &Path, visited: &mut HashSet<PathBuf>, sources: &mut BTreeMap<String, String>) -> Result<(), String> {
    let directory = directory.canonicalize().map_err(|error| format!("package {}: {error}", directory.display()))?;
    if !visited.insert(directory.clone()) { return Ok(()); }
    let manifest_path = directory.join("package.toml");
    let manifest: serde_json::Value = cinch::manifest::parse_manifest_json(
        &std::fs::read_to_string(&manifest_path)
            .map_err(|error| format!("read {}: {error}", manifest_path.display()))?,
    )
    .map_err(|error| format!("parse {}: {error}", manifest_path.display()))?;
    if let Some(dependencies) = manifest["dependencies"].as_array() {
        for dependency in dependencies {
            if dependency["source"].as_str() != Some("path") {
                return Err(format!("native Kafka fixture requires path dependency: {dependency}"));
            }
            let relative = dependency["path"].as_str().ok_or("dependency has no path")?;
            load_package(&directory.join(relative), visited, sources)?;
        }
    }
    for module in manifest["modules"].as_array().ok_or("package has no modules array")? {
        let relative = module["path"].as_str().ok_or("module has no path")?;
        // A manifest entry names its module only to override the name its
        // path derives (`kafka/errors.cinch` is `kafka/errors`).
        let name = match module["name"].as_str() {
            Some(name) => name,
            None => relative.strip_suffix(".cinch").ok_or_else(|| format!("module path {relative} is not a .cinch source"))?,
        };
        let path = directory.join(relative);
        let source = std::fs::read_to_string(&path).map_err(|error| format!("read {}: {error}", path.display()))?;
        if sources.insert(format!("{name}.cinch"), source).is_some() {
            return Err(format!("duplicate package module: {name}"));
        }
    }
    Ok(())
}

/// Build using the selected test frontend (including a configured native rung),
/// not a direct seed-only driver invocation.
pub fn build(directory: &Path, entry: &str, output: &str) -> Result<PathBuf, String> {
    let executable = directory.join(output);
    match super::drive_with_profile(Mode::Build, StageMode::Refresh, directory, entry,
        Some(executable.clone()), &TargetProfile::native())? {
        0 => Ok(executable),
        status => Err(format!("native Kafka fixture {entry} build exited {status}")),
    }
}

struct Exchange {
    input: ChildStdin,
    output: ChildStdout,
}

impl Exchange {
    /// None is the native pipe-only -1 ACK-loss sentinel. It closes only this
    /// TCP connection: no process restart, state reset or sentinel forwarding.
    fn frame(&mut self, request: &[u8]) -> io::Result<Option<Vec<u8>>> {
        self.input.write_all(request)?;
        self.input.flush()?;
        let mut prefix = [0; 4];
        self.output.read_exact(&mut prefix)?;
        let length = i32::from_be_bytes(prefix);
        if length == -1 { return Ok(None); }
        if length < 0 || length as usize > MAX_FRAME {
            return Err(invalid(format!("invalid native broker response length {length}")));
        }
        let mut response = vec![0; 4 + length as usize];
        response[..4].copy_from_slice(&prefix);
        self.output.read_exact(&mut response[4..])?;
        Ok(Some(response))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatePhase { Request, Response }

struct GateState {
    remaining: usize,
    claimed: bool,
    released: bool,
}

struct Gate {
    api_key: i16,
    phase: GatePhase,
    prefix_bytes: usize,
    state: Mutex<GateState>,
    changed: Condvar,
    receipt: mpsc::Sender<GateReceipt>,
}

/// Records the exact transport boundary reached, without interpreting a body.
/// Response receipts follow actual Mock processing; request receipts precede it.
pub struct GateReceipt {
    pub api_key: i16,
    pub prefix_bytes: usize,
    pub phase: GatePhase,
    peer: TcpStream,
}

impl GateReceipt {
    /// Observe the actual client's socket close, even while its reply remains
    /// held at the gate. This never fabricates a response or changes broker state.
    pub fn wait_peer_closed(&self, timeout: Duration) -> io::Result<()> {
        self.peer.set_read_timeout(Some(timeout))?;
        let mut byte = [0];
        match self.peer.peek(&mut byte) {
            Ok(0) => Ok(()),
            Ok(_) => Err(invalid("client sent more bytes instead of closing stalled socket")),
            Err(error) => Err(error),
        }
    }
}

pub struct FrameGate {
    gate: Arc<Gate>,
    receipts: mpsc::Receiver<GateReceipt>,
}

impl FrameGate {
    pub fn wait(&self, timeout: Duration) -> io::Result<GateReceipt> {
        self.receipts.recv_timeout(timeout).map_err(|error|
            io::Error::new(io::ErrorKind::TimedOut, format!("native frame gate receipt: {error}")))
    }

    pub fn release(&self) {
        self.gate.state.lock().unwrap_or_else(|p| p.into_inner()).released = true;
        self.gate.changed.notify_all();
    }
}

impl Drop for FrameGate {
    fn drop(&mut self) { self.release(); }
}

struct Shared {
    stopping: AtomicBool,
    exchange: Mutex<Exchange>,
    child: Arc<Mutex<Child>>,
    sockets: Mutex<BTreeMap<u64, TcpStream>>,
    sockets_changed: Condvar,
    gates: Mutex<Vec<Arc<Gate>>>,
    fatal: Mutex<Option<String>>,
}

impl Shared {
    fn fail(&self, error: io::Error) {
        let mut fatal = self.fatal.lock().unwrap_or_else(|poison| poison.into_inner());
        if fatal.is_none() { *fatal = Some(error.to_string()); }
        self.stopping.store(true, Ordering::Release);
        let _ = self.child.lock().unwrap_or_else(|poison| poison.into_inner()).kill();
        self.close_sockets();
    }

    fn close_sockets(&self) {
        for socket in self.sockets.lock().unwrap_or_else(|poison| poison.into_inner()).values() {
            let _ = socket.shutdown(Shutdown::Both);
        }
        self.sockets_changed.notify_all();
        for gate in self.gates.lock().unwrap_or_else(|p| p.into_inner()).iter() {
            gate.state.lock().unwrap_or_else(|p| p.into_inner()).released = true;
            gate.changed.notify_all();
        }
    }
}

/// Owns one native state authority and an ephemeral localhost TCP endpoint.
/// Foreground, control, and dedicated heartbeat clients share that process.
/// Clients must send native reset with this endpoint before the first scenario.
pub struct NativeBroker {
    address: SocketAddr,
    shared: Arc<Shared>,
    accept: Option<JoinHandle<()>>,
    completed: mpsc::Receiver<()>,
    closed: bool,
}

impl NativeBroker {
    pub fn spawn(executable: &Path) -> io::Result<Self> {
        // Retain the actual bound listener: never reserve/drop/rebind a port.
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        let mut child = Command::new(executable)
            .env("CINCH_KAFKA_MOCK_HOST", address.ip().to_string())
            .env("CINCH_KAFKA_MOCK_PORT", address.port().to_string())
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn()?;
        let input = child.stdin.take().expect("piped native broker stdin");
        let output = child.stdout.take().expect("piped native broker stdout");
        let shared = Arc::new(Shared {
            stopping: AtomicBool::new(false), exchange: Mutex::new(Exchange { input, output }),
            child: Arc::new(Mutex::new(child)), sockets: Mutex::new(BTreeMap::new()),
            sockets_changed: Condvar::new(), gates: Mutex::new(Vec::new()), fatal: Mutex::new(None),
        });
        let (done, completed) = mpsc::channel();
        let state = Arc::clone(&shared);
        let accept = match thread::Builder::new().name("kafka-native-accept".into()).spawn(move || {
            let mut workers = Vec::new();
            let mut next_id = 0u64;
            while !state.stopping.load(Ordering::Acquire) {
                let stream = match listener.accept() {
                    Ok((stream, _)) => stream,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => { state.fail(error); break; }
                };
                if state.stopping.load(Ordering::Acquire) { break; }
                let id = next_id;
                next_id += 1;
                let tracked = match stream.try_clone() {
                    Ok(tracked) => tracked,
                    Err(error) => { state.fail(error); break; }
                };
                state.sockets.lock().unwrap_or_else(|poison| poison.into_inner()).insert(id, tracked);
                state.sockets_changed.notify_all();
                let worker_state = Arc::clone(&state);
                match thread::Builder::new().name(format!("kafka-native-client-{id}")).spawn(move || {
                    serve(stream, &worker_state);
                    worker_state.sockets.lock().unwrap_or_else(|poison| poison.into_inner()).remove(&id);
                    worker_state.sockets_changed.notify_all();
                }) {
                    Ok(worker) => workers.push(worker),
                    Err(error) => { state.fail(error); break; }
                }
            }
            state.close_sockets();
            for worker in workers {
                if worker.join().is_err() { state.fail(invalid("native TCP worker panicked")); }
            }
            let _ = done.send(());
        }) {
            Ok(accept) => accept,
            Err(error) => {
                let mut child = shared.child.lock().unwrap_or_else(|poison| poison.into_inner());
                let _ = child.kill();
                // Reap off-thread; a failed thread allocation must not leak the process.
                let child_state = Arc::clone(&shared.child);
                drop(child);
                let _ = thread::spawn(move || { let _ = child_state.lock().unwrap_or_else(|p| p.into_inner()).wait(); });
                return Err(error);
            }
        };
        Ok(Self { address, shared, accept: Some(accept), completed, closed: false })
    }

    pub fn address(&self) -> SocketAddr { self.address }

    /// The caller may add cwd/arguments/stdio and then spawn or output normally.
    pub fn command(&self, executable: &Path) -> Command {
        let mut command = Command::new(executable);
        command.env("CINCH_KAFKA_MOCK_HOST", self.address.ip().to_string())
            .env("CINCH_KAFKA_MOCK_PORT", self.address.port().to_string());
        command
    }

    /// Select an actual request by its fixed Kafka API-key header, without
    /// interpreting its body. The native exchange finishes before the gate
    /// waits, so foreground sockets can keep using the same authoritative Mock.
    pub fn stall_nth(&self, api_key: i16, occurrence: usize, prefix_bytes: usize) -> FrameGate {
        self.install_gate(api_key, occurrence, prefix_bytes, GatePhase::Response)
    }

    pub fn stall_request_nth(&self, api_key: i16, occurrence: usize) -> FrameGate {
        self.install_gate(api_key, occurrence, 0, GatePhase::Request)
    }

    fn install_gate(&self, api_key: i16, occurrence: usize, prefix_bytes: usize, phase: GatePhase) -> FrameGate {
        assert!(occurrence > 0);
        let (receipt, receipts) = mpsc::channel();
        let gate = Arc::new(Gate {
            api_key, prefix_bytes, phase, receipt, changed: Condvar::new(),
            state: Mutex::new(GateState { remaining: occurrence, claimed: false, released: false }),
        });
        self.shared.gates.lock().unwrap_or_else(|p| p.into_inner()).push(Arc::clone(&gate));
        FrameGate { gate, receipts }
    }

    pub fn wait_connections_closed(&self, timeout: Duration) -> io::Result<()> {
        let deadline = Instant::now() + timeout;
        let mut sockets = self.shared.sockets.lock().unwrap_or_else(|p| p.into_inner());
        while !sockets.is_empty() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(io::Error::new(io::ErrorKind::TimedOut, format!("{} native broker sockets remain open", sockets.len())));
            }
            sockets = self.shared.sockets_changed.wait_timeout(sockets, remaining)
                .unwrap_or_else(|p| p.into_inner()).0;
        }
        Ok(())
    }

    pub fn run(&self, executable: &Path, args: &[&str], timeout: Duration) -> io::Result<Output> {
        let mut command = self.command(executable);
        command.args(args);
        BoundedClient::spawn(command)?.wait(timeout)
    }

    /// Shutdown is idempotent and bounded, including pipes blocked in an
    /// exchange and clients idle midway through a TCP frame. No sleep polling.
    pub fn shutdown(&mut self) -> io::Result<()> {
        if self.closed { return Ok(()); }
        self.closed = true;
        let deadline = Instant::now() + SHUTDOWN_TIMEOUT;
        self.shared.stopping.store(true, Ordering::Release);
        self.shared.close_sockets();
        let child = Arc::clone(&self.shared.child);
        let (reaped_tx, reaped_rx) = mpsc::channel();
        thread::spawn(move || {
            let mut child = child.lock().unwrap_or_else(|poison| poison.into_inner());
            let _ = child.kill();
            let result = child.wait();
            let _ = reaped_tx.send(result);
        });
        // Wake blocking accept with a real connection, never a guessed delay.
        let _ = TcpStream::connect_timeout(&self.address, Duration::from_millis(250));
        let accepted = self.completed.recv_timeout(deadline.saturating_duration_since(Instant::now()));
        let reaped = reaped_rx.recv_timeout(deadline.saturating_duration_since(Instant::now()));
        if accepted.is_ok() {
            if let Some(accept) = self.accept.take() {
                accept.join().map_err(|_| invalid("native broker accept worker panicked"))?;
            }
        }
        accepted.map_err(|error| io::Error::new(io::ErrorKind::TimedOut, format!("native broker TCP teardown: {error}")))?;
        reaped.map_err(|error| io::Error::new(io::ErrorKind::TimedOut, format!("native broker process teardown: {error}")))??;
        if let Some(error) = self.shared.fatal.lock().unwrap_or_else(|poison| poison.into_inner()).take() {
            return Err(invalid(format!("native broker bridge failed: {error}")));
        }
        Ok(())
    }
}

impl Drop for NativeBroker {
    fn drop(&mut self) { let _ = self.shutdown(); }
}

fn serve(mut stream: TcpStream, shared: &Shared) {
    let _ = stream.set_nodelay(true);
    while !shared.stopping.load(Ordering::Acquire) {
        let mut prefix = [0; 4];
        if stream.read_exact(&mut prefix).is_err() { break; }
        let length = i32::from_be_bytes(prefix);
        if length < 0 || length as usize > MAX_FRAME { break; }
        let mut request = vec![0; 4 + length as usize];
        request[..4].copy_from_slice(&prefix);
        if stream.read_exact(&mut request[4..]).is_err() { break; }
        if let Some(gate) = claim_gate(shared, &request, GatePhase::Request) {
            if wait_gate(&mut stream, shared, &gate, 0).is_err() { break; }
            if shared.stopping.load(Ordering::Acquire) { break; }
        }
        // Exactly one complete opaque exchange holds the mutex, not the TCP
        // read or write. An idle foreground socket never blocks heartbeats.
        let response = {
            let mut exchange = shared.exchange.lock().unwrap_or_else(|poison| poison.into_inner());
            if shared.stopping.load(Ordering::Acquire) { break; }
            exchange.frame(&request)
        };
        match response {
            Ok(Some(response)) => {
                if deliver(&mut stream, shared, &request, &response).is_err() { break; }
            },
            Ok(None) => break,
            Err(error) => {
                if !shared.stopping.load(Ordering::Acquire) { shared.fail(error); }
                break;
            }
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}

fn claim_gate(shared: &Shared, request: &[u8], phase: GatePhase) -> Option<Arc<Gate>> {
    let api_key = request.get(4..6).map(|bytes| i16::from_be_bytes([bytes[0], bytes[1]]));
    shared.gates.lock().unwrap_or_else(|p| p.into_inner()).iter().find_map(|gate| {
        if gate.phase != phase || Some(gate.api_key) != api_key { return None; }
        let mut state = gate.state.lock().unwrap_or_else(|p| p.into_inner());
        if state.claimed || state.released { return None; }
        state.remaining -= 1;
        if state.remaining != 0 { return None; }
        state.claimed = true;
        Some(Arc::clone(gate))
    })
}

fn wait_gate(stream: &mut TcpStream, shared: &Shared, gate: &Gate, prefix: usize) -> io::Result<()> {
    gate.receipt.send(GateReceipt {
        api_key: gate.api_key, prefix_bytes: prefix, phase: gate.phase, peer: stream.try_clone()?,
    }).map_err(|_| invalid("frame gate receipt receiver closed"))?;
    let mut state = gate.state.lock().unwrap_or_else(|p| p.into_inner());
    while !state.released && !shared.stopping.load(Ordering::Acquire) {
        state = gate.changed.wait(state).unwrap_or_else(|p| p.into_inner());
    }
    Ok(())
}

fn deliver(stream: &mut TcpStream, shared: &Shared, request: &[u8], response: &[u8]) -> io::Result<()> {
    if let Some(gate) = claim_gate(shared, request, GatePhase::Response) {
        let prefix = gate.prefix_bytes.min(response.len());
        stream.write_all(&response[..prefix])?;
        wait_gate(stream, shared, &gate, prefix)?;
        if shared.stopping.load(Ordering::Acquire) { return Ok(()); }
        stream.write_all(&response[prefix..])
    } else {
        stream.write_all(response)
    }
}

/// A real native client process with bounded waits and line/input barriers.
/// A dedicated process group also contains any POSIX fixture helpers it starts.
pub struct BoundedClient {
    pid: i32,
    input: Option<ChildStdin>,
    lines: mpsc::Receiver<String>,
    exited: mpsc::Receiver<io::Result<std::process::ExitStatus>>,
    output: mpsc::Receiver<io::Result<Vec<u8>>>,
    finished: bool,
}

impl BoundedClient {
    pub fn spawn(mut command: Command) -> io::Result<Self> {
        command.process_group(0).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
        let mut child = command.spawn()?;
        let pid = child.id() as i32;
        let input = child.stdin.take();
        let stdout = child.stdout.take().expect("piped native client stdout");
        let (line_tx, lines) = mpsc::channel();
        let (output_tx, output) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut all = Vec::new();
            let result = loop {
                let mut line = Vec::new();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) => break Ok(all),
                    Ok(_) => {
                        let _ = line_tx.send(String::from_utf8_lossy(&line).trim_end().to_owned());
                        all.extend_from_slice(&line);
                    }
                    Err(error) => break Err(error),
                }
            };
            let _ = output_tx.send(result);
        });
        let (exit_tx, exited) = mpsc::channel();
        thread::spawn(move || { let _ = exit_tx.send(child.wait()); });
        Ok(Self { pid, input, lines, exited, output, finished: false })
    }

    pub fn expect_line(&self, expected: &str, timeout: Duration) -> io::Result<()> {
        let deadline = Instant::now() + timeout;
        let mut observed = Vec::new();
        loop {
            let line = self.lines.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|error| io::Error::new(
                    if matches!(error, mpsc::RecvTimeoutError::Disconnected) { io::ErrorKind::UnexpectedEof }
                    else { io::ErrorKind::TimedOut },
                    format!("waiting for {expected:?}: {error}; received {observed:?}"),
                ))?;
            if line == expected { return Ok(()); }
            observed.push(line);
        }
    }

    pub fn send(&mut self, bytes: &[u8]) -> io::Result<()> {
        let input = self.input.as_mut().ok_or_else(|| invalid("native client stdin is closed"))?;
        input.write_all(bytes)?;
        input.flush()
    }

    pub fn close_input(&mut self) {
        drop(self.input.take());
    }

    pub fn wait(&mut self, timeout: Duration) -> io::Result<Output> {
        let deadline = Instant::now() + timeout;
        let status = match self.exited.recv_timeout(timeout) {
            Ok(status) => status?,
            Err(error) => {
                // The owned process group is terminated only after the exit
                // receipt times out; no sleep guesses that a task has finished.
                unsafe { libc::kill(-self.pid, libc::SIGKILL); }
                let _ = self.exited.recv_timeout(SHUTDOWN_TIMEOUT);
                self.finished = true;
                let stdout = self.output.recv_timeout(SHUTDOWN_TIMEOUT);
                let detail = match &stdout {
                    Ok(Ok(bytes)) => String::from_utf8_lossy(bytes).into_owned(),
                    _ => format!("stdout teardown: {stdout:?}"),
                };
                return Err(io::Error::new(io::ErrorKind::TimedOut,
                    format!("native Kafka client process deadline: {error}; {detail}")));
            }
        };
        self.finished = true;
        self.input.take();
        let stdout = self.output.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|error| io::Error::new(io::ErrorKind::TimedOut, format!("native Kafka client stdout teardown: {error}")))??;
        Ok(Output { status, stdout, stderr: Vec::new() })
    }
}

impl Drop for BoundedClient {
    fn drop(&mut self) {
        if !self.finished {
            unsafe { libc::kill(-self.pid, libc::SIGKILL); }
            let _ = self.exited.recv_timeout(SHUTDOWN_TIMEOUT);
        }
    }
}
