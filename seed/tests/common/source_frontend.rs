//! Shared source checks that use the selected frontend when configured.
use super::{cleanup, external_frontend, project_directory};
use cinch::check::StageMode;
use cinch::core::TargetProfile;
use cinch::driver::{self, Mode};
use cinch::interface::Iface;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn source_project<T>(
    name: &str,
    source: &str,
    run: impl FnOnce(&Path, &str) -> Result<T, String>,
) -> Result<T, String> {
    let dir = project_directory("source");
    let entry = if name.ends_with(".cinch") && Path::new(name).file_name().is_some_and(|file| file == name) {
        name
    } else {
        "Main.cinch"
    };
    std::fs::write(dir.join(entry), source).map_err(|error| error.to_string())?;
    let result = run(&dir, entry);
    if result.is_ok() {
        cleanup(&dir);
    }
    result
}

pub fn check_sources(source: &str, name: &str) -> Result<(), String> {
    match external_frontend::configured()? {
        Some(frontend) => source_project(name, source, |dir, entry| {
            external_frontend::check_diagnostics(&frontend, dir, entry)
        }),
        None => driver::check_sources(source, name).map(|_| ()).map_err(|error| error.to_string()),
    }
}

/// Check whole defining modules and their actual canonical source dependency
/// closure with the selected frontend. Overrides never strip imports or bodies.
pub fn check_project_sources_profile(
    path: &Path,
    source_edits: &std::collections::BTreeMap<String, String>,
    profile: &TargetProfile,
) -> Result<(), String> {
    let Some(frontend) = external_frontend::configured()? else {
        return driver::check_project_sources_profile(path, source_edits, profile)
            .map(|_| ()).map_err(|error| error.to_string());
    };
    let (entry, sources) = driver::project_source_inputs_profile(path, source_edits, profile)
        .map_err(|error| format!("canonical project inputs: {error}"))?;
    let dir = project_directory("source-project");
    let mut sources: Vec<_> = sources.into_iter().collect();
    sources.sort_by(|left, right| left.0.cmp(&right.0));
    let mut entry_relative = None;
    for (index, (original, text)) in sources.into_iter().enumerate() {
        let original = Path::new(&original);
        let name = original.file_name().ok_or("canonical project input has no filename")?;
        let relative = PathBuf::from(format!("input-{index:06}")).join(name);
        let destination = dir.join(&relative);
        std::fs::create_dir_all(destination.parent().ok_or("project input has no parent")?)
            .map_err(|error| error.to_string())?;
        std::fs::write(&destination, text).map_err(|error| error.to_string())?;
        if original == entry { entry_relative = Some(relative); }
    }
    let entry = entry_relative.ok_or("canonical entry is absent from its resolved source inputs")?;
    let entry = entry.to_str().ok_or("canonical entry path is not UTF-8")?;
    let mut request = external_frontend::profile_request(Mode::Check, StageMode::Refresh, profile)?;
    request.diagnostics_only = true;
    request.discard_interfaces = true;
    let result = external_frontend::drive_profile(&frontend, Mode::Check, &dir,
        entry, None, &request).map(|_| ());
    if result.is_ok() { cleanup(&dir); }
    result
}

pub fn check_source_interfaces(source: &str, name: &str) -> Result<Vec<Iface>, String> {
    if external_frontend::configured()?.is_some() {
        source_project(name, source, super::check_interfaces)
    } else {
        driver::check_sources_ifaces(source, name)
            .map(|(_, interfaces)| interfaces)
            .map_err(|error| error.to_string())
    }
}

/// Inspect the specialized program, including on the seed where emit_ir
/// normally emits directly from checked Core.
pub fn emit_optimized_ir(source: &str) -> Result<String, String> {
    if external_frontend::configured()?.is_some() {
        return emit_ir(source);
    }
    let program = driver::check_sources(source, "Main.cinch").map_err(|e| e.to_string())?;
    let (optimized, _) = cinch::specialize::optimize(&program, &TargetProfile::native())
        .map_err(|e| e.to_string())?;
    cinch::codegen::emit(&optimized).map_err(|e| e.to_string())
}

/// Check a separate client using only a serialized module and the base
/// library. The producer's Main must never be visible to the client.
pub fn check_package_client(producer: &str, module: &str, client: &str) -> Result<Iface, String> {
    check_package_document(producer, module, client).map(|(iface, _)| iface)
}

/// Return the producer's actual wire document before any legacy migration.
pub fn check_package_document(producer: &str, module: &str, client: &str) -> Result<(Iface, String), String> {
    use cinch_bootstrap::pack_interfaces::{pack, PackedInterfaces};
    let missing = || format!("missing interface for {module}");
    let Some(frontend) = external_frontend::configured()? else {
        let api = check_source_interfaces(producer, "Main.cinch")?.into_iter()
            .find(|i| i.module == module).ok_or_else(missing)?;
        let restored = Iface::from_json(&api.to_json()).map_err(|e| e.to_string())?;
        if restored.iface_hash() != api.iface_hash() {
            return Err(format!("interface changed on round trip for {module}"));
        }
        let mut scx = cinch::check::StagingCx::default();
        scx.imported.insert(module.into(), restored);
        driver::check_sources_with(client, "Main.cinch", &mut scx).map_err(|e| e.to_string())?;
        let original = api.to_json();
        return Ok((api, original));
    };
    let (api, package) = source_project("Main.cinch", producer, |dir, entry| {
        let api = super::check_interfaces(dir, entry)?.into_iter()
            .find(|i| i.module == module).ok_or_else(missing)?;
        let bytes = std::fs::read(dir.join("build/Main.cpk")).map_err(|e| e.to_string())?;
        let mut rows = PackedInterfaces::parse(&bytes)?.documents()?;
        rows.retain(|(name, _, _)| name == module);
        let base = std::fs::read(&frontend.interfaces).map_err(|e| e.to_string())?;
        rows.extend(PackedInterfaces::parse(&base)?.documents()?);
        let original = rows.iter().find(|r| r.0 == module).ok_or_else(missing)?.2.to_canonical();
        Ok(((api, original), pack(&rows, None)?))
    })?;
    source_project("Main.cinch", client, |dir, entry| {
        // The normal external fixture driver accepts only base interfaces.
        std::fs::write(dir.join("api.cpk"), package).map_err(|e| e.to_string())?;
        let check = Command::new(frontend.compiler.canonicalize().map_err(|e| e.to_string())?)
            .current_dir(dir)
            .args(["--check-types", "--interfaces", "api.cpk", entry, "client.ll"])
            .output().map_err(|e| e.to_string())?;
        if !check.status.success() {
            let diagnostics = std::fs::read_to_string(dir.join("client.ll.diagnostics")).unwrap_or_default();
            return Err(format!("{} {diagnostics}", String::from_utf8_lossy(&check.stderr)));
        }
        Ok(api)
    })
}

/// Return the IR produced by the same frontend used to check and run fixtures.
pub fn emit_ir(source: &str) -> Result<String, String> {
    match external_frontend::configured()? {
        Some(frontend) => source_project("Main.cinch", source, |dir, entry| {
            let ir = dir.join("program.ll");
            let mut request = external_frontend::Request::default();
            request.discard_interfaces = true;
            external_frontend::drive_profile(&frontend, Mode::EmitIr, dir, entry, Some(ir.clone()), &request)?;
            std::fs::read_to_string(&ir).map_err(|error| format!("{}: {error}", ir.display()))
        }),
        None => driver::check_sources(source, "<test>")
            .and_then(|program| cinch::codegen::emit(&program))
            .map_err(|error| error.to_string()),
    }
}

pub fn emit_ir_profile(source: &str, profile: &TargetProfile) -> Result<String, String> {
    match external_frontend::configured()? {
        Some(frontend) => source_project("Main.cinch", source, |dir, entry| {
            let ir = dir.join("program.ll");
            let mut request = external_frontend::profile_request(Mode::EmitIr, StageMode::Refresh, profile)?;
            request.discard_interfaces = true;
            external_frontend::drive_profile(&frontend, Mode::EmitIr, dir, entry, Some(ir.clone()), &request)?;
            std::fs::read_to_string(&ir).map_err(|error| format!("{}: {error}", ir.display()))
        }),
        None => driver::check_sources_profile(source, "<test>", profile)
            .and_then(|program| cinch::codegen::emit_for(profile, &program))
            .map_err(|error| error.to_string()),
    }
}

pub fn run_source(source: &str) -> Result<i32, String> {
    match external_frontend::configured()? {
        Some(frontend) => source_project("Main.cinch", source, |dir, entry| {
            let mut request = external_frontend::Request::default();
            request.discard_interfaces = true;
            external_frontend::drive_profile(&frontend, Mode::Run, dir, entry, None, &request)
        }),
        None => driver::run_source(source).map_err(|error| error.to_string()),
    }
}

/// [`check_sources`] under an explicit target profile.
pub fn check_sources_profile(source: &str, name: &str, profile: &TargetProfile) -> Result<(), String> {
    match external_frontend::configured()? {
        Some(frontend) => {
            let mut request = external_frontend::profile_request(Mode::Check, StageMode::Refresh, profile)?;
            request.diagnostics_only = true;
            source_project(name, source, |dir, entry| {
                external_frontend::drive_profile(&frontend, Mode::Check, dir, entry, None, &request).map(|_| ())
            })
        }
        None => driver::check_sources_profile(source, name, profile).map(|_| ()).map_err(|error| error.to_string()),
    }
}

/// [`check_source_interfaces`] under an explicit target profile.
pub fn check_source_interfaces_profile(source: &str, name: &str, profile: &TargetProfile) -> Result<Vec<Iface>, String> {
    if external_frontend::configured()?.is_some() {
        source_project(name, source, |dir, entry| super::check_interfaces_profile(dir, entry, profile))
    } else {
        driver::check_sources_profile_ifaces(source, name, profile)
            .map(|(_, interfaces)| interfaces)
            .map_err(|error| error.to_string())
    }
}

/// [`run_source`] under an explicit target profile.
pub fn run_source_profile(source: &str, profile: &TargetProfile) -> Result<i32, String> {
    match external_frontend::configured()? {
        Some(frontend) => {
            let mut request = external_frontend::profile_request(Mode::Run, StageMode::Refresh, profile)?;
            request.discard_interfaces = true;
            source_project("Main.cinch", source, |dir, entry| {
                external_frontend::drive_profile(&frontend, Mode::Run, dir, entry, None, &request)
            })
        }
        None => driver::run_source_profile(source, profile).map_err(|error| error.to_string()),
    }
}

pub fn run_source_io(source: &str, input: &[u8]) -> Result<(i32, String), String> {
    match external_frontend::configured()? {
        Some(frontend) => run_linked_source(&frontend, source, input, &[]),
        None => driver::run_source_io(source, input).map_err(|error| error.to_string()),
    }
}

/// Create an import-resolving project without changing the raw-source helpers.
fn importing_project_source<T>(
    source: &str,
    run: impl FnOnce(&Path, &str) -> Result<T, String>,
) -> Result<T, String> {
    importing_project(&[("Main.cinch", source)], run)
}

fn importing_project<T>(
    files: &[(&str, &str)],
    run: impl FnOnce(&Path, &str) -> Result<T, String>,
) -> Result<T, String> {
    let dir = super::project("importing-source", files);
    let result = run(&dir, "Main.cinch");
    if result.is_ok() {
        cleanup(&dir);
    }
    result
}

/// Check a source entry as a project, resolving its imports with the selected frontend.
pub fn check_project_source(source: &str) -> Result<(), String> {
    importing_project_source(source, super::check_diagnostics)
}

/// Emit project IR under an explicit target through the same frontend as its checks.
pub fn emit_project_source_ir_profile(source: &str, profile: &TargetProfile) -> Result<String, String> {
    importing_project_source(source, |dir, entry| {
        let ir = dir.join("program.ll");
        let code = super::drive_with_profile(
            Mode::EmitIr, StageMode::Refresh, dir, entry, Some(ir.clone()), profile,
        )?;
        if code != 0 {
            return Err(format!("emitting project IR returned {code}"));
        }
        std::fs::read_to_string(&ir).map_err(|error| format!("{}: {error}", ir.display()))
    })
}

/// Build an import-resolving project and run its actual executable with bounded teardown.
/// Explicit frontend selection is honored by the shared project builder, never bypassed.
pub fn run_project_source_io(source: &str, input: &[u8], environment: &[(&str, &str)]) -> Result<(i32, String), String> {
    run_project_build(&[("Main.cinch", source)], input, environment, false, |_| Ok(()))
        .map(|(exit, out, ())| (exit, out))
}

/// Inspect the exact entry IR retained by the native build that we execute.
/// An independent EmitIr request can see different module boundaries.
pub fn run_project_with_ir(source: &str) -> Result<(i32, String, String), String> {
    run_project_files_with_ir(&[("Main.cinch", source)])
}

pub fn run_project_files_with_ir(files: &[(&str, &str)]) -> Result<(i32, String, String), String> {
    run_project_ir_at_scope(files, false)
}

fn read_program_ir(exe: &Path) -> Result<String, String> {
    let ir = exe.with_extension("ll");
    std::fs::read_to_string(&ir).map_err(|error| format!("{}: {error}", ir.display()))
}

pub fn run_project_ir_at_scope(files: &[(&str, &str)], whole: bool) -> Result<(i32, String, String), String> {
    run_project_build(files, b"", &[], whole, read_program_ir)
}

/// A single-file staged build normally uses the development profile.
/// Request release lowering explicitly and inspect the IR we actually link.
pub fn run_release_with_ir(source: &str) -> Result<(i32, String, String), String> {
    let files = [("Main.cinch", source)];
    let Some(frontend) = external_frontend::configured()? else {
        return run_project_ir_at_scope(&files, true);
    };
    importing_project(&files, |dir, entry| {
        let executable = dir.join("program");
        let opts = driver::DriverOptions { opt_level: Some(2), ..Default::default() };
        let mut request = external_frontend::options_request(Mode::Build, &opts)?;
        request.flags.push("--release".into());
        let code = external_frontend::drive_profile(
            &frontend, Mode::Build, dir, entry, Some(executable.clone()), &request,
        )?;
        inspect_and_run(code, &executable, b"", &[], read_program_ir)
    })
}

pub(crate) fn run_project_build<T>(
    files: &[(&str, &str)],
    input: &[u8],
    environment: &[(&str, &str)],
    whole: bool,
    inspect: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<(i32, String, T), String> {
    importing_project(files, |dir, entry| {
        let executable = dir.join("program");
        // Staged modular builds already pass --release at opt level 2.
        let code = if whole && external_frontend::configured()?.is_none() {
            let opts = driver::DriverOptions {
                lowering_scope: Some(cinch::interface::LoweringScope::Whole),
                ..Default::default()
            };
            super::drive_with_profile_opts(Mode::Build, StageMode::Refresh, dir, entry,
                Some(executable.clone()), &TargetProfile::native(), &opts)?
        } else {
            super::build_executable_with_profile(dir, entry, &executable, &TargetProfile::native())?
        };
        inspect_and_run(code, &executable, input, environment, inspect)
    })
}

fn inspect_and_run<T>(
    code: i32,
    executable: &Path,
    input: &[u8],
    environment: &[(&str, &str)],
    inspect: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<(i32, String, T), String> {
    if code != 0 {
        return Err(format!("building source project returned {code}"));
    }
    let artifact = inspect(executable)?;
    let mut command = Command::new(executable);
    command.env("CINCH_HEAP_LIMIT", "32M")
        .env("CINCH_RC_DEBUG", "1").env("CINCH_LEAK_CHECK", "1");
    command.envs(environment.iter().copied());
    let mut client = super::kafka_broker::BoundedClient::spawn(command)
        .map_err(|error| error.to_string())?;
    client.send(input).map_err(|error| error.to_string())?;
    client.close_input();
    let output = client.wait(std::time::Duration::from_secs(10))
        .map_err(|error| error.to_string())?;
    let code = output.status.code().ok_or("source project terminated without an exit code")?;
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    Ok((code, stdout, artifact))
}

pub fn run_source_objects(source: &str, objects: &[&str]) -> Result<i32, String> {
    match external_frontend::configured()? {
        Some(frontend) => run_linked_source(&frontend, source, &[], objects).map(|(code, _)| code),
        None => driver::run_source_objects(source, objects).map_err(|error| error.to_string()),
    }
}

fn required_path(name: &str) -> Result<PathBuf, String> {
    std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from)
        .ok_or_else(|| format!("{name} is required for the selected Cinch frontend"))
}

fn link_source_objects(
    frontend: &external_frontend::Frontend, dir: &Path, entry: &str, objects: &[&str], program: &Path,
) -> Result<(), String> {
    link_source_objects_with_runtime(frontend, dir, entry, objects, None, program)
}

fn link_source_objects_with_runtime(
    frontend: &external_frontend::Frontend,
    dir: &Path,
    entry: &str,
    objects: &[&str],
    runtime_override: Option<&Path>,
    program: &Path,
) -> Result<(), String> {
    let ir = dir.join("program.ll");
    let mut request = external_frontend::Request::default();
    request.discard_interfaces = true;
    external_frontend::drive_profile(frontend, Mode::EmitIr, dir, entry, Some(ir.clone()), &request)?;
    let runtime = match runtime_override {
        Some(path) => path.to_path_buf(),
        None => required_path("CINCH_TEST_RUNTIME_ARCHIVE")?,
    };
    let mut linker = Command::new(std::env::var_os("CINCH_CLANG").unwrap_or_else(|| "clang".into()));
    linker.arg(&ir).arg(required_path("CINCH_TEST_LIBRARY_OBJECT")?).args(objects)
        .arg(runtime).arg("-o").arg(program);
    if cfg!(target_os = "linux") {
        linker.args(["-ldl", "-lpthread", "-lm"]);
    }
    let linked = linker.output().map_err(|error| error.to_string())?;
    if !linked.status.success() {
        return Err(format!("clang failed for {}: {}", dir.display(), String::from_utf8_lossy(&linked.stderr)));
    }
    Ok(())
}

pub fn build_source_objects_with_runtime(
    source: &str,
    objects: &[&str],
    runtime_override: Option<&Path>,
    program: &Path,
) -> Result<(), String> {
    source_project("Main.cinch", source, |dir, entry| {
        match external_frontend::configured()? {
            Some(frontend) => link_source_objects_with_runtime(&frontend, dir, entry, objects, runtime_override, program),
            None => driver::build_source_objects(source, objects, program).map_err(|error| error.to_string()),
        }
    })
}

/// A runtime fault exits immediately, before the normal shutdown leak report.
pub fn expect_source_object_fault(source: &str, objects: &[&str], diagnostic: &str) -> Result<(), String> {
    expect_source_object_exit(source, objects, 71, diagnostic)
}

pub fn expect_source_object_exit(source: &str, objects: &[&str], code: i32, diagnostic: &str) -> Result<(), String> {
    source_project("Main.cinch", source, |dir, entry| {
        let program = dir.join("program");
        match external_frontend::configured()? {
            // The staged frontend can compile imports as separate objects.
            // Linking the entry IR alone would drop those dependencies.
            Some(frontend) if objects.is_empty() => {
                let mut request = external_frontend::Request::default();
                request.discard_interfaces = true;
                let status = external_frontend::drive_profile(
                    &frontend, Mode::Build, dir, entry, Some(program.clone()), &request,
                )?;
                if status != 0 {
                    return Err(format!("building fault fixture exited with {status}"));
                }
            }
            Some(frontend) => link_source_objects(&frontend, dir, entry, objects, &program)?,
            None => driver::build_source_objects(source, objects, &program).map_err(|error| error.to_string())?,
        }
        let output = Command::new(&program).env("CINCH_RC_DEBUG", "1").env("CINCH_LEAK_CHECK", "1")
            .output().map_err(|error| error.to_string())?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        if output.status.code() != Some(code) || !stderr.lines().any(|line| line == diagnostic) {
            return Err(format!("expected exit {code} with {diagnostic:?}, got {}: {stderr}", output.status));
        }
        Ok(())
    })
}

fn run_linked_source(
    frontend: &external_frontend::Frontend,
    source: &str,
    input: &[u8],
    objects: &[&str],
) -> Result<(i32, String), String> {
    source_project("Main.cinch", source, |dir, entry| {
        let program = dir.join("program");
        link_source_objects(frontend, dir, entry, objects, &program)?;
        let mut child = Command::new(&program)
            .env("CINCH_HEAP_LIMIT", "32M").env("CINCH_RC_DEBUG", "1").env("CINCH_LEAK_CHECK", "1")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
            .spawn().map_err(|error| error.to_string())?;
        let written = child.stdin.take().expect("piped stdin").write_all(input);
        let output = child.wait_with_output().map_err(|error| error.to_string())?;
        written.map_err(|error| error.to_string())?;
        let code = output.status.code().ok_or_else(|| format!("{} terminated without an exit code", program.display()))?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.matches("cinch-leak: live=0 immortal=0 leaked=0").count() != 1 {
            return Err(format!("runtime leak report for {}: {stderr}", program.display()));
        }
        Ok((code, String::from_utf8(output.stdout).map_err(|error| error.to_string())?))
    })
}
