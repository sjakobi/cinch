//! Real Stage 3 incremental and ownership regressions. Missing admitted artifacts fail the suite.
use cinch_bootstrap::{
    stage_targets::selected_stage_inputs,
    bootstrap::{self, BootstrapContext},
    json::{self, Json},
    sha256, sys,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::{mpsc, Mutex, MutexGuard},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const COMPILE_TIMEOUT: Duration = Duration::from_secs(120);
const RUN_TIMEOUT: Duration = Duration::from_secs(30);
static SERIAL: Mutex<()> = Mutex::new(());

struct Stage {
    compiler: PathBuf,
    interfaces: PathBuf,
    objects: PathBuf,
    runtime: PathBuf,
    hashes: BTreeMap<PathBuf, String>,
    _snapshot: sys::TempDir,
    _serial: MutexGuard<'static, ()>,
}

impl Stage {
    fn admitted() -> Self {
        let serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
        let context = BootstrapContext::from_env();
        let directory = context.build.join("stage3");
        let original_compiler = directory.join("cinch");
        let receipt_path = directory.join("stage.json");
        let receipt_bytes = fs::read(&receipt_path).expect("Stage 3 build receipt is required");
        let receipt = json::parse(std::str::from_utf8(&receipt_bytes).unwrap()).unwrap();
        let inputs = receipt.get("inputs").expect("Stage 3 receipt inputs");
        let (manifest_bytes, configuration_bytes, library, original_runtime) =
            selected_stage_inputs(&context, 3, &directory, &original_compiler)
                .unwrap_or_else(|error| panic!("real receipt-validated Stage 3 artifacts are required: {error}"));
        assert_eq!(sha256::digest(&manifest_bytes), inputs.get_str("interface_set_sha256").unwrap());
        assert_eq!(sha256::digest(&configuration_bytes), inputs.get_str("object_configuration_sha256").unwrap());
        let mut configuration = json::parse(std::str::from_utf8(&configuration_bytes).unwrap()).unwrap();
        let metadata = PathBuf::from(configuration.get_str("metadata").unwrap());
        let mut hashes = BTreeMap::from([
            (receipt_path, sha256::digest(&receipt_bytes)),
            (original_compiler.clone(), receipt.get_str("executable_sha256").unwrap().to_owned()),
            (directory.join("base.cpk"), inputs.get_str("interface_set_sha256").unwrap().to_owned()),
            (directory.join("base-objects.json"), inputs.get_str("object_configuration_sha256").unwrap().to_owned()),
            (library.clone(), configuration.get_str("object_sha256").unwrap().to_owned()),
            (metadata.clone(), configuration.get_str("metadata_sha256").unwrap().to_owned()),
            (original_runtime.clone(), inputs.get_str("runtime_archive_sha256").unwrap().to_owned()),
        ]);
        // Private copies prevent a concurrent ladder rebuild from changing a test's inputs.
        let snapshot = sys::TempDir::new("cinch-incremental-stage3-").unwrap();
        let compiler = snapshot.path().join("cinch");
        let interfaces = snapshot.path().join("base.cpk");
        let objects = snapshot.path().join("base-objects.json");
        let object = snapshot.path().join("library.o");
        let provider = snapshot.path().join("provider.cpk");
        let runtime = snapshot.path().join("libcinchruntime.a");
        for (source, destination) in [
            (&original_compiler, &compiler), (&library, &object),
            (&metadata, &provider), (&original_runtime, &runtime),
        ] {
            sys::copy_preserving_meta(source, destination).unwrap();
            let expected = hashes.get(source).unwrap().clone();
            assert_eq!(sha256::file_hash(destination).unwrap(), expected, "artifact changed while freezing {}", source.display());
            hashes.insert(destination.clone(), expected);
        }
        fs::write(&interfaces, &manifest_bytes).unwrap();
        hashes.insert(interfaces.clone(), sha256::digest(&manifest_bytes));
        cinch_tooling::set(&mut configuration, "object", Json::Str(display(&object)));
        cinch_tooling::set(&mut configuration, "metadata", Json::Str(display(&provider)));
        cinch_tooling::write(&objects, &configuration).unwrap();
        hashes.insert(objects.clone(), sha256::file_hash(&objects).unwrap());
        let stage = Self { compiler, interfaces, objects, runtime, hashes, _snapshot: snapshot, _serial: serial };
        stage.unchanged();
        stage
    }

    fn command(&self, arguments: &[String], directory: &Path) -> Command {
        let mut command = Command::new(&self.compiler);
        command.args(arguments).current_dir(directory);
        command.env_clear().envs(bootstrap::environment().unwrap());
        command
    }

    fn provider(&self) -> Vec<String> {
        vec![
            "--interfaces".into(), display(&self.interfaces),
            "--objects".into(), display(&self.objects),
        ]
    }

    fn run(&self, arguments: &[String], directory: &Path) -> Output {
        Process::spawn(self.command(arguments, directory)).wait(COMPILE_TIMEOUT)
    }

    /// A cold build with the strategy of the session it is compared with.
    fn emit(&self, strategy: &str, source: &Path, output: &Path, directory: &Path) {
        let mut arguments = vec![strategy.into(), "--emit-ir-only".into()];
        arguments.extend(self.provider());
        arguments.extend([display(source), display(output)]);
        let result = self.run(&arguments, directory);
        result.expect_code(0, "cold IR emission");
    }

    fn unchanged(&self) {
        for (path, expected) in &self.hashes {
            assert_eq!(
                sha256::file_hash(path).unwrap(), *expected,
                "admitted Stage 3 artifact changed during the test: {}", path.display(),
            );
        }
    }
}

fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn sample(body: &str, signature: &str, second_body: &str, comment: &str) -> String {
    include_str!("fixtures/parallel-incremental-sample.cinch.in")
        .replace("@f1_body@", body)
        .replace("@f2_sig@", signature)
        .replace("@f2_body@", second_body)
        .replace("@comment@", comment)
}

fn original() -> String {
    sample("x + 1", "Int -> Int", "x * 2", "-- v1")
}

fn edited_body() -> String {
    sample("x + 99", "Int -> Int", "x * 2", "-- v1")
}

struct Output {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Output {
    fn expect_code(&self, expected: i32, operation: &str) {
        assert_eq!(
            self.status.code(), Some(expected),
            "{operation}: expected exit {expected}, got {}\nstdout:\n{}\nstderr:\n{}",
            self.status, String::from_utf8_lossy(&self.stdout), String::from_utf8_lossy(&self.stderr),
        );
    }
}

/// Read pipe completions instead of guessing when a persistent compiler is ready.
/// Every process has a separate process group so timeouts also terminate its clang/run children.
struct Process {
    child: Child,
    input: Option<ChildStdin>,
    lines: mpsc::Receiver<Result<Vec<u8>, String>>,
    stdout_reader: Option<JoinHandle<()>>,
    stderr_reader: Option<JoinHandle<Vec<u8>>>,
    transcript: Vec<u8>,
    finished: bool,
}

impl Process {
    fn spawn(mut command: Command) -> Self {
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        command.process_group(0);
        let mut child = command.spawn().unwrap_or_else(|error| panic!("spawn {command:?}: {error}"));
        let input = child.stdin.take();
        let stdout = child.stdout.take().unwrap();
        let mut stderr = child.stderr.take().unwrap();
        let (sender, lines) = mpsc::channel();
        let stdout_reader = thread::spawn(move || {
            let mut stream = BufReader::new(stdout);
            loop {
                let mut line = Vec::new();
                match stream.read_until(b'\n', &mut line) {
                    Ok(0) => break,
                    Ok(_) => if sender.send(Ok(line)).is_err() { break; },
                    Err(error) => { let _ = sender.send(Err(error.to_string())); break; }
                }
            }
        });
        let stderr_reader = thread::spawn(move || {
            let mut output = Vec::new();
            stderr.read_to_end(&mut output).expect("read child stderr");
            output
        });
        Self {
            child, input, lines,
            stdout_reader: Some(stdout_reader), stderr_reader: Some(stderr_reader),
            transcript: Vec::new(), finished: false,
        }
    }

    fn send(&mut self, command: &str) {
        let input = self.input.as_mut().expect("child stdin is open");
        input.write_all(command.as_bytes()).expect("write compiler command");
        input.flush().expect("flush compiler command");
    }

    fn line(&mut self) -> String {
        let line = self.lines.recv_timeout(COMPILE_TIMEOUT)
            .unwrap_or_else(|error| panic!("compiler protocol stalled or closed: {error}; transcript:\n{}", String::from_utf8_lossy(&self.transcript)))
            .expect("read compiler protocol line");
        self.transcript.extend_from_slice(&line);
        String::from_utf8(line).expect("compiler protocol is UTF-8")
    }

    fn event(&mut self) -> Json {
        let line = self.line();
        json::parse(line.trim_end()).unwrap_or_else(|error| panic!("invalid compiler event {line:?}: {error}"))
    }

    fn request(&mut self, command: &str) -> Json {
        self.send(command);
        self.event()
    }

    fn rebuild(&mut self) -> (Json, Json) {
        self.send("rebuild\n");
        (self.event(), self.event())
    }

    fn wait(mut self, timeout: Duration) -> Output {
        self.input.take();
        let deadline = Instant::now() + timeout;
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("poll child completion") {
                break status;
            }
            if Instant::now() >= deadline {
                self.terminate();
                panic!("child exceeded {timeout:?}; stdout:\n{}", String::from_utf8_lossy(&self.transcript));
            }
            // Bounded polling observes actual process completion; protocol readiness uses the channel.
            thread::sleep(Duration::from_millis(5));
        };
        self.finished = true;
        self.stdout_reader.take().unwrap().join().expect("stdout reader completed");
        for line in self.lines.try_iter() {
            self.transcript.extend(line.expect("read child stdout"));
        }
        let stderr = self.stderr_reader.take().unwrap().join().expect("stderr reader completed");
        Output { status, stdout: std::mem::take(&mut self.transcript), stderr }
    }

    fn terminate(&mut self) {
        if !self.finished {
            unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
            unsafe { kill(-(self.child.id() as i32), 9); }
            let _ = self.child.wait();
            self.finished = true;
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.terminate();
        if let Some(reader) = self.stdout_reader.take() { let _ = reader.join(); }
        if let Some(reader) = self.stderr_reader.take() { let _ = reader.join(); }
    }
}

fn string(event: &Json, key: &str, expected: &str) {
    assert_eq!(event.get_str(key), Some(expected), "event {event:?}");
}

fn integer(event: &Json, key: &str, expected: i64) {
    assert_eq!(event.get_i64(key), Some(expected), "event {event:?}");
}

fn at_least(event: &Json, key: &str, expected: i64) {
    assert!(event.get_i64(key).is_some_and(|actual| actual >= expected), "{key} must be at least {expected}: {event:?}");
}

#[test]
fn object_worker_authenticates_shared_package_and_matches_separate_inputs() {
    let stage = Stage::admitted();
    let temp = sys::TempDir::new("cinch-worker-package-").unwrap();
    let root = temp.path();
    let source = root.join("Main.cinch");
    fs::write(&source, original()).unwrap();
    let mut config = json::parse(&fs::read_to_string(&stage.objects).unwrap()).unwrap();
    let package = PathBuf::from(config.get_str("metadata").unwrap());
    let separate = root.join("separate.cpk");
    fs::copy(&package, &separate).unwrap();

    let args = |interfaces: &Path, objects: &Path| {
        vec![
            "--serve-object".into(),
            "--interfaces".into(),
            display(interfaces),
            "--objects".into(),
            display(objects),
        ]
    };
    let compile = |interfaces: &Path, name: &str| {
        let ir = root.join(name);
        let mut worker = Process::spawn(stage.command(&args(interfaces, &stage.objects), root));
        assert_eq!(worker.line().trim(), "ready");
        let request = json::obj([
            ("name", Json::Str("Main".into())),
            ("source", Json::Str(display(&source))),
            ("ir", Json::Str(display(&ir))),
            ("client", Json::Str("ir".into())),
            ("layers", Json::Array(vec![])),
        ]);
        integer(&worker.request(&(request.to_canonical() + "\n")), "status", 0);
        worker.send("quit\n");
        worker.wait(COMPILE_TIMEOUT).expect_code(0, "object worker");
        sha256::file_hash(&ir).unwrap()
    };
    assert_eq!(compile(&package, "shared.ll"), compile(&separate, "split.ll"));

    let invalid = root.join("invalid.json");
    cinch_tooling::set(&mut config, "metadata_sha256", Json::Str("0".repeat(64)));
    cinch_tooling::write(&invalid, &config).unwrap();
    let refused = stage.run(&args(&package, &invalid), root);
    refused.expect_code(7, "incorrect package digest");
    assert_eq!(
        String::from_utf8_lossy(&refused.stdout).trim(),
        "error: bootstrap.object: runtime object artifact digest mismatch"
    );
    stage.unchanged();
}

#[test]
fn parallel_worker_counts_produce_byte_identical_ir() {
    let stage = Stage::admitted();
    let temp = sys::TempDir::new("cinch-worker-ir-").unwrap();
    let root = temp.path();
    let source = root.join("Main.cinch");
    fs::write(&source, original()).unwrap();
    let mut digests = BTreeMap::new();
    for (workers, strategy) in [(1, "--throughput"), (2, "--throughput"), (4, "--throughput"), (1, "--latency"), (2, "--latency"), (2, "--compile-profile")] {
        let output = root.join(format!("out_{workers}_{}.ll", strategy.trim_start_matches('-')));
        let mut arguments = vec!["-j".into(), workers.to_string(), strategy.into()];
        if strategy == "--compile-profile" { arguments.push("latency".into()); }
        arguments.push("--emit-ir-only".into());
        arguments.extend(stage.provider());
        arguments.extend([display(&source), display(&output)]);
        let result = stage.run(&arguments, root);
        result.expect_code(0, &format!("worker count {workers}, strategy {strategy}"));
        digests.insert((workers, strategy), sha256::file_hash(&output).unwrap());
    }
    // Throughput lowering may borrow and specialize between the definitions of
    // a module and latency lowering may not, so each strategy has its own IR.
    // Neither the worker count nor the spelling of the strategy changes it.
    for throughput in [true, false] {
        let same: BTreeSet<_> = digests.iter()
            .filter(|((_, strategy), _)| (*strategy == "--throughput") == throughput)
            .map(|(_, digest)| digest)
            .collect();
        assert_eq!(same.len(), 1, "parallel/profile settings changed IR: {digests:?}");
    }
    stage.unchanged();
}

#[test]
fn invalid_parallel_and_profile_flags_are_rejected() {
    let stage = Stage::admitted();
    let temp = sys::TempDir::new("cinch-invalid-workers-").unwrap();
    let root = temp.path();
    let source = root.join("Main.cinch");
    let output = root.join("out.ll");
    fs::write(&source, original()).unwrap();
    for invalid in [vec!["-j", "0"], vec!["-j", "abc"], vec!["--compile-profile", "unknown"], vec!["--latency", "--throughput"]] {
        let mut arguments: Vec<String> = invalid.iter().map(|s| (*s).into()).collect();
        arguments.push("--emit-ir-only".into());
        arguments.extend(stage.provider());
        arguments.extend([display(&source), display(&output)]);
        let result = stage.run(&arguments, root);
        result.expect_code(1, &format!("invalid compiler options {invalid:?}"));
    }
    stage.unchanged();
}

#[test]
fn serve_stream_and_serve_ir_match_cold_ir_and_native_results() {
    let stage = Stage::admitted();
    let temp = sys::TempDir::new("cinch-incremental-stream-").unwrap();
    let root = temp.path();
    let source = root.join("Main.cinch");
    let ir = root.join("stream.ll");
    fs::write(&source, original()).unwrap();
    let mut arguments = vec!["--serve-stream".into(), "-j".into(), "2".into()];
    arguments.extend(stage.provider());
    arguments.extend([display(&source), display(&ir)]);
    let mut stream = Process::spawn(stage.command(&arguments, root));
    let ready = stream.event();
    string(&ready, "event", "ready");
    string(&ready, "strategy", "latency");
    integer(&ready, "workers", 2);

    let (plan, done) = stream.rebuild();
    string(&plan, "event", "plan");
    string(&plan, "kind", "full");
    string(&done, "event", "done");
    integer(&done, "status", 0);
    string(&done, "kind", "full");
    at_least(&done, "emitted_units", 1);
    let cold_ir = fs::read(&ir).unwrap();

    fs::write(&source, sample("x + 1", "Int -> Int", "x * 2", "-- v2 comment only")).unwrap();
    let (plan, done) = stream.rebuild();
    string(&plan, "kind", "noop");
    integer(&plan, "dirty", 0);
    string(&done, "kind", "noop");
    integer(&done, "rechecked", 0);
    integer(&done, "emitted_units", 0);
    assert_eq!(fs::read(&ir).unwrap(), cold_ir, "comment-only rebuild changed IR");

    fs::write(&source, edited_body()).unwrap();
    let (plan, done) = stream.rebuild();
    string(&plan, "kind", "body-only");
    integer(&plan, "dirty", 8);
    integer(&plan, "reused", 0);
    integer(&done, "status", 0);
    string(&done, "kind", "body-only");
    integer(&done, "rechecked", 8);
    integer(&done, "reused_bodies", 0);
    at_least(&done, "reused_units", 1);
    let incremental_ir = fs::read(&ir).unwrap();
    let fresh = root.join("fresh_body_edit.ll");
    stage.emit("--latency", &source, &fresh, root);
    let fresh_ir = fs::read(&fresh).unwrap();
    assert_eq!(incremental_ir, fresh_ir, "body-only incremental IR differs from cold emission");

    let changed_signature = sample("x + 99", "Int -> Int -> Int", "x * 2", "-- v1")
        .replace("  ha2 x = x * 2", "  ha2 x y = x * 2 + y")
        .replace("ha2 x +", "ha2 x 0 +");
    fs::write(&source, changed_signature).unwrap();
    let (plan, done) = stream.rebuild();
    string(&plan, "kind", "full");
    integer(&done, "status", 0);
    fs::write(&source, edited_body()).unwrap();
    let (_, done) = stream.rebuild();
    integer(&done, "status", 0);
    assert_eq!(fs::read(&ir).unwrap(), fresh_ir);

    let stats = stream.request("mode throughput\n");
    string(&stats, "event", "stats");
    string(&stats, "strategy", "throughput");
    integer(&stream.request("workers 1\n"), "workers", 1);
    let stats = stream.request("invalidate\n");
    integer(&stats, "cached_bodies", 0);
    integer(&stats, "cached_units", 0);

    fs::write(&source, sample("x + True", "Int -> Int", "x * 2", "-- v1")).unwrap();
    let (plan, error) = stream.rebuild();
    string(&plan, "event", "plan");
    string(&error, "event", "error");
    integer(&error, "status", 4);
    fs::write(&source, edited_body()).unwrap();
    let (plan, done) = stream.rebuild();
    string(&plan, "kind", "full");
    integer(&done, "status", 0);
    let fresh_throughput = root.join("fresh_throughput.ll");
    stage.emit("--throughput", &source, &fresh_throughput, root);
    assert!(fs::read(&ir).unwrap() == fs::read(&fresh_throughput).unwrap(), "throughput session IR differs from cold emission");
    stream.send("quit\n");
    stream.wait(RUN_TIMEOUT).expect_code(0, "serve-stream shutdown");

    let serve_ir = root.join("serve.ll");
    fs::write(&source, original()).unwrap();
    let mut arguments = vec!["--serve-ir".into(), "-j".into(), "2".into()];
    arguments.extend(stage.provider());
    arguments.extend([display(&source), display(&serve_ir)]);
    let mut server = Process::spawn(stage.command(&arguments, root));
    assert_eq!(server.line(), "ready\n");
    server.send("\n");
    assert_eq!(server.line(), "0\n");
    fs::write(&source, edited_body()).unwrap();
    server.send("\n");
    assert_eq!(server.line(), "0\n");
    // `--serve-ir` defaults to throughput; only `--serve-stream` picks latency.
    assert!(fs::read(&serve_ir).unwrap() == fs::read(&fresh_throughput).unwrap(), "serve-ir output differs from cold emission");
    server.wait(RUN_TIMEOUT).expect_code(0, "serve-ir EOF shutdown");

    let clang = clang();
    for (tag, flag) in [("lat", "--latency"), ("tp", "--throughput")] {
        let prefix = root.join(format!("native_{tag}"));
        let mut arguments = vec![flag.into(), "-j".into(), "2".into()];
        arguments.extend(stage.provider());
        arguments.extend(["run".into(), "--clang".into(), clang.clone(), display(&stage.runtime), display(&prefix), display(&source)]);
        let result = stage.run(&arguments, root);
        // ha1 4 = 103; ha2 4 = 8; ha3 4 = 7; hb1/2/3 4 = 14/24/34.
        result.expect_code(190, &format!("native {flag} result"));
    }
    stage.unchanged();
}

fn clang() -> String {
    std::env::var("CINCH_CLANG").ok().filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            ["clang-20", "clang-19", "clang"].into_iter()
                .find_map(sys::which)
                .map(|p| display(&p))
                .expect("clang is required for real native ownership checks")
        })
}

fn ownership(concurrent: bool) {
    let stage = Stage::admitted();
    let temp = sys::TempDir::new("cinch-incremental-ownership-").unwrap();
    let root = temp.path();
    let source = root.join("Main.cinch");
    fs::write(&source, if concurrent {
        include_str!("fixtures/parallel-incremental-par-both.cinch")
    } else {
        include_str!("fixtures/parallel-incremental-ownership.cinch")
    }).unwrap();
    let configuration = cinch_tooling::read(&stage.objects).expect("read admitted object configuration");
    let base_object = configuration.get_str("object").expect("admitted base object path");
    for rc_debug in [false, true] {
        let tag = if rc_debug { "debug" } else { "optimized" };
        let ir = root.join(format!("{tag}.ll"));
        let executable = root.join(tag);
        let mut arguments = vec!["--emit-ir".into()];
        if rc_debug { arguments.push("--rc-debug".into()); }
        arguments.extend(stage.provider());
        arguments.extend([display(&source), display(&ir)]);
        stage.run(&arguments, root).expect_code(0, &format!("ownership emission ({tag}, concurrent={concurrent})"));
        let emitted = fs::read_to_string(&ir).unwrap();
        if concurrent {
            assert!(emitted.contains("load atomic i64"), "concurrent ownership lost atomic reference-count loads");
        } else {
            for marker in ["#b\"(", "resetuniq", "reusehit"] {
                assert!(emitted.contains(marker), "single-threaded ownership IR lost {marker:?}");
            }
            // Reversible Biased Perceus unconditionally emits `load atomic i64 ... monotonic`
            // (a plain mov/ldr on x86-64/ARM64) plus cold `%mt:` / `-1 -> +1` demotion in
            // generic RC helpers rather than relying on compile-time concurrency whitelists,
            // while single-threaded code never invokes `cinch_mark_mt`.
            assert!(!emitted.contains("call void @cinch_mark_mt("), "single-threaded ownership must not mark blocks multi-threaded");
            if !rc_debug {
                assert!(
                    emitted.contains("load atomic i64, ptr") && emitted.contains("monotonic"),
                    "generic RC helpers must emit monotonic header loads without concurrency whitelists"
                );
            }
        }
        let mut link = Command::new(clang());
        link.current_dir(root).args([if rc_debug { "-O0" } else { "-O2" }]);
        link.arg(&ir).arg(base_object).arg(&stage.runtime).arg("-o").arg(&executable);
        if sys::host_system() == "Linux" { link.args(["-ldl", "-lpthread", "-lm"]); }
        Process::spawn(link).wait(COMPILE_TIMEOUT).expect_code(0, "ownership native link");
        let mut run = Command::new(&executable);
        run.current_dir(root).envs(bootstrap::environment().unwrap());
        run.env("CINCH_LEAK_CHECK", "1").env("CINCH_ALLOC_STATS", "1");
        if rc_debug { run.env("CINCH_RC_DEBUG", "1"); } else { run.env_remove("CINCH_RC_DEBUG"); }
        let result = Process::spawn(run).wait(RUN_TIMEOUT);
        result.expect_code(0, &format!("ownership native execution ({tag}, concurrent={concurrent})"));
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(stderr.contains("live=0 immortal=0 leaked=0"), "ownership execution must report zero retained owners: {stderr}");
        let statistics = stderr.lines().find_map(|line| line.strip_prefix("cinch-alloc:"))
            .expect("ownership execution must report actual allocation statistics");
        let mut counters = 0;
        for field in statistics.split_whitespace() {
            let Some((name, value)) = field.split_once('=') else { continue; };
            let bit = match name { "blocks" => 1, "bytes" => 2, "live" => 4, _ => continue };
            let value: u64 = value.parse().expect("allocation counters must be unsigned integers");
            if name == "live" { assert_eq!(value, 0, "allocation statistics retain live blocks"); }
            counters |= bit;
        }
        assert_eq!(counters, 7, "allocation report is missing blocks, bytes or live counters");
    }
    stage.unchanged();
}

#[test]
fn ownership_analyses_single_threaded_and_rc_debug() {
    ownership(false);
}

#[test]
fn ownership_analyses_concurrent_par_both() {
    ownership(true);
}

fn check_projection_chain(ir: &str, projection: Option<(usize, i64)>) {
    let worker = |name: &str| {
        let prefix = format!("@\"cinch.typed.m.Main.{name}");
        ir.split("\ndefine ").skip(1)
            .find(|unit| unit.lines().next().unwrap().contains(&prefix))
            .and_then(|body| body.split_once("\n}"))
            .unwrap_or_else(|| panic!("missing {prefix}")).0
    };
    let outer = worker("outer");
    let barrier = worker("barrier");
    let (entry, arms) = barrier.split_once("br i1").expect(barrier);
    assert!(!entry.contains("load i64"), "premature projection in {barrier}");
    let Some((slot, value)) = projection else {
        for name in ["score", "bridge", "lifted", "barrier"] {
            assert!(!ir.contains(&format!(".Main.{name}#ww")), "stale {name} worker");
        }
        assert!(outer.contains(".Main.lifted") && arms.contains(".Main.lifted"), "{outer}\n{barrier}");
        assert!(worker("lifted").contains(".Main.bridge"));
        assert!(worker("bridge").contains(".Main.score"));
        return;
    };

    // The projected wrapper must forward the same two scalars, without
    // unpacking a box or allocating a replacement at either call site.
    let lifted = worker("lifted#ww");
    assert!(lifted.contains(".Main.bridge#ww\"(i64 %arg0, i64 %arg1)"), "{lifted}");
    let bridge = worker("bridge#ww");
    assert!(bridge.contains(".Main.score#ww\"(i64 %arg0, i64 %arg1)"), "{bridge}");
    for unit in [bridge, lifted, outer] {
        assert!(!unit.contains("load i64") && !unit.contains("@cinch.typed.alloc"), "{unit}");
    }
    assert!(outer.contains(&format!(".Main.lifted#ww\"(i64 %arg0, i64 {value})")), "{outer}");

    // The other caller receives a live box. Project its current slots only
    // in the true arm, even if the cached worker signature hasn't changed.
    let (loads, _) = arms.split_once(".Main.lifted#ww\"(").expect(barrier);
    assert_eq!(loads.matches("load i64").count(), 2, "{barrier}");
    assert!(loads.lines().any(|line| {
        line.contains("getelementptr") && line.ends_with(&format!(", i64 {slot}"))
    }), "wrong slot in {barrier}");
}

/// CT-206: the selected fields are part of the caller's code, even when the
/// promoted callee keeps the same name, scalar arity and operation.
#[test]
fn resident_projection_tracks_changed_slots_and_worker_removal() {
    let stage = Stage::admitted();
    let temp = sys::TempDir::new("cinch-incremental-projection-").unwrap();
    let root = temp.path();
    let source = root.join("Main.cinch");
    let ir = root.join("stream.ll");
    let cold = root.join("cold.ll");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/tests/cinch/parallel_incremental");
    let initial = fs::read_to_string(fixtures.join("projection.cinch")).unwrap();
    let original = initial.lines().find(|line| line.starts_with("score ")).unwrap();
    let edits = fs::read_to_string(fixtures.join("edits.cinch")).unwrap();
    let mut edits = edits.lines();
    let changed = edits.next().unwrap();
    let all_fields = edits.next().unwrap();
    fs::write(&source, &initial).unwrap();

    // The latency profile uses local lowering, where caller and callee
    // must keep the original ABI. Throughput enables module-wide lowering.
    stage.emit("--latency", &source, &cold, root);
    check_projection_chain(&fs::read_to_string(&cold).unwrap(), None);
    let mut arguments = vec!["--throughput".into(), "--serve-stream".into(), "-j".into(), "2".into()];
    arguments.extend(stage.provider());
    arguments.extend([display(&source), display(&ir)]);
    let mut stream = Process::spawn(stage.command(&arguments, root));
    let ready = stream.event();
    string(&ready, "event", "ready");
    string(&ready, "lowering_scope", "module");

    let config = cinch_tooling::read(&stage.objects).unwrap();
    let base = config.get_str("object").unwrap();
    let exe = root.join("program");
    let mut first = String::new();
    for (revision, replacement, projection, exit) in [
        (1, original, Some((3, 31)), 0),
        (2, changed, Some((2, 19)), 1),
        (3, all_fields, None, 2),
        (4, original, Some((3, 31)), 0),
    ] {
        fs::write(&source, initial.replacen(original, replacement, 1)).unwrap();
        let (plan, done) = stream.rebuild();
        string(&plan, "kind", if revision == 1 { "full" } else { "body-only" });
        integer(&done, "status", 0);
        if revision == 2 {
            // Moving one slot keeps the ownership plan stable. Removing
            // the worker later may legitimately invalidate the whole plan.
            at_least(&done, "reused_units", 1);
            at_least(&done, "emitted_units", 1);
        }
        let emitted = fs::read_to_string(&ir).unwrap();
        check_projection_chain(&emitted, projection);
        if revision == 4 {
            assert!(emitted == first, "restoring the body changed the IR");
            continue;
        }
        stage.emit("--throughput", &source, &cold, root);
        assert!(emitted == fs::read_to_string(&cold).unwrap(), "stale IR at revision {revision}");
        if revision == 1 {
            first = emitted;
        }
        let mut link = Command::new(clang());
        link.current_dir(root).arg("-O0").arg(&ir).arg(base).arg(&stage.runtime).arg("-o").arg(&exe);
        if sys::host_system() == "Linux" { link.args(["-ldl", "-lpthread", "-lm"]); }
        Process::spawn(link).wait(COMPILE_TIMEOUT).expect_code(0, "link resident IR");
        let mut run = Command::new(&exe);
        run.current_dir(root).env("CINCH_LEAK_CHECK", "1").env("CINCH_RC_DEBUG", "1");
        let result = Process::spawn(run).wait(RUN_TIMEOUT);
        result.expect_code(exit, "run resident IR");
        assert!(String::from_utf8_lossy(&result.stderr).contains("leaked=0"));
    }
    stream.wait(RUN_TIMEOUT).expect_code(0, "serve-stream shutdown");
    stage.unchanged();
}

fn check_shared_family_worker(ir: &str) {
    let definitions = || ir.split("\ndefine ").skip(1).map(|unit| unit.split_once("\n}").unwrap().0);
    let prefix = "@\"cinch.typed.m.Main.pass";
    let mut workers = definitions().filter_map(|unit| {
        let header = unit.lines().next().unwrap();
        let (_, suffix) = header.split_once(prefix)?;
        Some(format!("{prefix}{}\"(", suffix.split_once('"').unwrap().0))
    });
    let target = workers.next().expect("missing family worker");
    assert!(workers.next().is_none(), "multiple workers for the same family layout");
    for name in ["first", "second"] {
        let caller = format!("@\"cinch.typed.m.Main.{name}\"(");
        let body = definitions().find(|unit| unit.lines().next().unwrap().contains(&caller)).expect(&caller);
        assert!(body.contains(&format!("call i64 {target}")), "expected call to {target} in {body}");
    }
}

/// CT-207/208: removing the first use of one family tag can change the
/// shared symbol referenced from a caller whose own source never changed.
#[test]
fn resident_family_sharing_retargets_unchanged_caller() {
    let stage = Stage::admitted();
    let temp = sys::TempDir::new("cinch-incremental-family-").unwrap();
    let root = temp.path();
    let source = root.join("Main.cinch");
    let ir = root.join("stream.ll");
    let cold = root.join("cold.ll");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../seed/tests/cinch/parallel_incremental/family.cinch");
    let initial = fs::read_to_string(fixture).unwrap();
    let edited = initial.replacen("@Amber", "@Blue", 1);
    assert_ne!(initial, edited);
    fs::write(&source, &initial).unwrap();

    let mut arguments = vec!["--throughput".into(), "--serve-stream".into(), "-j".into(), "2".into()];
    arguments.extend(stage.provider());
    arguments.extend([display(&source), display(&ir)]);
    let mut stream = Process::spawn(stage.command(&arguments, root));
    let ready = stream.event();
    string(&ready, "event", "ready");
    string(&ready, "lowering_scope", "module");

    let mut original_ir = String::new();
    for (revision, text) in [(1, &initial), (2, &edited), (3, &initial)] {
        fs::write(&source, text).unwrap();
        let (plan, done) = stream.rebuild();
        string(&plan, "kind", if revision == 1 { "full" } else { "body-only" });
        integer(&done, "status", 0);
        if revision != 1 {
            // The two callers, their shared worker and main must be
            // reconsidered. The independent worker must stay reusable.
            at_least(&done, "reused_units", 1);
            at_least(&done, "emitted_units", 1);
        }
        let emitted = fs::read_to_string(&ir).unwrap();
        check_shared_family_worker(&emitted);
        if revision == 3 {
            assert!(emitted == original_ir, "restoring the first tag changed the IR");
        } else {
            stage.emit("--throughput", &source, &cold, root);
            assert!(emitted == fs::read_to_string(&cold).unwrap(), "stale IR at revision {revision}");
            if revision == 1 {
                original_ir = emitted;
            }
        }
    }
    stream.wait(RUN_TIMEOUT).expect_code(0, "serve-stream shutdown");
    stage.unchanged();
}
