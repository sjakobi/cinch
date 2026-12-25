mod build_targets;

use cinch_stage4::aarch64::compile_aarch64_parallel;
use cinch_stage4::ast_slab::*;
use cinch_stage4::check::check_and_lower_all;
use cinch_stage4::classes::{build_and_check_classes, check_for_codegen, elaborate_for_codegen};
use cinch_stage4::cpu_lex::lex_and_split_cpu;
use cinch_stage4::effects::check_and_lower_effects;
use cinch_stage4::elf_link::{build_elf64_aarch64_image, build_elf64_x86_64_image, write_elf_executable};
use cinch_stage4::ir_slab::lower_and_analyze_ir;
#[cfg(target_os = "macos")]
use cinch_stage4::macho_link::{
    build_macho_arm64_image, verify_native_execution_smoke, write_macho_executable, JitSlab,
};
use cinch_stage4::match_spec::analyze_matches_and_specialize;
#[cfg(target_os = "macos")]
use cinch_stage4::metal_gpu::MetalFrontendEngine;
use cinch_stage4::parser::{fnv1a, parse_all_decls_parallel};
use cinch_stage4::rewrite::extract_and_apply_rewrites;
use cinch_stage4::slab::{
    discover_stdlib_modules, ingest_memory_modules, ingest_source_slab_with_slice_size,
    init_stage4_threads, CPU_SLICE_BYTES, TARGET_SLICE_BYTES,
};
use cinch_stage4::verify::{verify_core_parallel, verify_ir_allocs_parallel};
use cinch_stage4::x86_64::compile_x86_64_parallel;
use std::path::PathBuf;
use std::time::Instant;

use cinch_stage4::target::TargetKind;
use cinch_stage4::parser::parse_all_decls_for_target;

fn requested_target(name: &str) -> TargetKind {
    TargetKind::parse(name).unwrap_or_else(|| {
        eprintln!("unsupported --target `{name}`");
        std::process::exit(2)
    })
}

/// Cache-wrap static C dependencies (`.a`, `.o`, `.c`) once per content hash into a
/// reusable sidecar dynamic library (`build/cache/c-deps-<hash>.dylib` / `.so`) so
/// every subsequent fast Cinch edit links in-process in milliseconds without re-running ld64/lld!
fn bundle_static_c_deps_sidecar(native_objs: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut dynamic_libs = Vec::new();
    // Auto-attach prebuilt `libcinchruntime.dylib` / `libcinchbase.dylib` when configured
    // via env (`CINCH_RUNTIME_DYLIB` / `CINCH_BASE_DYLIB`) so `--fast` links full stdlib/runtime!
    for env_var in ["CINCH_RUNTIME_DYLIB", "CINCH_BASE_DYLIB"] {
        if let Ok(p) = std::env::var(env_var) {
            let pb = PathBuf::from(p.trim());
            if pb.is_file() {
                let abs = pb.canonicalize().unwrap_or(pb);
                dynamic_libs.push(abs.to_string_lossy().into_owned());
            }
        }
    }
    if native_objs.is_empty() {
        return Ok(dynamic_libs);
    }
    let mut static_inputs: Vec<PathBuf> = Vec::new();
    for p in native_objs {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext == "dylib" || ext == "so" {
            let abs = p.canonicalize().unwrap_or_else(|_| p.clone());
            dynamic_libs.push(abs.to_string_lossy().into_owned());
        } else {
            static_inputs.push(p.clone());
        }
    }
    if static_inputs.is_empty() {
        return Ok(dynamic_libs);
    }

    // Content-hash all static inputs (FNV-1a 128-bit pair) for deterministic sidecar caching
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
    for p in &static_inputs {
        let bytes = std::fs::read(p)
            .map_err(|e| format!("read native-object {}: {e}", p.display()))?;
        for &b in p.to_string_lossy().as_bytes() {
            h1 = (h1 ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        for &b in &bytes {
            h1 = (h1 ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
            h2 = (h2.wrapping_add(b as u64 ^ 0x9e37_79b9_7f4a_7c15)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    let cache_dir = PathBuf::from("build/cache");
    std::fs::create_dir_all(&cache_dir)
        .map_err(|e| format!("mkdir {}: {e}", cache_dir.display()))?;
    let ext = if cfg!(target_os = "macos") { "dylib" } else { "so" };
    let sidecar = cache_dir.join(format!("c-deps-{h1:016x}{h2:016x}.{ext}"));
    if !sidecar.is_file() {
        let clang = std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_owned());
        let mut cmd = std::process::Command::new(&clang);
        cmd.arg("-shared");
        if cfg!(target_os = "macos") {
            cmd.arg("-undefined").arg("dynamic_lookup");
            for p in &static_inputs {
                if p.extension().and_then(|e| e.to_str()) == Some("a") {
                    cmd.arg("-Wl,-force_load").arg(p);
                } else {
                    cmd.arg(p);
                }
            }
        } else {
            cmd.arg("-Wl,--allow-shlib-undefined");
            for p in &static_inputs {
                if p.extension().and_then(|e| e.to_str()) == Some("a") {
                    cmd.arg("-Wl,--whole-archive").arg(p).arg("-Wl,--no-whole-archive");
                } else {
                    cmd.arg(p);
                }
            }
        }
        cmd.arg("-o").arg(&sidecar);
        let status = cmd
            .status()
            .map_err(|e| format!("launch {clang} for C sidecar: {e}"))?;
        if !status.success() {
            return Err(format!(
                "bundling static C dependencies into {} failed with {status}",
                sidecar.display()
            ));
        }
    }
    let abs = sidecar.canonicalize().unwrap_or(sidecar);
    dynamic_libs.push(abs.to_string_lossy().into_owned());
    Ok(dynamic_libs)
}

fn collect_input_modules(inputs: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut mod_paths: Vec<(String, PathBuf)> = Vec::new();
    for inp in inputs {
        if inp.is_dir() {
            let discovered = discover_stdlib_modules(inp).unwrap_or_else(|e| {
                eprintln!("discover {}: {e}", inp.display());
                std::process::exit(1);
            });
            mod_paths.extend(discovered);
        } else {
            let name = inp
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("main")
                .to_owned();
            mod_paths.push((name, inp.clone()));
        }
    }
    mod_paths
}

fn run_build_subcommand(args: &[String]) {
    let t0 = Instant::now();
    let mut out_path: Option<PathBuf> = None;
    let mut target_opt: Option<String> = None;
    let mut opt_level: u8 = 0;
    let mut llvm_daemon_sock: Option<PathBuf> = None;
    let mut inputs: Vec<PathBuf> = Vec::new();
    let mut native_objs: Vec<PathBuf> = Vec::new();
    let mut i = 2usize;
    while i < args.len() {
        if (args[i] == "-o" || args[i] == "--out") && i + 1 < args.len() {
            out_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--target" && i + 1 < args.len() {
            target_opt = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--opt-level" && i + 1 < args.len() {
            opt_level = args[i + 1].parse::<u8>().unwrap_or(0);
            i += 2;
        } else if args[i] == "--release" || args[i] == "-O2" {
            opt_level = 2;
            i += 1;
        } else if args[i] == "-O3" {
            opt_level = 3;
            i += 1;
        } else if args[i] == "--llvm-daemon-sock" && i + 1 < args.len() {
            llvm_daemon_sock = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--native-object" && i + 1 < args.len() {
            native_objs.push(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--fast" || args[i] == "--incremental" {
            i += 1;
        } else {
            inputs.push(PathBuf::from(&args[i]));
            i += 1;
        }
    }
    if inputs.is_empty() {
        eprintln!(
            "usage: cinch-stage4 build <file.cinch | dir>... [-o <out_exe>] [--opt-level 0|1|2|3|--release] [--native-object <lib.a|.o|.dylib>]"
        );
        std::process::exit(2);
    }
    let out_path = out_path.unwrap_or_else(|| {
        let stem = inputs[0]
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("a.out");
        PathBuf::from(stem)
    });
    let extra_dylibs = bundle_static_c_deps_sidecar(&native_objs).unwrap_or_else(|e| {
        eprintln!("cinch build --fast: {e}");
        std::process::exit(1);
    });
    let mod_paths = collect_input_modules(&inputs);
    let target = target_opt.as_deref().map(requested_target).unwrap_or_else(TargetKind::host_default);
    let (slab, tok) = cinch_stage4::slab::imports::load(&mod_paths, target).unwrap_or_else(|e| {
        eprintln!("ingest: {e}");
        std::process::exit(1);
    });
    if target == TargetKind::LinuxArm64 && opt_level < 2 {
        eprintln!("linux-arm64 is unavailable for native build");
        std::process::exit(2);
    }
    let ast = parse_all_decls_for_target(&tok, target);
    if ast.error_count > 0 {
        eprintln!("parse failed with {} error(s)", ast.error_count);
        std::process::exit(1);
    }
    let (hdr, core) = check_for_codegen(&slab, &tok, &ast);
    core.validate_byte_literals(&slab, &tok).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let mut ir = cinch_stage4::ir_slab::lower_and_analyze_ir_with_src(&core, slab.bytes.as_slice());
    let entry = build_targets::select(
        &mut ir, hdr.defs.len(), fnv1a(b"main"), mod_paths.len(), &slab, &tok,
    ).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    // Release path (`--opt-level 2|3` / `--release`): stream compact binary `IRSLAB1`
    // directly into `cinch-llvm-daemon` (or piped zero-disk-`.ll` clang fallback).
    if opt_level >= 2 {
        let entry_idx = ir
            .fns
            .iter()
            .rposition(|f| f.def_id == entry)
            .unwrap_or_else(|| {
                eprintln!("missing `main` entrypoint");
                std::process::exit(1);
            }) as u32;
        let (exe_bytes, used_daemon) = cinch_stage4::daemon_bridge::compile_ir_slab_release(
            &ir,
            entry_idx,
            opt_level,
            llvm_daemon_sock.as_deref(),
        )
        .unwrap_or_else(|e| {
            eprintln!("cinch-stage4 build -O{opt_level} (IRSLAB1): {e}");
            std::process::exit(1);
        });
        std::fs::write(&out_path, &exe_bytes).unwrap_or_else(|e| {
            eprintln!("write {}: {e}", out_path.display());
            std::process::exit(1);
        });
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&out_path, std::fs::Permissions::from_mode(0o755));
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        let mode = if used_daemon { "cinch-llvm-daemon" } else { "piped-llvm-fallback" };
        println!(
            "built {} [IRSLAB1 -O{opt_level} via {mode}] ({} mods, {} fns, {} B) in {:.2} ms",
            out_path.display(),
            slab.files.len(),
            ir.fns.len(),
            exe_bytes.len(),
            ms
        );
        return;
    }

    if target == TargetKind::LinuxX86_64 {
        let code = cinch_stage4::x86_64::compile_x86_64_standalone(&ir, hdr.defs.len());
        let main_fn = code
            .fns
            .iter()
            .rev()
            .find(|f| f.def_id == entry)
            .unwrap_or_else(|| {
                eprintln!("missing `main` entrypoint");
                std::process::exit(1);
            });
        let (img, stats) = cinch_stage4::elf_link::build_standalone_elf64_x86_64_image(
            &code,
            &ir.rodata,
            main_fn.byte_offset,
        );
        let stats = cinch_stage4::elf_link::write_elf_executable(&img, stats, &out_path).unwrap_or_else(|e| {
            eprintln!("write {}: {e}", out_path.display());
            std::process::exit(1);
        });
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        println!(
            "built {} [linux-x86_64 ELF64] ({} mods, {} fns, {} B) in {:.2} ms",
            out_path.display(),
            slab.files.len(),
            code.fns.len(),
            stats.total_bytes,
            ms
        );
        return;
    }

    #[cfg(target_os = "macos")]
    {
        let code = compile_aarch64_parallel(&ir, hdr.defs.len());
        let main_fn = code
            .fns
            .iter()
            .rev()
            .find(|f| f.def_id == entry)
            .unwrap_or_else(|| {
                eprintln!("missing `main` entrypoint");
                std::process::exit(1);
            });
        let ident = out_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("cinch.out");
        let (img, stats) = cinch_stage4::macho_link::build_standalone_macho_arm64_with_dylibs(
            &code,
            &ir.rodata,
            main_fn.word_offset,
            ident,
            &extra_dylibs,
        );
        let (stats, dirty_pages, used_inc) =
            cinch_stage4::macho_link::write_macho_image_incremental(&img, stats, &out_path)
                .unwrap_or_else(|e| {
                    eprintln!("write {}: {e}", out_path.display());
                    std::process::exit(1);
                });
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        if used_inc {
            println!(
                "built {} ({} mods, {} fns, {} B, incremental {} dirty pages) in {:.2} ms",
                out_path.display(),
                slab.files.len(),
                code.fns.len(),
                stats.total_bytes,
                dirty_pages,
                ms
            );
        } else {
            println!(
                "built {} ({} mods, {} fns, {} B) in {:.2} ms",
                out_path.display(),
                slab.files.len(),
                code.fns.len(),
                stats.total_bytes,
                ms
            );
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (hdr, ir, entry, out_path, t0, extra_dylibs);
        eprintln!("build subcommand standalone runtime is currently macOS arm64");
        std::process::exit(1);
    }
}

fn run_run_subcommand(args: &[String]) {
    let mut inputs: Vec<PathBuf> = Vec::new();
    let mut native_objs: Vec<PathBuf> = Vec::new();
    let mut prog_args: Vec<String> = Vec::new();
    let mut i = 2usize;
    let mut in_prog_args = false;
    while i < args.len() {
        if in_prog_args {
            prog_args.push(args[i].clone());
            i += 1;
            continue;
        }
        if args[i] == "--" {
            in_prog_args = true;
            i += 1;
        } else if args[i] == "--native-object" && i + 1 < args.len() {
            native_objs.push(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--fast" {
            i += 1;
        } else if inputs.is_empty() {
            inputs.push(PathBuf::from(&args[i]));
            i += 1;
        } else {
            // Arguments after the entry file are forwarded to the program (`cinch run` convention)
            prog_args.push(args[i].clone());
            i += 1;
        }
    }
    if inputs.is_empty() {
        eprintln!(
            "usage: cinch-stage4 run <file.cinch | dir> [--native-object <lib>] [-- <args>...]"
        );
        std::process::exit(2);
    }
    let extra_dylibs = bundle_static_c_deps_sidecar(&native_objs).unwrap_or_else(|e| {
        eprintln!("cinch run --fast: {e}");
        std::process::exit(1);
    });
    let mod_paths = collect_input_modules(&inputs);
    let target = TargetKind::host_default();
    let (slab, tok) = cinch_stage4::slab::imports::load(&mod_paths, target).unwrap_or_else(|e| {
        eprintln!("ingest: {e}");
        std::process::exit(1);
    });
    let ast = parse_all_decls_parallel(&tok);
    if ast.error_count > 0 {
        eprintln!("parse failed with {} error(s)", ast.error_count);
        std::process::exit(1);
    }
    let (hdr, core) = check_for_codegen(&slab, &tok, &ast);
    core.validate_byte_literals(&slab, &tok).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let mut ir = cinch_stage4::ir_slab::lower_and_analyze_ir_with_src(&core, slab.bytes.as_slice());
    let entry = build_targets::select(
        &mut ir, hdr.defs.len(), fnv1a(b"main"), mod_paths.len(), &slab, &tok,
    ).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        use cinch_stage4::aarch64::RELOC_BL26_RT;
        use cinch_stage4::runtime_abi::{RT_CLI_ARGC, RT_CLI_ARGV, RT_SYS_EXIT};

        let code = compile_aarch64_parallel(&ir, hdr.defs.len());
        let main_fn = code
            .fns
            .iter()
            .rev()
            .find(|f| f.def_id == entry)
            .unwrap_or_else(|| {
                eprintln!("missing `main` entrypoint");
                std::process::exit(1);
            });

        // Fast path: in-process `MAP_JIT` execution (zero disk I/O, zero codesign, sub-ms!)
        // when no CLI args / external dylibs / process-exit intrinsics are required.
        let needs_process = !prog_args.is_empty()
            || !extra_dylibs.is_empty()
            || code.relocs.iter().any(|r| {
                r.kind == RELOC_BL26_RT
                    && matches!(r.target_id as u16, RT_CLI_ARGC | RT_CLI_ARGV | RT_SYS_EXIT)
            });

        if !needs_process {
            if let Ok(jit) = cinch_stage4::macho_link::JitSlab::from_code_slab(&code, &ir.rodata) {
                let rc = unsafe { jit.fn0_i64(main_fn.word_offset)() };
                std::process::exit((rc & 0xff) as i32);
            }
        }

        // Fallback for CLI args / dylibs / `sys-exit`: emit signed Mach-O into temp file and exec.
        let pid = std::process::id();
        let tmp_bin = std::env::temp_dir().join(format!("cinch-fast-run-{pid}"));
        let (img, stats) = cinch_stage4::macho_link::build_standalone_macho_arm64_with_dylibs(
            &code,
            &ir.rodata,
            main_fn.word_offset,
            "cinch.fast.run",
            &extra_dylibs,
        );
        let _ = cinch_stage4::macho_link::write_macho_image(&img, stats, &tmp_bin).unwrap_or_else(|e| {
            eprintln!("write {}: {e}", tmp_bin.display());
            std::process::exit(1);
        });
        let status = std::process::Command::new(&tmp_bin)
            .args(&prog_args)
            .status()
            .unwrap_or_else(|e| {
                let _ = std::fs::remove_file(&tmp_bin);
                eprintln!("exec {}: {e}", tmp_bin.display());
                std::process::exit(1);
            });
        let _ = std::fs::remove_file(&tmp_bin);
        std::process::exit(status.code().unwrap_or(1));
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        let _ = (hdr, ir, entry, prog_args, extra_dylibs);
        eprintln!("run --fast standalone runtime is currently macOS arm64");
        std::process::exit(1);
    }
}

fn run_serve_subcommand(args: &[String]) {
    let mut sock = cinch_stage4::daemon_bridge::default_frontend_socket_path();
    let mut prelude_dir: Option<PathBuf> = None;
    let mut i = 2usize;
    while i < args.len() {
        if args[i] == "--socket" && i + 1 < args.len() {
            sock = PathBuf::from(&args[i + 1]);
            i += 2;
        } else if args[i] == "--prelude" && i + 1 < args.len() {
            prelude_dir = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else {
            i += 1;
        }
    }
    if prelude_dir.is_none() {
        let default_prelude = PathBuf::from("packages/stdlib");
        if default_prelude.is_dir() {
            prelude_dir = Some(default_prelude);
        }
    }
    eprintln!("cinch-stage4 serve: listening on {}", sock.display());
    if let Err(e) = cinch_stage4::daemon_bridge::run_stage4_frontend_daemon(prelude_dir.as_deref(), &sock) {
        eprintln!("cinch-stage4 serve: {e}");
        std::process::exit(1);
    }
}

fn run_test_subcommand(args: &[String]) {
    let mut filter: Option<String> = None;
    let mut inputs: Vec<PathBuf> = Vec::new();
    let mut i = 2usize;
    while i < args.len() {
        if (args[i] == "--filter" || args[i] == "-f") && i + 1 < args.len() {
            filter = Some(args[i + 1].clone());
            i += 2;
        } else if args[i] == "--fast" {
            i += 1;
        } else {
            inputs.push(PathBuf::from(&args[i]));
            i += 1;
        }
    }
    if inputs.is_empty() {
        eprintln!("usage: cinch-stage4 test <file.cinch | dir>... [--filter <substr>]");
        std::process::exit(2);
    }
    match cinch_stage4::fast_test::run_fast_tests_jit(&inputs, filter.as_deref()) {
        Ok(rep) => {
            for r in &rep.results {
                let st = if r.passed { "PASS" } else { "FAIL" };
                println!("  [{st}] {} ({:.1} us)", r.name, r.elapsed_us);
            }
            println!(
                "cinch test --fast [MAP_JIT]: {} passed, {} failed (compile={:.2} ms, exec={:.3} ms)",
                rep.passed, rep.failed, rep.compile_ms, rep.exec_ms
            );
            std::process::exit(if rep.failed == 0 { 0 } else { 1 });
        }
        Err(e) => {
            eprintln!("cinch test --fast: {e}");
            std::process::exit(1);
        }
    }
}

fn run_meta_jit_subcommand(args: &[String]) {
    if args.len() < 4 {
        eprintln!("usage: cinch-stage4 meta-jit <file.cinch> <fn_name> [arg0 [arg1]]");
        std::process::exit(2);
    }
    let src = std::fs::read_to_string(&args[2]).unwrap_or_else(|e| {
        eprintln!("read {}: {e}", args[2]);
        std::process::exit(1);
    });
    let fn_name = &args[3];
    let fn_args: Vec<i64> = args[4..]
        .iter()
        .map(|s| s.parse::<i64>().unwrap_or(0))
        .collect();
    match cinch_stage4::fast_test::eval_meta_fn_jit(&src, fn_name, &fn_args) {
        Ok(v) => println!("{v}"),
        Err(e) => {
            eprintln!("cinch-stage4 meta-jit: {e}");
            std::process::exit(1);
        }
    }
}

fn main() {
    let t_total = Instant::now();
    init_stage4_threads();

    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("build") {
        run_build_subcommand(&args);
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("run") {
        run_run_subcommand(&args);
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("test") {
        run_test_subcommand(&args);
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("meta-jit") {
        run_meta_jit_subcommand(&args);
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("serve") {
        run_serve_subcommand(&args);
        return;
    }
    let prelude_dir = args
        .get(1)
        .filter(|s| !s.starts_with('-'))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("packages/stdlib"));
    let run_gpu = args.iter().any(|a| a == "--gpu-bench");
    let target = args
        .iter()
        .skip_while(|a| *a != "--target")
        .nth(1)
        .map(|s| requested_target(s))
        .unwrap_or_else(TargetKind::host_default);
    let emit_macho = args
        .iter()
        .skip_while(|a| *a != "--emit-macho")
        .nth(1)
        .map(PathBuf::from);
    let emit_elf = args
        .iter()
        .skip_while(|a| *a != "--emit-elf")
        .nth(1)
        .map(PathBuf::from);

    // 1. Discover + multi-core mmap/pread ingest
    let t_disc = Instant::now();
    let modules = discover_stdlib_modules(&prelude_dir).expect("discover stdlib modules");
    let disc_ms = t_disc.elapsed().as_secs_f64() * 1000.0;

    let t_ingest = Instant::now();
    let slice_sz = if run_gpu { TARGET_SLICE_BYTES } else { CPU_SLICE_BYTES };
    let slab = ingest_source_slab_with_slice_size(&modules, slice_sz).expect("ingest source slab");
    let ingest_ms = t_ingest.elapsed().as_secs_f64() * 1000.0;

    // 2. Multi-core CPU SoA lex + decl-split
    let t_cpu = Instant::now();
    let cpu = lex_and_split_cpu(&slab);
    let cpu_total_ms = t_cpu.elapsed().as_secs_f64() * 1000.0;

    // 2B. Parallel flat SoA AST parse
    let t_parse = Instant::now();
    let ast = parse_all_decls_for_target(&cpu, target);
    let ast_total_ms = t_parse.elapsed().as_secs_f64() * 1000.0;

    // 3. Header-first resolver, HM + ownership/effect checker & flat CoreSlab
    let t_check = Instant::now();
    let (mut hdr, mut core) = check_and_lower_all(&slab, &cpu, &ast);
    let check_total_ms = t_check.elapsed().as_secs_f64() * 1000.0;

    // 3B/3C/3D. Typeclasses/coherence/fundeps/Represent, Effect rows/handlers, Maranget match/spec!
    let t_sem = Instant::now();
    let (mut cslab, mslab) = rayon::join(
        || build_and_check_classes(&cpu, &ast, &hdr),
        || analyze_matches_and_specialize(&cpu, &ast, &hdr, &core),
    );
    elaborate_for_codegen(&mut cslab, &mut hdr, &mut core);
    let eslab = check_and_lower_effects(&cpu, &ast, &hdr, &mut core);
    let rwslab = extract_and_apply_rewrites(&cpu, &ast, &hdr, &mut core);
    let sem_total_ms = t_sem.elapsed().as_secs_f64() * 1000.0;

    let frontend_ms =
        disc_ms + ingest_ms + cpu_total_ms + ast_total_ms + check_total_ms + sem_total_ms;

    let mut n_vals = 0usize;
    let mut n_sigs = 0usize;
    let mut n_data = 0usize;
    let mut n_imp = 0usize;
    let mut n_proof = 0usize;
    for m in &ast.decl_metas {
        match m.decl_tag {
            AST_DECL_VAL_DEF => n_vals += 1,
            AST_DECL_VAL_SIG => n_sigs += 1,
            AST_DECL_DATA | AST_DECL_RECORD | AST_DECL_CODATA => n_data += 1,
            AST_DECL_IMPORT => n_imp += 1,
            AST_DECL_PROOF
            | AST_DECL_SPEC
            | AST_DECL_LAW
            | AST_DECL_REWRITE => n_proof += 1,
            _ => {}
        }
    }

    println!("=== Stage 4 Pipeline Benchmark [{}] ===", target.label());
    println!(
        "Corpus:              {} modules, {:.2} MB -> {} tokens, {} decls -> {} AST nodes ({} extra)",
        slab.files.len(),
        slab.used_bytes as f64 / (1024.0 * 1024.0),
        cpu.kind.len(),
        cpu.decls.len(),
        ast.tag.len(),
        ast.extra.len()
    );
    println!(
        "Parsed breakdown:    val_def={n_vals} val_sig={n_sigs} data/rec={n_data} imports={n_imp} proof/spec={n_proof} errors={}",
        ast.error_count
    );
    println!("Discover manifest:   {:6.2} ms", disc_ms);
    println!("Multi-core ingest:   {:6.2} ms", ingest_ms);
    println!(
        "Multi-core lex+decl: {:6.2} ms  (lex={:.2}, decl+hash={:.2})",
        cpu_total_ms, cpu.lex_ms, cpu.decl_ms
    );
    println!(
        "Multi-core SoA parse:{:6.2} ms  (parse={:.2}, rebase+merge={:.2})",
        ast_total_ms, ast.parse_ms, ast.merge_ms
    );
    println!(
        "Multi-core check:    {:6.2} ms  (wave0_hdr={:.2}, wave1_check={:.2}, merge={:.2})",
        check_total_ms, core.header_ms, core.check_ms, core.merge_ms
    );
    println!(
        "CoreSlab output:     {} global defs, {} types, {} fns -> {} Core nodes (resolved={} unifs={} own_err={})",
        hdr.defs.len(),
        hdr.global_types.tag.len(),
        core.fns.len(),
        core.tag.len(),
        core.total_resolved_refs,
        core.total_unifications,
        core.ownership_violations
    );
    println!(
        "Typeclass/Eff/Match: {:6.2} ms  (cls={:.2}+{:.2}, eff={:.2}, adt+match+spec={:.2}+{:.2}+{:.2})",
        sem_total_ms,
        cslab.build_ms,
        cslab.elaborate_ms,
        eslab.total_ms,
        mslab.adt_ms,
        mslab.match_ms,
        mslab.spec_ms
    );
    println!(
        "  Classes/Represent: {} classes, {} insts, {} fundeps, {} tf_eqs, {} coercions (devirt={}, dicts={}, coh_err={})",
        cslab.classes.len(),
        cslab.instances.len(),
        cslab.fundeps.len(),
        cslab.type_family_eqs.len(),
        cslab.represent_coercions.len(),
        cslab.static_devirt_calls,
        cslab.dicts_elaborated,
        cslab.coherence_errors.len()
    );
    println!(
        "  Effects/Handlers:  {} effects, {} ops, {} performs, {} handlers (tail={}, abort={}, pure_fns={}, eff_err={})",
        eslab.effects.len(),
        eslab.ops.len(),
        eslab.performs_lowered,
        eslab.handler_sites.len(),
        eslab.tail_resumptive_handlers,
        eslab.abortive_handlers,
        eslab.pure_fns,
        eslab.violations.len()
    );
    println!(
        "  Match/Monomorph:   {} ADTs, {} ctors, {} cases ({} nested, {} dt_nodes), {} poly_fns -> {} specs",
        mslab.adts.len(),
        mslab.ctors.len(),
        mslab.cases_checked,
        mslab.nested_cases,
        mslab.decision_nodes.len(),
        mslab.polymorphic_fns,
        mslab.specializations.len()
    );
    println!(
        "  Rewrite/Simplify:  {} #[rewrite] rules -> {} user + {} algebraic rewrites ({:.2}+{:.2} ms)",
        rwslab.rules_indexed,
        rwslab.user_rewrites_applied,
        rwslab.algebraic_rewrites_applied,
        rwslab.extract_ms,
        rwslab.apply_ms
    );
    // 4+5. Overlap ALL Core verification (122/122 bv_decide proofs + totality)
    //      with IrSlab lowering + native codegen + in-process linking!
    let print_verify = |ir: &cinch_stage4::ir_slab::IrSlab,
                        ir_ms: f64,
                        vslab: &cinch_stage4::verify::VerifySlab| {
        println!(
            "Multi-core IrSlab:   {:6.2} ms  (lower={:.2}, bitvec_rc_dce={:.2}, merge={:.2})",
            ir_ms, ir.lower_ms, ir.dataflow_ms, ir.merge_ms
        );
        println!(
            "IrSlab output:       {} fns -> {} IR insts (rc_dups={} rc_drops={} dce_eliminated={})",
            ir.fns.len(),
            ir.op.len(),
            ir.total_rc_dups,
            ir.total_rc_drops,
            ir.total_dce_removed
        );
        println!(
            "Parallel Verify:     {:6.2} ms  ({} proofs, {} bv_decide: {} proved_live + {} cache_hits; {} fip/alloc)",
            vslab.total_ms,
            vslab.proofs_verified,
            vslab.bv_obligations_checked,
            vslab.bv_proved_live,
            vslab.bv_cache_hits,
            vslab.fip_alloc_fns_checked
        );
    };
    match target {
        TargetKind::MacosArm64 => {
            let t_be = Instant::now();
            let ((ir, ir_ms, code, cg_ms), mut vslab) = rayon::join(
                || {
                    let ti = Instant::now();
                    let ir = lower_and_analyze_ir(&core);
                    let ir_ms = ti.elapsed().as_secs_f64() * 1000.0;
                    let tc = Instant::now();
                    let code = compile_aarch64_parallel(&ir, hdr.defs.len());
                    let cg_ms = tc.elapsed().as_secs_f64() * 1000.0;
                    (ir, ir_ms, code, cg_ms)
                },
                || verify_core_parallel(&slab, &cpu, &ast, &hdr, &core),
            );
            verify_ir_allocs_parallel(&cpu, &ast, &core, &ir, &mut vslab);
            let be_ms = t_be.elapsed().as_secs_f64() * 1000.0;
            print_verify(&ir, ir_ms, &vslab);
            println!(
                "Direct AArch64 CG:   {:6.2} ms  (encode={:.2}, merge+reloc={:.2}, overlapped_be+v={:.2}) -> {} fns, {:.2} MB ARM64 ({} bl resolved)",
                cg_ms,
                code.codegen_ms,
                code.merge_reloc_ms,
                be_ms,
                code.fns.len(),
                (code.words.len() * 4) as f64 / (1024.0 * 1024.0),
                code.resolved_bl_count
            );
            #[cfg(target_os = "macos")]
            {
                let jit = JitSlab::from_words(&code.words).expect("MAP_JIT load");
                let t_m = Instant::now();
                let (m_img, m_st) = build_macho_arm64_image(&code.words, None, "cinch.stdlib.stage4");
                let m_ms = t_m.elapsed().as_secs_f64() * 1000.0;
                if let Some(ref p) = emit_macho {
                    let st = write_macho_executable(&code, None, p, "cinch.stdlib.stage4")
                        .expect("write Mach-O");
                    println!("Mach-O disk write:   {:6.2} ms -> {}", st.write_ms, p.display());
                }
                println!(
                    "In-proc MAP_JIT:     {:6.2} ms  ({:.2} MB RX executable slab)",
                    jit.load_ms,
                    jit.byte_len() as f64 / (1024.0 * 1024.0)
                );
                println!(
                    "In-proc Mach-O+SHA:  {:6.2} ms  (layout={:.2}, hw_sha256_sign={:.2}, {} pages -> {:.2} MB signed arm64)",
                    m_ms,
                    m_st.layout_ms,
                    m_st.sign_ms,
                    m_st.num_cs_pages,
                    m_img.len() as f64 / (1024.0 * 1024.0)
                );
                println!("TOTAL COLD (MAP_JIT):{:6.2} ms  (budget: 70.00 ms)", frontend_ms + be_ms + jit.load_ms);
                println!("TOTAL COLD (Mach-O): {:6.2} ms  (budget: 70.00 ms)", frontend_ms + be_ms + m_ms);
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = emit_macho;
                println!("TOTAL COLD (AArch64):{:6.2} ms  (budget: 70.00 ms)", frontend_ms + be_ms);
            }
        }
        TargetKind::LinuxX86_64 => {
            let t_be = Instant::now();
            let ((ir, ir_ms, code, cg_ms, elf_img, elf_st, elf_ms), mut vslab) = rayon::join(
                || {
                    let ti = Instant::now();
                    let ir = lower_and_analyze_ir(&core);
                    let ir_ms = ti.elapsed().as_secs_f64() * 1000.0;
                    let tc = Instant::now();
                    let code = compile_x86_64_parallel(&ir, hdr.defs.len());
                    let cg_ms = tc.elapsed().as_secs_f64() * 1000.0;
                    let te = Instant::now();
                    let (elf_img, elf_st) = build_elf64_x86_64_image(&code.bytes, None);
                    let elf_ms = te.elapsed().as_secs_f64() * 1000.0;
                    (ir, ir_ms, code, cg_ms, elf_img, elf_st, elf_ms)
                },
                || verify_core_parallel(&slab, &cpu, &ast, &hdr, &core),
            );
            verify_ir_allocs_parallel(&cpu, &ast, &core, &ir, &mut vslab);
            let be_ms = t_be.elapsed().as_secs_f64() * 1000.0;
            print_verify(&ir, ir_ms, &vslab);
            println!(
                "Direct x86_64 CG:    {:6.2} ms  (encode={:.2}, merge+reloc={:.2}, overlapped_be+v={:.2}) -> {} fns, {:.2} MB x86_64 ({} calls resolved)",
                cg_ms,
                code.codegen_ms,
                code.merge_reloc_ms,
                be_ms,
                code.fns.len(),
                code.bytes.len() as f64 / (1024.0 * 1024.0),
                code.resolved_call_count
            );
            if let Some(ref p) = emit_elf {
                let st = write_elf_executable(&elf_img, elf_st, p).expect("write ELF64");
                println!("ELF64 disk write:    {:6.2} ms -> {}", st.write_ms, p.display());
            }
            println!(
                "In-proc ELF64 link:  {:6.2} ms  (zero codesign! -> {:.2} MB x86_64 ELF64)",
                elf_ms,
                elf_img.len() as f64 / (1024.0 * 1024.0)
            );
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            {
                let jit = cinch_stage4::elf_link::LinuxJitSlab::from_bytes(&code.bytes).expect("Linux JIT");
                println!(
                    "In-proc Linux JIT:   {:6.2} ms  ({:.2} MB RX executable slab)",
                    jit.load_ms,
                    jit.byte_len() as f64 / (1024.0 * 1024.0)
                );
                println!("TOTAL COLD (JIT):    {:6.2} ms  (budget: 70.00 ms)", frontend_ms + be_ms + jit.load_ms);
            }
            println!("TOTAL COLD (ELF64):  {:6.2} ms  (budget: 70.00 ms)", frontend_ms + be_ms);
        }
        TargetKind::LinuxArm64 => {
            let t_be = Instant::now();
            let ((ir, ir_ms, code, cg_ms, elf_img, elf_st, elf_ms), mut vslab) = rayon::join(
                || {
                    let ti = Instant::now();
                    let ir = lower_and_analyze_ir(&core);
                    let ir_ms = ti.elapsed().as_secs_f64() * 1000.0;
                    let tc = Instant::now();
                    let code = compile_aarch64_parallel(&ir, hdr.defs.len());
                    let cg_ms = tc.elapsed().as_secs_f64() * 1000.0;
                    let te = Instant::now();
                    let (elf_img, elf_st) = build_elf64_aarch64_image(&code.words, None);
                    let elf_ms = te.elapsed().as_secs_f64() * 1000.0;
                    (ir, ir_ms, code, cg_ms, elf_img, elf_st, elf_ms)
                },
                || verify_core_parallel(&slab, &cpu, &ast, &hdr, &core),
            );
            verify_ir_allocs_parallel(&cpu, &ast, &core, &ir, &mut vslab);
            let be_ms = t_be.elapsed().as_secs_f64() * 1000.0;
            print_verify(&ir, ir_ms, &vslab);
            println!(
                "Direct AArch64 CG:   {:6.2} ms  (encode={:.2}, merge+reloc={:.2}, overlapped_be+v={:.2}) -> {} fns, {:.2} MB ARM64 ({} bl resolved)",
                cg_ms,
                code.codegen_ms,
                code.merge_reloc_ms,
                be_ms,
                code.fns.len(),
                (code.words.len() * 4) as f64 / (1024.0 * 1024.0),
                code.resolved_bl_count
            );
            if let Some(ref p) = emit_elf {
                let st = write_elf_executable(&elf_img, elf_st, p).expect("write ELF64");
                println!("ELF64 disk write:    {:6.2} ms -> {}", st.write_ms, p.display());
            }
            println!(
                "In-proc ELF64 link:  {:6.2} ms  (zero codesign! -> {:.2} MB aarch64 ELF64)",
                elf_ms,
                elf_img.len() as f64 / (1024.0 * 1024.0)
            );
            println!("TOTAL COLD (ELF64):  {:6.2} ms  (budget: 70.00 ms)", frontend_ms + be_ms);
        }
    }

    // Native host E2E recursive Cinch compile + execute verification!
    let e2e_src = "\
double : Int -> Int
double x = x + x

compute : Int -> Int
compute n = if n < 10 then double (n + 5) else n * 3 + 1

fib : Int -> Int
fib n = if n < 2 then n else fib (n - 1) + fib (n - 2)

main : Int
main = fib 10 + compute 7
";
    let t_e2e = Instant::now();
    let e2e_slab = ingest_memory_modules(&[("main", e2e_src)]).expect("e2e ingest");
    let e2e_tok = lex_and_split_cpu(&e2e_slab);
    let e2e_ast = parse_all_decls_parallel(&e2e_tok);
    let (e2e_hdr, e2e_core) = check_and_lower_all(&e2e_slab, &e2e_tok, &e2e_ast);
    let e2e_ir = lower_and_analyze_ir(&e2e_core);

    #[cfg(target_os = "macos")]
    {
        let (jit_res, macho_exit, jit_smoke_ms, macho_smoke_ms) =
            verify_native_execution_smoke().expect("native execution smoke");
        assert_eq!(jit_res, 42);
        assert_eq!(macho_exit, 42);
        let e2e_code = compile_aarch64_parallel(&e2e_ir, e2e_hdr.defs.len());
        let e2e_jit = JitSlab::from_words(&e2e_code.words).expect("e2e MAP_JIT");
        let find_fn = |name: &[u8]| -> u32 {
            let h = fnv1a(name);
            e2e_code.fns.iter().find(|f| f.name_hash == h).expect("fn emitted").word_offset
        };
        let (w_double, w_compute, w_fib, w_main) = (
            find_fn(b"double"),
            find_fn(b"compute"),
            find_fn(b"fib"),
            find_fn(b"main"),
        );
        let (v_double, v_c7, v_c12, v_fib10, v_main) = unsafe {
            (
                e2e_jit.fn1_i64(w_double)(21),
                e2e_jit.fn1_i64(w_compute)(7),
                e2e_jit.fn1_i64(w_compute)(12),
                e2e_jit.fn1_i64(w_fib)(10),
                e2e_jit.fn0_i64(w_main)(),
            )
        };
        assert_eq!((v_double, v_c7, v_c12, v_fib10, v_main), (42, 24, 37, 55, 79));
        let e2e_bin = std::env::temp_dir().join("cinch-stage4-e2e-cinch");
        let _ = write_macho_executable(&e2e_code, Some(w_main), &e2e_bin, "cinch.stage4.e2e")
            .expect("write e2e Mach-O");
        let e2e_status = std::process::Command::new(&e2e_bin).status().expect("exec e2e Mach-O");
        let _ = std::fs::remove_file(&e2e_bin);
        assert_eq!(e2e_status.code(), Some(79));
        println!(
            "Native exec smoke:   PASS (MAP_JIT()={jit_res} in {:.2} ms, Mach-O exit={macho_exit} in {:.2} ms)",
            jit_smoke_ms, macho_smoke_ms
        );
        println!(
            "Cinch E2E compile+run: PASS (double(21)={v_double}, compute(7)={v_c7}, compute(12)={v_c12}, fib(10)={v_fib10}, Mach-O main()=79 in {:.2} ms!)",
            t_e2e.elapsed().as_secs_f64() * 1000.0
        );
    }

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let e2e_code = compile_x86_64_parallel(&e2e_ir, e2e_hdr.defs.len());
        let e2e_jit = cinch_stage4::elf_link::LinuxJitSlab::from_bytes(&e2e_code.bytes).expect("e2e Linux JIT");
        let find_fn = |name: &[u8]| -> u32 {
            let h = fnv1a(name);
            e2e_code.fns.iter().find(|f| f.name_hash == h).expect("fn emitted").byte_offset
        };
        let (b_double, b_compute, b_fib, b_main) = (
            find_fn(b"double"),
            find_fn(b"compute"),
            find_fn(b"fib"),
            find_fn(b"main"),
        );
        let (v_double, v_c7, v_c12, v_fib10, v_main) = unsafe {
            (
                e2e_jit.fn1_i64(b_double)(21),
                e2e_jit.fn1_i64(b_compute)(7),
                e2e_jit.fn1_i64(b_compute)(12),
                e2e_jit.fn1_i64(b_fib)(10),
                e2e_jit.fn0_i64(b_main)(),
            )
        };
        assert_eq!((v_double, v_c7, v_c12, v_fib10, v_main), (42, 24, 37, 55, 79));
        let e2e_bin = std::env::temp_dir().join("cinch-stage4-e2e-linux-x86_64");
        let (elf_img, elf_st) = build_elf64_x86_64_image(&e2e_code.bytes, Some(b_main));
        let _ = write_elf_executable(&elf_img, elf_st, &e2e_bin).expect("write e2e ELF64");
        let e2e_status = std::process::Command::new(&e2e_bin).status().expect("exec e2e ELF64");
        let _ = std::fs::remove_file(&e2e_bin);
        assert_eq!(e2e_status.code(), Some(79));
        println!(
            "Cinch E2E Linux x86_64: PASS (JIT double(21)={v_double}, compute(7)={v_c7}, compute(12)={v_c12}, fib(10)={v_fib10}, kernel ELF64 main()=79 in {:.2} ms!)",
            t_e2e.elapsed().as_secs_f64() * 1000.0
        );
    }

    #[cfg(target_os = "macos")]
    if run_gpu {
        let engine = MetalFrontendEngine::new().expect("init Metal GPU frontend");
        let gpu1 = engine.lex_and_split_batch(&slab).expect("GPU lex cold");
        let gpu2 = engine.lex_and_split_batch(&slab).expect("GPU lex warm");
        assert_eq!(cpu.kind.len(), gpu1.token_count);
        assert_eq!(cpu.decls.len(), gpu1.decl_count);
        assert_eq!(&cpu.kind[..], &gpu1.kind[..]);
        assert_eq!(&cpu.hash[..], &gpu1.hash[..]);
        assert_eq!(&cpu.decls[..], &gpu1.decls[..]);
        println!(
            "Metal GPU parity:    PASS ({} / archive_hit={}, init={:.2} ms, warm={:.2} ms)",
            engine.device_name,
            engine.archive_hit,
            engine.init_ms,
            gpu2.buffer_setup_ms + gpu2.gpu_encode_ms + gpu2.gpu_exec_ms
        );
    }

    #[cfg(target_os = "linux")]
    if run_gpu {
        match cinch_stage4::vulkan_gpu::linux_vk::probe_vulkan_devices() {
            Ok(devs) => println!("Linux Vulkan GPUs:   {devs:?}"),
            Err(e) => println!("Linux Vulkan probe:  {e}"),
        }
    }

    let _ = t_total;
}
