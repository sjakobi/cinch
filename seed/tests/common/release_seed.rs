//! Explicit source-only seed selection, separate from admitted staged compilers.
use super::{DriverOptions, Mode, StageMode, TargetProfile};
use std::{env, path::{Path, PathBuf}, process::Command};
use std::sync::atomic::{AtomicU64, Ordering};

static RUN_ID: AtomicU64 = AtomicU64::new(0);

pub(super) fn configured() -> Result<Option<PathBuf>, String> {
    let Some(path) = env::var_os("CINCH_TEST_RELEASE_SEED") else { return Ok(None); };
    if path.is_empty() {
        return Err("CINCH_TEST_RELEASE_SEED must name an explicit executable".into());
    }
    for name in ["CINCH_TEST_COMPILER", "CINCH_TEST_INTERFACES", "CINCH_TEST_OBJECTS",
        "CINCH_TEST_STANDALONE", "CINCH_TEST_LIBRARY_OBJECT", "CINCH_TEST_LIBRARY_IR",
        "CINCH_TEST_LIBRARY_IR_SHA256"] {
        if env::var_os(name).is_some() {
            return Err(format!("release-seed source selection conflicts with staged selector {name}"));
        }
    }
    let path = PathBuf::from(path).canonicalize()
        .map_err(|error| format!("selected release seed: {error}"))?;
    if !path.is_file() { return Err("selected release seed is not a file".into()); }
    Ok(Some(path))
}

pub(super) fn drive(compiler: &Path, mode: Mode, stage: StageMode, dir: &Path,
    entry: &str, out: Option<PathBuf>, profile: &TargetProfile, opts: &DriverOptions,
) -> Result<i32, String> {
    if stage != StageMode::Refresh {
        return Err(format!("release seed CLI cannot select compile-time I/O mode {stage:?}"));
    }
    let linking = matches!(mode, Mode::Build | Mode::Run);
    let command = match mode {
        Mode::Check => "check", Mode::EmitIr => "emit-ir", Mode::Build | Mode::Run => "build",
        _ => return Err(format!("release seed source selector does not support mode {mode:?}")),
    };
    let native = TargetProfile::native();
    let native_default = profile.name == native.name && profile.triple == native.triple;
    if mode == Mode::Run && profile.triple != native.triple {
        return Err("release seed source selector cannot run a foreign target".into());
    }
    let expected = if native_default { native } else {
        cinch::driver::target_profile(&DriverOptions {
            target: Some(profile.triple.clone()), ..Default::default()
        }).map_err(|error| error.to_string())?
    };
    let TargetProfile { name, triple, os, arch, libc, os_version, word_size, endian,
        vector_shape, features, fuel, measure, allow_eval, artifact, required, jpl,
        rc_debug, reclaim, no_cpr, prim_verify, proof_cache, replay_only, runtime_dispatch, deny_todo,
    } = profile;
    let wasm_alias = expected.artifact == cinch::core::ArtifactProfile::CoreWasm
        && *name == TargetProfile::wasm32(expected.artifact).name;
    let mut lacking = Vec::new();
    for (field, same) in [
        ("name", *name == expected.name || wasm_alias),
        ("triple", *triple == expected.triple), ("os", *os == expected.os),
        ("arch", *arch == expected.arch), ("libc", *libc == expected.libc),
        ("os_version", *os_version == expected.os_version),
        ("word_size", *word_size == expected.word_size), ("endian", *endian == expected.endian),
        ("vector_shape", *vector_shape == expected.vector_shape),
        ("features", *features == expected.features), ("fuel", *fuel == expected.fuel),
        ("measure", *measure == expected.measure), ("allow_eval", *allow_eval == expected.allow_eval),
        ("artifact", *artifact == expected.artifact), ("required", *required == expected.required),
        ("jpl", *jpl == expected.jpl), ("rc_debug", *rc_debug == expected.rc_debug),
        ("deny_todo", *deny_todo == expected.deny_todo),
        ("reclaim", *reclaim == expected.reclaim), ("no_cpr", *no_cpr == expected.no_cpr),
        ("prim_verify", *prim_verify == expected.prim_verify),
        ("proof_cache", *proof_cache == expected.proof_cache),
        ("replay_only", *replay_only == expected.replay_only),
        ("runtime_dispatch", *runtime_dispatch == expected.runtime_dispatch),
    ] {
        if !same { lacking.push(field); }
    }
    if !lacking.is_empty() {
        return Err(format!("release seed CLI cannot express requested profile fields: {}", lacking.join(", ")));
    }
    if opts.target.as_ref().is_some_and(|target| target != triple) {
        return Err("release seed target option conflicts with the requested profile".into());
    }
    let DriverOptions {
        target: _, rebuild_store: _, runtime_archive, native_objects, opt_level,
        shared, object_roots, interface_package_only, interface_package_private,
        emit_modules, package_objects, lent_objects, native_words, print_link_plan,
        allow_raw_link, target_version, dump_core, core_out, core_only,
        max_simplifier_iterations, no_direct_dict_calls, known_ctor_computed, no_late_known_ctor,
        no_projection, no_saturate_partial, no_inline, no_contify, no_specialise_arguments,
        inline_model, case_of_case,
        no_stack_alloc, stack_frame_limit, escape_report, array_report, array_report_json,
        array_target, array_report_out, array_kernels_out, no_reclaim, prim_verify,
        proof_cache, replay_only, target_cpu_native,
        no_runtime_dispatch, per_module, no_query_cache, format, program_args, jpl, deny_todo, no_stdlib_discovery,
        dependency_checking, lowering_scope,
    } = opts;
    for (field, requested) in [
        ("runtime_archive outside executable build", !linking && runtime_archive.is_some()),
        ("native_objects outside executable build", !linking && !native_objects.is_empty()),
        ("opt_level outside executable build", !linking && opt_level.is_some()),
        ("shared", *shared), ("object_roots", !object_roots.is_empty()),
        ("interface_package_only", *interface_package_only),
        ("interface_package_private", interface_package_private.is_some()),
        ("emit_modules", !emit_modules.is_empty()), ("package_objects", !package_objects.is_empty()),
        ("lent_objects", !lent_objects.is_empty()), ("native_words", !native_words.is_empty()),
        ("print_link_plan", *print_link_plan), ("allow_raw_link", !allow_raw_link.is_empty()),
        ("target_version", target_version.is_some()), ("dump_core", dump_core.is_some()),
        ("core_out", core_out.is_some()), ("core_only", *core_only),
        ("max_simplifier_iterations", max_simplifier_iterations.is_some()),
        ("no_direct_dict_calls", *no_direct_dict_calls), ("known_ctor_computed", *known_ctor_computed),
        ("no_late_known_ctor", *no_late_known_ctor),
        ("no_projection", *no_projection), ("no_saturate_partial", *no_saturate_partial),
        ("no_inline", *no_inline), ("no_contify", *no_contify),
        ("no_specialise_arguments", *no_specialise_arguments), ("inline_model", inline_model.is_some()),
        ("case_of_case", *case_of_case),
        ("no_stack_alloc", *no_stack_alloc), ("stack_frame_limit", stack_frame_limit.is_some()),
        ("escape_report", *escape_report), ("array_report", *array_report),
        ("array_report_json", *array_report_json), ("array_target", array_target.is_some()),
        ("array_report_out", array_report_out.is_some()), ("array_kernels_out", array_kernels_out.is_some()),
        ("no_reclaim", *no_reclaim), ("prim_verify", prim_verify.is_some()),
        ("proof_cache", proof_cache.is_some()), ("replay_only", *replay_only),
        ("target_cpu_native", *target_cpu_native),
        ("no_runtime_dispatch", *no_runtime_dispatch), ("per_module", *per_module),
        ("no_query_cache", *no_query_cache),
        ("format", *format != cinch::driver::OutputFormat::Text),
        ("program_args outside run", mode != Mode::Run && !program_args.is_empty()),
        ("jpl", *jpl), ("deny_todo", *deny_todo), ("no_stdlib_discovery", *no_stdlib_discovery),
        ("lowering_scope", lowering_scope.is_some()),
    ] {
        if requested { lacking.push(field); }
    }
    if !lacking.is_empty() {
        return Err(format!("release seed source selector does not forward driver options: {}", lacking.join(", ")));
    }
    let dir = dir.canonicalize().map_err(|error| error.to_string())?;
    let entry = dir.join(entry).canonicalize().map_err(|error| error.to_string())?;
    if !entry.starts_with(&dir) { return Err("release seed entry leaves its project".into()); }
    let mut process = Command::new(compiler);
    process.current_dir(&dir).arg(command).arg(&entry);
    if *dependency_checking != cinch::driver::DependencyChecking::default() {
        process.args(["--dependency-checking", "source"]);
    }
    process.env("CINCH_BASE", env::var_os("CINCH_BASE")
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib").into_os_string()));
    process.env("CINCH_STDLIB", env::var_os("CINCH_STDLIB")
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib").into_os_string()));
    if !native_default { process.args(["--target", triple]); }
    if opts.rebuild_store { process.arg("--rebuild"); }
    let executable = match out {
        Some(path) => Some(if path.is_absolute() { path } else {
            env::current_dir().map_err(|error| error.to_string())?.join(path)
        }),
        None if mode == Mode::Run => Some(dir.join(format!(".release-seed-run-{}-{}",
            std::process::id(), RUN_ID.fetch_add(1, Ordering::Relaxed)))),
        None => None,
    };
    if let Some(path) = &executable { process.arg("-o").arg(path); }
    if linking {
        let explicit = env::var_os("CINCH_TEST_RUNTIME_ARCHIVE").map(PathBuf::from);
        let option = opts.runtime_archive.as_ref().map(|path| path.canonicalize())
            .transpose().map_err(|error| error.to_string())?;
        let explicit = explicit.map(|path| path.canonicalize())
            .transpose().map_err(|error| format!("selected source runtime: {error}"))?;
        if option.as_ref().zip(explicit.as_ref()).is_some_and(|(a, b)| a != b) {
            return Err("release seed runtime option conflicts with CINCH_TEST_RUNTIME_ARCHIVE".into());
        }
        let runtime = option.or(explicit)
            .ok_or("release seed builds require an explicit runtime archive, not its compiled checkout default")?;
        process.arg("--runtime-archive").arg(runtime);
        for object in &opts.native_objects {
            process.arg("--native-object").arg(object.canonicalize().map_err(|error| error.to_string())?);
        }
        if let Some(level) = opts.opt_level { process.arg("--opt-level").arg(level.to_string()); }
    }
    let output = process.output().map_err(|error| format!("release seed {command}: {error}"))?;
    if !output.status.success() {
        return Err(format!("release seed {command} {} failed ({}):\n{}{}", entry.display(), output.status,
            String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)));
    }
    if mode == Mode::Run {
        let mut program = Command::new(executable.ok_or("source run has no executable output")?);
        program.current_dir(&dir).args(&opts.program_args);
        for (name, value) in [("CINCH_HEAP_LIMIT", "32M"), ("CINCH_RC_DEBUG", "1"), ("CINCH_LEAK_CHECK", "1")] {
            if env::var_os(name).is_none() { program.env(name, value); }
        }
        return program.status().map_err(|error| format!("source executable: {error}"))?
            .code().ok_or("source executable terminated without an exit code".into());
    }
    Ok(0)
}
