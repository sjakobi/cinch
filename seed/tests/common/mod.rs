#![allow(dead_code)]

//! The harness the bootstrap ladder's tests share: the project a rung is
//! exercised in.
//!
//! The parsing toolkit (`text/lex`, `text/scan`, `text/parse`, `text/json`,
//! `text/builder`) is part of the base library (`packages/stdlib/package.toml`),
//! so a project never ships copies of it: a copy beside the entry would be a
//! project module named like a base module, and its own imports (`text/lex`
//! imports `text/lex/token`) would have to be found in the project too. The
//! compiler modules a rung exercises (`cinch/*`) are not base modules; the
//! project supplies their transitive imports from `compiler/`.

use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{driver, DriverOptions, Mode};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub mod cinch_corpus;
pub mod cpk;
pub mod external_frontend;
pub mod source_frontend;
pub mod stage3_cli;
pub mod kafka_broker;
mod release_seed;

/// CLI-only tests must invoke the selected compiler too. Resolve the path
/// before changing the child process's working directory to its fixture.
pub fn compiler_executable() -> PathBuf {
    if let Some(path) = release_seed::configured().expect("release seed selection") {
        return path;
    }
    if let Some(frontend) = external_frontend::configured().expect("test compiler selection") {
        return frontend.compiler.canonicalize().expect("selected compiler executable");
    }
    option_env!("CARGO_BIN_EXE_cinch")
        .map(PathBuf::from)
        .expect("CARGO_BIN_EXE_cinch not set; set CINCH_TEST_COMPILER or run via Cargo test")
}

/// Read the ABI recorded by the selected test frontend.
pub fn object_metadata(path: &Path) -> String {
    inspect_package(&path.with_extension("cpk"), "metadata", None)
}

/// Some native compiler fixtures mutate individual contracts or metadata rows.
/// Project the packed object into editable files for those tests only.
pub fn editable_object_fixture(path: &Path, contracts: &Path) -> String {
    inspect_package(&path.with_extension("cpk"), "editable", Some(contracts.as_os_str()))
}

pub fn interface_package_contract(path: &Path, module: &str) -> String {
    inspect_package(path, "module", Some(std::ffi::OsStr::new(module)))
}

fn inspect_package(path: &Path, projection: &str, argument: Option<&std::ffi::OsStr>) -> String {
    let bytes = std::fs::read(path)
        .unwrap_or_else(|e| panic!("read packed object {}: {e}", path.display()));
    let package = cpk::PackedInterfaces::open(&bytes)
        .unwrap_or_else(|e| panic!("open packed object {}: {e}", path.display()));
    let document = match projection {
        "module" => {
            let wanted = argument
                .expect("module name")
                .to_str()
                .expect("UTF-8 module name");
            let mut matched: Vec<_> = package
                .documents()
                .expect("decode packed documents")
                .into_iter()
                .filter(|(name, _, _)| name == wanted)
                .map(|(_, _, doc)| doc)
                .collect();
            assert_eq!(matched.len(), 1, "expected exactly one contract for {wanted}");
            matched.pop().unwrap()
        }
        "editable" => {
            let contracts = Path::new(argument.expect("contracts dir"));
            std::fs::create_dir_all(contracts).expect("create contracts dir");
            package.full_metadata().expect("decode full metadata")
        }
        _ => package.full_metadata().expect("decode full metadata"),
    };
    cpk::canonical(&document)
}

/// Write one project source, creating the directories a path-derived module
/// name needs (`data/mutable/var.cinch` lives under `data/mutable`).
fn write_source(dir: &Path, name: &str, src: &str) {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("create directory for {name}: {e}"));
    }
    std::fs::write(&path, src).unwrap_or_else(|e| panic!("write {name}: {e}"));
}

/// A fresh project directory holding `files`. The caller
/// owns the directory's lifetime (`cleanup`), because a rung's evidence is
/// usually a file its program wrote there.
pub fn assert_source_root(compiled: &Path, active: &Path) {
    let compiled_root = compiled.canonicalize().expect("compiled package root");
    let active_root = active.canonicalize().expect("active package root");
    assert_eq!(compiled_root, active_root,
        "cached test paths refer to another checkout; use a separate Cargo target directory for this source snapshot");
}

fn project_directory(tag: &str) -> PathBuf {
    // A Cargo cache shared by copied checkouts can retain env! paths from
    // the previous checkout. Refuse that mixture before compiling a rung.
    let active_root = std::env::var_os("CINCH_TEST_SOURCE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().expect("active package root"));
    assert_source_root(Path::new(env!("CARGO_MANIFEST_DIR")), &active_root);
    prune_stale_projects();
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("cinch_boot_{}_{}_{}", tag, std::process::id(), n));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("project directory");
    dir
}

/// Remove project directories a previous run left behind.
///
/// Every test that compiles a rung writes a whole compiler source tree into
/// the system temp directory, so one `cargo test` invocation for the ladder
/// leaves gigabytes behind and a full suite leaves hundreds of gigabytes.
/// A run shorter than the cutoff keeps its own directories, and every
/// sibling that outlives the cutoff is dead because no test run lasts that
/// long.
fn prune_stale_projects() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        const CUTOFF: std::time::Duration = std::time::Duration::from_secs(2 * 60 * 60);
        let root = std::env::temp_dir();
        let Ok(entries) = std::fs::read_dir(&root) else { return };
        let now = std::time::SystemTime::now();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !(name.starts_with("cinch_boot_") || name.starts_with("cinch-run-")) {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if !meta.is_dir() {
                continue;
            }
            let stale = meta
                .modified()
                .ok()
                .and_then(|at| now.duration_since(at).ok())
                .is_some_and(|age| age > CUTOFF);
            if stale {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    });
}

fn epoch_module(directory: &Path) -> String {
    let epoch = cinch::interface::content_hash_bytes(directory.as_os_str().as_encoded_bytes());
    format!("export compiler-epoch\n\ncompiler-epoch: String\ncompiler-epoch = {epoch:?}\n")
}

// Keep per-project identity in cinch/epoch, as in the bootstrap. Putting
// the temporary directory's hash in cinch/host also invalidates every
// transitive importer of cinch/target, even for an identical host.
fn host_module() -> String {
    let host = TargetProfile::native();
    let mut source = String::new();
    for (name, value) in [
        ("host-triple", host.triple), ("host-os", host.os),
        ("host-arch", host.arch), ("host-libc", host.libc),
    ] {
        source.push_str(&format!("{name}: String\n{name} = {value:?}\n"));
    }
    source
}

/// Supply optional standard library sources only when the selected library
/// lacks them. Explicit fixture files (including overrides) stay unchanged.
pub fn project_with_stdlib(tag: &str, files: &[(&str, &str)], deps: &[(&str, &str)]) -> PathBuf {
    let supplied = match std::env::var_os("CINCH_TEST_INTERFACES") {
        Some(path) => external_frontend::validate_interfaces(Path::new(&path))
            .expect("selected fixture interfaces"),
        None => cinch::driver::base_package().modules.iter().map(|m| m.name.clone()).collect(),
    };
    let mut sources = files.to_vec();
    sources.extend(deps.iter().copied().filter(|(path, _)| {
        let module = path.strip_suffix(".cinch").expect("standard library module path");
        !supplied.contains(module) && !files.iter().any(|(name, _)| name == path)
    }));
    project(tag, &sources)
}

pub fn project(tag: &str, files: &[(&str, &str)]) -> PathBuf {
    use std::collections::HashSet;
    let dir = project_directory(tag);
    for (name, src) in files {
        write_source(&dir, name, src);
    }

    // Only compiler projects need automatic source dependencies.
    let compiler_fixture = |name: &str, source: &str| name.starts_with("cinch/") || source.contains("cinch/");
    if !files.iter().any(|(name, source)| compiler_fixture(name, source)) {
        return dir;
    }
    // Use the selected provider's inventory for implicit dependencies.
    // Explicit project files above, including overrides, always stay put.
    let mut base_modules: HashSet<String> = match external_frontend::configured()
        .expect("selected fixture frontend")
    {
        Some(frontend) => external_frontend::validate_interfaces(&frontend.interfaces)
            .expect("selected fixture interfaces")
            .into_iter()
            .collect(),
        None => cinch::driver::base_package()
            .modules
            .iter()
            .map(|m| m.name.clone())
            .chain(std::iter::once("prelude/generated".to_string()))
            .collect(),
    };
    let mut provided = HashSet::new();
    let mut pending = Vec::new();
    for (name, source) in files {
        let is_compiler_fixture = compiler_fixture(name, source);
        if let Ok(header) = cinch::driver::scan_file(source, name) {
            for (module, imports) in header.modules {
                pending.extend(imports.into_iter().map(|(dependency, _)| dependency).filter(|dep| {
                    if !is_compiler_fixture {
                        return false;
                    }
                    if module.starts_with("cinch/") {
                        return true;
                    }
                    if matches!(dep.as_str(),
                        "cinch/runtime-abi" | "cinch/runtime-artifact" | "cinch/index" | "cinch/core-body" | "cinch/total")
                    {
                        return true;
                    }
                    !base_modules.contains(dep)
                }));
                provided.insert(module);
            }
        }
    }
    // Only compiler fixtures enqueue transitive imports. Their staged
    // provider may include more modules than the seed's minimal base.
    if !pending.is_empty() {
        if let Ok(Some(frontend)) = external_frontend::configured() {
            base_modules.extend(
                external_frontend::validate_interfaces(&frontend.interfaces)
                    .expect("read selected compiler's interface directory"),
            );
        }
    }
    let bootstrap_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../compiler");
    let prelude_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib");
    while let Some(module) = pending.pop() {
        if base_modules.contains(&module) || !provided.insert(module.clone()) {
            continue;
        }
        let name = format!("{module}.cinch");
        if dir.join(&name).exists() {
            continue;
        }
        let source = if module == "cinch/host" {
            host_module()
        } else if module == "cinch/epoch" {
            epoch_module(&dir)
        } else if matches!(module.as_str(), "cinch/runtime-abi" | "cinch/runtime-artifact") {
            let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
            let lock_text = std::fs::read_to_string(repo_root.join("compiler/pins/library-provider.lock.json"))
                .expect("read library-provider.lock.json");
            let lock: serde_json::Value = serde_json::from_str(&lock_text).expect("parse library-provider.lock.json");
            let runtime_abi = lock["runtime_abi"]
                .as_i64()
                .expect("runtime_abi integer in library-provider.lock.json");
            let source = if module == "cinch/runtime-abi" {
                cinch_bootstrap::bootstrap::runtime_abi_source(runtime_abi)
            } else {
                cinch_bootstrap::bootstrap::runtime_artifact_source(&repo_root, runtime_abi)
            };
            String::from_utf8(source.expect("generate runtime module")).expect("runtime source UTF-8")
        } else if module.starts_with("cinch/") {
            match std::fs::read_to_string(bootstrap_dir.join(&name)) {
                Ok(source) => source,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(err) => panic!("read compiler fixture dependency {name}: {err}"),
            }
        } else {
            match std::fs::read_to_string(prelude_dir.join(&name)) {
                Ok(source) => source,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
                Err(err) => panic!("read stdlib dependency {name}: {err}"),
            }
        };
        let header = cinch::driver::scan_file(&source, &name)
            .unwrap_or_else(|err| panic!("scan compiler fixture dependency {name}: {err}"));
        for (_, imports) in header.modules {
            pending.extend(imports.into_iter().map(|(dependency, _)| dependency));
        }
        write_source(&dir, &name, &source);
    }
    dir
}

/// The driver call on a thread with a large stack: the checker recurses
/// over the elaborated program.
pub fn drive(mode: Mode, dir: &Path, entry: &str, out: Option<PathBuf>) -> Result<i32, String> {
    if let Some(compiler) = release_seed::configured()? {
        return release_seed::drive(&compiler, mode, StageMode::Refresh, dir, entry, out,
            &TargetProfile::native(), &DriverOptions::default());
    }
    if let Some(frontend) = external_frontend::configured()? {
        return external_frontend::drive(&frontend, mode, dir, entry, out);
    }
    drive_native(mode, dir, entry, out)
}

fn drive_native(mode: Mode, dir: &Path, entry: &str, out: Option<PathBuf>) -> Result<i32, String> {
    let path = dir.join(entry);
    on_driver_thread(move || driver(mode, &path, out.as_deref()))
}

fn on_driver_thread(compile: impl FnOnce() -> cinch::Result<i32> + Send + 'static) -> Result<i32, String> {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(compile)
        .expect("spawn driver thread")
        .join()
        .expect("driver thread panicked")
        .map_err(|e| e.to_string())
}

/// [`drive`] under an explicit compile-time I/O mode, for the native
/// target profile.
pub fn drive_with(mode: Mode, stage: StageMode, dir: &Path, entry: &str, out: Option<PathBuf>) -> Result<i32, String> {
    drive_with_profile(mode, stage, dir, entry, out, &TargetProfile::native())
}

/// [`drive`] under an explicit compile-time I/O mode and target profile.
/// The selected compiler receives the profile as flags, or the selector
/// names the profile fields it lacks.
pub fn drive_with_profile(mode: Mode, stage: StageMode, dir: &Path, entry: &str, out: Option<PathBuf>, profile: &TargetProfile) -> Result<i32, String> {
    drive_with_profile_opts(mode, stage, dir, entry, out, profile, &DriverOptions::default())
}

/// Drive the selected frontend with both a checked profile and linker options.
pub fn drive_with_profile_opts(mode: Mode, stage: StageMode, dir: &Path, entry: &str, out: Option<PathBuf>, profile: &TargetProfile, opts: &DriverOptions) -> Result<i32, String> {
    if let Some(compiler) = release_seed::configured()? {
        return release_seed::drive(&compiler, mode, stage, dir, entry, out, profile, opts);
    }
    if let Some(frontend) = external_frontend::configured()? {
        let request = external_frontend::profile_options_request(mode, stage, profile, opts)?;
        return external_frontend::drive_profile(&frontend, mode, dir, entry, out, &request);
    }
    let (path, profile, opts) = (dir.join(entry), profile.clone(), opts.clone());
    on_driver_thread(move || cinch::driver::driver_with_profile_opts(mode, stage, &path, out.as_deref(), &profile, &opts))
}

/// [`drive`] with explicit driver options (target triple, object roots,
/// program words). The selected compiler receives what it supports, or the
/// selector names the options it lacks.
pub fn drive_opts(mode: Mode, dir: &Path, entry: &str, out: Option<PathBuf>, opts: &DriverOptions) -> Result<i32, String> {
    if let Some(compiler) = release_seed::configured()? {
        let profile = cinch::driver::target_profile(opts).map_err(|error| error.to_string())?;
        return release_seed::drive(&compiler, mode, StageMode::Refresh, dir, entry, out, &profile, opts);
    }
    if let Some(frontend) = external_frontend::configured()? {
        let request = external_frontend::options_request(mode, opts)?;
        return external_frontend::drive_profile(&frontend, mode, dir, entry, out, &request);
    }
    drive_native_opts(mode, dir, entry, out, opts)
}

/// The IR of `main` for `profile`, with `modules` compiled from source beside it.
/// Library modules normally link as objects; listing one here puts its kernels in the text.
pub fn project_ir(tag: &str, modules: &[(&str, &str)], main: &str, profile: &TargetProfile) -> Result<String, String> {
    let dir = project(tag, &[modules, &[("Main.cinch", main)]].concat());
    let (entry, out, profile) = (dir.join("Main.cinch"), dir.join("program.ll"), profile.clone());
    let path = out.clone();
    on_driver_thread(move || cinch::driver::driver_with_profile_opts(
        Mode::EmitIr, StageMode::Refresh, &entry, Some(&path), &profile, &DriverOptions::default()))?;
    let ir = read_output(&dir, "program.ll");
    cleanup(&dir);
    Ok(ir)
}

/// Exercise the Rust driver's target ABI and linker, independently of the selected frontend.
pub fn drive_native_opts(mode: Mode, dir: &Path, entry: &str, out: Option<PathBuf>, opts: &DriverOptions) -> Result<i32, String> {
    let (path, opts) = (dir.join(entry), opts.clone());
    on_driver_thread(move || cinch::driver::driver_opts(mode, &path, out.as_deref(), &opts))
}

/// Observe the native compiler's actual post-count view on the caller's compiler
/// stack. A Rust callback cannot be transported into a selected Source compiler;
/// its SourceExecutionContext/SourceEmission consumer is a separate acceptance gate.
#[allow(clippy::too_many_arguments)]
pub fn drive_native_proof_component(mode: Mode, stage: StageMode, dir: &Path,
    entry: &str, out: Option<PathBuf>, profile: &TargetProfile, opts: &DriverOptions,
    attachment: &mut dyn cinch::driver::ProductionProofAttachment) -> Result<i32, String> {
    if external_frontend::configured()?.is_some() {
        return Err("Rust post-count proof attachments are native components, not selected Source frontend proof consumers".into());
    }
    cinch::driver::driver_with_profile_opts_and_proof(mode, stage, &dir.join(entry),
        out.as_deref(), profile, opts, attachment).map_err(|error| error.to_string())
}

/// Compile and run `entry`; the exit code is the program's.
pub fn run(dir: &Path, entry: &str) -> i32 {
    match drive(Mode::Run, dir, entry, None) {
        Ok(code) => code,
        Err(e) => panic!("{entry}: compilation failed: {e}"),
    }
}

/// Run a project whose only observed output is the program's exit status.
pub fn run_executable(dir: &Path, entry: &str) -> Result<i32, String> {
    if let Some(compiler) = release_seed::configured()? {
        return release_seed::drive(&compiler, Mode::Run, StageMode::Refresh, dir, entry, None,
            &TargetProfile::native(), &DriverOptions::default());
    }
    match external_frontend::configured()? {
        Some(frontend) => {
            let mut request = external_frontend::Request::default();
            request.discard_interfaces = true;
            external_frontend::drive_profile(&frontend, Mode::Run, dir, entry, None, &request)
        }
        None => drive_native(Mode::Run, dir, entry, None),
    }
}

/// Type-check `entry` only.
pub fn check(dir: &Path, entry: &str) -> Result<(), String> {
    drive(Mode::Check, dir, entry, None).map(|_| ())
}

/// Type-check `entry` and return combined stdout/stderr diagnostics.
pub fn check_output(dir: &Path, entry: &str) -> Result<String, String> {
    if let Some(frontend) = external_frontend::configured()? {
        return external_frontend::check_output(&frontend, dir, entry);
    }
    let out = std::process::Command::new(compiler_executable())
        .current_dir(dir)
        .args(["check", entry])
        .output()
        .map_err(|e| format!("run cinch check: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    if !out.status.success() {
        return Err(text);
    }
    Ok(text)
}

/// Elaborate `entry` at `stage` and return its emitted core summary.
pub fn emit_core(dir: &Path, entry: &str, stage: &str) -> Result<String, String> {
    if let Some(frontend) = external_frontend::configured()? {
        return external_frontend::emit_core(&frontend, dir, entry);
    }
    let out_path = dir.join("emitted.core");
    let out_str = out_path.to_str().ok_or("non-utf8 core output path")?;
    let out = std::process::Command::new(compiler_executable())
        .current_dir(dir)
        .args(["core", "emit", entry, &format!("--stage={stage}"), "-o", out_str])
        .output()
        .map_err(|e| format!("run cinch core emit: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        ));
    }
    let core = std::fs::read_to_string(&out_path)
        .map_err(|e| format!("read emitted core {}: {e}", out_path.display()))?;
    let _ = std::fs::remove_file(&out_path);
    Ok(core)
}

/// Check a project whose caller consumes only success or diagnostics.
pub fn check_diagnostics(dir: &Path, entry: &str) -> Result<(), String> {
    if let Some(compiler) = release_seed::configured()? {
        return release_seed::drive(&compiler, Mode::Check, StageMode::Refresh, dir, entry, None,
            &TargetProfile::native(), &DriverOptions::default()).map(|_| ());
    }
    match external_frontend::configured()? {
        Some(frontend) => external_frontend::check_diagnostics(&frontend, dir, entry),
        None => drive_native(Mode::Check, dir, entry, None).map(|_| ()),
    }
}

/// Like [`check_diagnostics`], but without automatic stdlib prelude resolution
/// on external frontends so tests can omit specific prelude modules on purpose.
pub fn check_diagnostics_no_prelude_discovery(dir: &Path, entry: &str) -> Result<(), String> {
    if let Some(compiler) = release_seed::configured()? {
        return release_seed::drive(&compiler, Mode::Check, StageMode::Refresh, dir, entry, None,
            &TargetProfile::native(), &DriverOptions::default()).map(|_| ());
    }
    match external_frontend::configured()? {
        Some(frontend) => external_frontend::check_diagnostics_no_prelude_discovery(&frontend, dir, entry),
        None => drive_native_opts(
            Mode::Check,
            dir,
            entry,
            None,
            &DriverOptions { no_stdlib_discovery: true, ..DriverOptions::default() },
        )
        .map(|_| ()),
    }
}

/// Read checked contracts from the compiler that checked the project.
pub fn check_interfaces(dir: &Path, entry: &str) -> Result<Vec<cinch::interface::Iface>, String> {
    check(dir, entry)?;
    project_interfaces(dir, entry)
}

/// [`check_interfaces`] under an explicit target profile.
pub fn check_interfaces_profile(dir: &Path, entry: &str, profile: &TargetProfile) -> Result<Vec<cinch::interface::Iface>, String> {
    drive_with_profile(Mode::Check, StageMode::Refresh, dir, entry, None, profile)?;
    project_interfaces(dir, entry)
}

/// Read the checked contracts the selected compiler wrote for this entry.
pub fn project_interfaces(dir: &Path, entry: &str) -> Result<Vec<cinch::interface::Iface>, String> {
    let name = Path::new(entry).file_stem().expect("fixture entry name");
    let mut path = dir.join("build").join(name);
    path.as_mut_os_string().push(".cpk");
    // A selected compiler that only checked wrote no package: ask it for one.
    if !path.is_file() {
        if let Some(frontend) = external_frontend::configured()? {
            external_frontend::publish_interfaces(&frontend, dir, entry)?;
        }
    }
    cinch::interface::read_package(&path)
        .map(|rows| rows.into_iter().map(|(iface, _)| iface).collect())
        .map_err(|error| error.to_string())
}

pub fn project_interface(dir: &Path, entry: &str, module: &str) -> cinch::interface::Iface {
    project_interfaces(dir, entry).expect("read checked project package")
        .into_iter().find(|iface| iface.module == module)
        .unwrap_or_else(|| panic!("missing checked interface for {module}"))
}

/// Check a Native fixture and validate its packed interfaces (without writing loose `.cinchif` files).
pub fn check_library_fixture_native(dir: &Path, entry: &str) -> Result<(), String> {
    drive_native(Mode::Check, dir, entry, None)?;
    let interfaces = project_interfaces(dir, entry)?;
    if interfaces.is_empty() { return Err("Native library fixture produced no checked interfaces".into()); }
    for iface in interfaces {
        let module = &iface.module;
        if module == "cinch" || module.starts_with("cinch/")
            || module == "Cinch" || module.starts_with("Cinch.")
        {
            return Err(format!("Native library fixture contains compiler implementation module {module}"));
        }
    }
    Ok(())
}

/// Runtime for host programs emitted by a compiler fixture in this test.
pub fn host_runtime_archive() -> PathBuf {
    if external_frontend::configured().expect("valid compiler selector").is_some() {
        let archive = std::env::var_os("CINCH_TEST_RUNTIME_ARCHIVE")
            .filter(|path| !path.is_empty())
            .expect("selected compiler fixture requires CINCH_TEST_RUNTIME_ARCHIVE");
        return PathBuf::from(archive);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime/target/release/libcinchruntime.a")
}

/// Build `entry` into an executable named `out` inside the project.
pub fn build(dir: &Path, entry: &str, out: &str) -> Result<PathBuf, String> {
    build_fixture(dir, entry, out, false)
}

/// Build a fixture whose tests only run the resulting program.
pub fn build_executable(dir: &Path, entry: &str, out: &str) -> Result<PathBuf, String> {
    build_fixture(dir, entry, out, true)
}

/// Build a runtime fixture under the requested profile without publishing unused interfaces.
pub fn build_executable_with_profile(dir: &Path, entry: &str, exe: &Path, profile: &TargetProfile) -> Result<i32, String> {
    if let Some(compiler) = release_seed::configured()? {
        return release_seed::drive(&compiler, Mode::Build, StageMode::Refresh, dir, entry,
            Some(exe.to_owned()), profile, &DriverOptions::default());
    }
    if let Some(frontend) = external_frontend::configured()? {
        let mut request = external_frontend::profile_request(Mode::Build, StageMode::Refresh, profile)?;
        request.discard_interfaces = true;
        return external_frontend::drive_profile(&frontend, Mode::Build, dir, entry, Some(exe.to_owned()), &request);
    }
    drive_with_profile(Mode::Build, StageMode::Refresh, dir, entry, Some(exe.to_owned()), profile)
}

fn build_fixture(dir: &Path, entry: &str, out: &str, executable_only: bool) -> Result<PathBuf, String> {
    let exe = dir.join(out);
    let code = if let Some(compiler) = release_seed::configured()? {
        release_seed::drive(&compiler, Mode::Build, StageMode::Refresh, dir, entry,
            Some(exe.clone()), &TargetProfile::native(), &DriverOptions::default())?
    } else { match external_frontend::configured()? {
        Some(frontend) => {
            let mut request = external_frontend::Request::default();
            request.discard_interfaces = executable_only;
            external_frontend::drive_profile(&frontend, Mode::Build, dir, entry, Some(exe.clone()), &request)?
        }
        None => drive_native(Mode::Build, dir, entry, Some(exe.clone()))?,
    }};
    if code != 0 { return Err(format!("building {entry} returned {code}")); }
    Ok(exe)
}

/// Reuse only an explicitly supplied, byte-identical Native-built Cinch
/// refinement-checker fixture. The final selected frontend always builds it.
pub fn build_refinement_checker(dir: &Path, out: &str) -> Result<PathBuf, String> {
    let Some(path) = std::env::var_os("CINCH_TEST_REFINEMENT_EMITTER") else { return build_executable(dir, "Main.cinch", out); };
    if external_frontend::configured()?.is_some() { return Err("a cached Native checker cannot replace the selected Cinch frontend".into()); }
    let path = PathBuf::from(path).canonicalize().map_err(|e| e.to_string())?;
    let sources = |root: &Path| -> Result<std::collections::BTreeMap<std::ffi::OsString, Vec<u8>>, String> {
        let mut files = std::collections::BTreeMap::new();
        for item in std::fs::read_dir(root).map_err(|e| e.to_string())? {
            let file = item.map_err(|e| e.to_string())?.path();
            // Runtime-fed source.cinch is written after fixture compilation.
            if file.is_file() && file.extension().is_some_and(|e| e == "cinch") && file.file_name().unwrap() != "source.cinch" {
                files.insert(file.file_name().unwrap().to_owned(), std::fs::read(file).map_err(|e| e.to_string())?);
            }
        }
        Ok(files)
    };
    let entry = std::fs::read(dir.join("Main.cinch")).map_err(|e| e.to_string())?;
    if entry.as_slice() != include_bytes!("../../../compiler/programs/Run.SourceRefinements.cinch").as_slice() {
        return Err("refinement fixture has another compiler entry".into());
    }
    if sources(dir)? != sources(path.parent().ok_or("cached checker has no source directory")?)? {
        return Err("cached refinement checker source inputs changed".into());
    }
    Ok(path)
}

/// A file the program wrote in its project, as text.
pub fn read_output(dir: &Path, name: &str) -> String {
    let path = dir.join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

pub fn cleanup(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

/// Assert that a library module and every declaration it contains carry
/// canonical (non-legacy) documentation, with no parser diagnostics or orphaned
/// comments, and that the documentation stands on its own without naming
/// another language's standard library.
#[allow(dead_code)]
pub fn assert_documented(name: &str, source: &str) {
    let parsed = stage3_cli::doc_extract(source, Some(name), name).unwrap();
    assert!(parsed.doc.is_some(), "{name}: missing module documentation");
    assert!(parsed.diagnostics.is_empty(), "{name}: {:?}", parsed.diagnostics);
    assert!(parsed.orphans.is_empty(), "{name}: orphaned documentation");
    let mut declarations = Vec::new();
    stage3_cli::doc_flatten(&parsed.declarations, &mut declarations);
    for declaration in declarations {
        let doc = declaration.doc.as_ref().unwrap_or_else(|| panic!("{name}: {} has no documentation", declaration.id));
        assert!(!doc.legacy, "{name}: {} uses legacy documentation", declaration.id);
        let text = doc.markdown.to_lowercase();
        assert!(!text.contains("golang") && !text.contains("go's") && !text.contains(" go "), "{name}: {} names another standard library", declaration.id);
    }
}

/// Check source consumption with every frontend. Where the driver supports
/// emit_modules and package_objects, require the client to run with only the
/// producer's compiled package available.
pub fn run_package_client(module: &str, library: &str, app: &str) -> i32 {
    let file = format!("{module}.cinch");
    if external_frontend::configured().expect("frontend").is_some()
        || release_seed::configured().expect("release seed").is_some()
    {
        let dir = project(module, &[(&file, library), ("Main.cinch", app)]);
        return drive_opts(Mode::Run, &dir, "Main.cinch", None, &DriverOptions::default())
            .expect("run multi-module client");
    }
    let producer = project(module, &[(&file, library)]);
    let object = producer.join(format!("{module}.o"));
    let emit = DriverOptions {
        emit_modules: vec![module.into()],
        ..Default::default()
    };
    drive_opts(Mode::EmitObject, &producer, &file, Some(object.clone()), &emit)
        .expect("emit provider object");
    std::fs::rename(producer.join(&file), producer.join("source.hidden")).unwrap();
    let consumer = project("package-client", &[("Main.cinch", app)]);
    let opts = DriverOptions {
        package_objects: vec![object],
        ..Default::default()
    };
    let code = drive_opts(Mode::Run, &consumer, "Main.cinch", None, &opts)
        .expect("load the provider from its package");
    cleanup(&consumer);
    cleanup(&producer);
    code
}
