#[cfg(not(target_os = "wasi"))]
#[global_allocator]
static GLOBAL_ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

use cinch::driver::{driver_opts, DriverOptions, Mode, OutputFormat};
use std::path::PathBuf;
use std::process::exit;

const USAGE: &str = "\
cinch: bootstrap compiler for the safe language design

usage:
  cinch check <file.cinch> [--rebuild]         typecheck only
  cinch emit-ir <file.cinch> [--per-module] [-o <out.ll|out-dir>] [--rebuild]
  cinch emit-object <library.cinch> [-o <out.o>] [--object-roots <roots.json>] [--rebuild]
  cinch base-artifact [--out <dir>]  build (or find) the content-keyed base library
                                   artifact for the host and print its directory
  cinch build <file.cinch> [-o <out>] [--native-object <path>] [--rebuild]
                                   build executable
  cinch run <file.cinch> [args...] [--rebuild]
                                   compile and run; exit code is the program's
  cinch jit <file.cinch>           JIT-compile and run (requires the jit feature)
  cinch jit --native-stage <stage-dir> [--runtime <library>] [--serve] <file.cinch> [-- <args>...]
                                   use a staged native compiler and prebuilt base
  cinch jit --package-object <package.o> [--package-dependency <dep.o>]... --call <symbol>
                                   load an installed package object and its
                                   dependency objects, then call one zero-arity
                                   unit (requires the jit feature)

Non-bootstrap CLI tooling (`doc`, `pkg`, `cxx`, `repl`, `lsp`, `watch`,
`hotpatch`/`upgrade`, `meta`, `fix`, `core`, `verify-prims`, `verify-codegen`,
`mutate`, `test`, `proof-state`, `--serve`, `stage4`) lives in the
self-hosted Stage 3 compiler (`build/modules/cinch` / `build/bootstrap/stage3/cinch`).
";

fn main() {
    #[cfg(not(target_os = "wasi"))]
    unsafe {
        extern "C" {
            fn mi_option_set(option: libc::c_int, value: libc::c_long);
        }
        // mi_option_eager_commit = 3, mi_option_purge_delay = 15 (mimalloc v2)
        mi_option_set(3, 0);
        mi_option_set(15, 0);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(error) = cinch::base_artifact::validate_selection() {
        eprintln!("cinch: {error}");
        exit(1);
    }
    let (mode, rest): (Mode, &[String]) = match args.first().map(|s| s.as_str()) {
        Some("check") => (Mode::Check, &args[1..]),
        Some("emit-ir") => (Mode::EmitIr, &args[1..]),
        Some("emit-object") => (Mode::EmitObject, &args[1..]),
        Some("build") => (Mode::Build, &args[1..]),
        Some("run") => (Mode::Run, &args[1..]),
        Some("base-artifact") => exit(cinch::base_artifact::cli(&args[1..])),
        Some("jit") => {
            #[cfg(all(feature = "jit", any(target_os = "macos", target_os = "linux")))]
            if args.get(1).is_some_and(|word| word == "--native-stage") {
                exit(cinch::native_jit::cli(&args[2..]));
            }
            #[cfg(feature = "jit")]
            {
                let mut file: Option<&str> = None;
                let mut object: Option<&str> = None;
                let mut dependencies: Vec<PathBuf> = Vec::new();
                let mut symbol: Option<&str> = None;
                let mut i = 1;
                while i < args.len() {
                    match args[i].as_str() {
                        "--package-object" => {
                            i += 1;
                            match args.get(i) {
                                Some(path) => object = Some(path),
                                None => {
                                    eprintln!("cinch jit: --package-object needs a path");
                                    exit(2);
                                }
                            }
                        }
                        "--package-dependency" => {
                            i += 1;
                            match args.get(i) {
                                Some(path) => dependencies.push(PathBuf::from(path)),
                                None => {
                                    eprintln!("cinch jit: --package-dependency needs a path");
                                    exit(2);
                                }
                            }
                        }
                        "--call" => {
                            i += 1;
                            match args.get(i) {
                                Some(name) => symbol = Some(name),
                                None => {
                                    eprintln!("cinch jit: --call needs a unit symbol");
                                    exit(2);
                                }
                            }
                        }
                        other if other.starts_with("--") => {
                            eprintln!("cinch jit: unknown flag {other}");
                            exit(2);
                        }
                        other => {
                            if file.is_some() {
                                eprintln!("cinch jit: takes one source file");
                                exit(2);
                            }
                            file = Some(other);
                        }
                    }
                    i += 1;
                }
                match (file, object, symbol) {
                    (Some(file), None, None) => {
                        match cinch::driver::jit_file(std::path::Path::new(file)) {
                            Ok(code) => exit(code),
                            Err(error) => {
                                eprintln!("cinch: {error}");
                                exit(1);
                            }
                        }
                    }
                    (None, Some(object), Some(symbol)) => {
                        match cinch::driver::jit_package_symbol(
                            std::path::Path::new(object),
                            &dependencies,
                            symbol,
                        ) {
                            Ok(value) => {
                                println!("{value}");
                                exit(0);
                            }
                            Err(error) => {
                                eprintln!("cinch: {error}");
                                exit(1);
                            }
                        }
                    }
                    (Some(_), Some(_), _) => {
                        eprintln!(
                            "cinch jit: a source program and an installed package object cannot share one engine while the program still compiles its dependency sources"
                        );
                        exit(2);
                    }
                    (None, Some(_), None) => {
                        eprintln!("cinch jit: --package-object needs --call SYMBOL");
                        exit(2);
                    }
                    _ => {
                        eprintln!("cinch jit: needs a source file, or --package-object and --call");
                        exit(2);
                    }
                }
            }
            #[cfg(not(feature = "jit"))]
            {
                eprintln!("cinch: this build was compiled without the jit feature");
                exit(2);
            }
        }
        _ => {
            eprint!("{USAGE}");
            exit(2);
        }
    };
    let mut file: Option<&str> = None;
    let mut out: Option<&str> = None;
    let mut opts = DriverOptions::default();
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--interface-package-only" => opts.interface_package_only = true,
            "--package-module" if mode == Mode::EmitObject => {
                i += 1;
                match rest.get(i) {
                    Some(module) => opts.emit_modules.push(module.to_string()),
                    None => {
                        eprintln!("cinch: --package-module needs a module name");
                        exit(2);
                    }
                }
            }
            "--dependency-checking" => {
                i += 1;
                opts.dependency_checking = match rest.get(i).map(String::as_str) {
                    Some("source") => cinch::driver::DependencyChecking::Source,
                    Some("interface") => cinch::driver::DependencyChecking::Interface,
                    _ => {
                        eprintln!("cinch: --dependency-checking needs `source` or `interface`");
                        exit(2);
                    }
                };
            }
            "--lowering-scope" => {
                i += 1;
                match rest.get(i).and_then(|text| cinch::interface::LoweringScope::parse(text)) {
                    Some(scope) => opts.lowering_scope = Some(scope),
                    None => {
                        eprintln!("cinch: --lowering-scope needs `local`, `module` or `whole`");
                        exit(2);
                    }
                }
            }
            "--interface-package-private" => {
                i += 1;
                let Some(module) = rest.get(i).filter(|name| !name.starts_with('-')) else {
                    eprintln!("cinch: --interface-package-private needs a module name");
                    exit(2);
                };
                if opts.interface_package_private.replace(module.clone()).is_some() {
                    eprintln!("cinch: --interface-package-private accepts one module");
                    exit(2);
                }
            }
            "--object-roots" => {
                i += 1;
                let Some(path) = rest.get(i) else {
                    eprintln!("cinch: --object-roots needs a path");
                    exit(2)
                };
                let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
                    eprintln!("cinch: {path}: {e}");
                    exit(2)
                });
                opts.object_roots =
                    cinch::specialize::parse_object_roots(&text).unwrap_or_else(|e| {
                        eprintln!("cinch: {e}");
                        exit(2)
                    });
            }
            "-o" => {
                i += 1;
                match rest.get(i) {
                    Some(o) => out = Some(o),
                    None => {
                        eprintln!("cinch: -o needs a path");
                        exit(2);
                    }
                }
            }
            "--per-module" => {
                if mode != Mode::EmitIr {
                    eprintln!("cinch: --per-module applies to emit-ir");
                    exit(2);
                }
                opts.per_module = true;
            }
            "--rebuild" => opts.rebuild_store = true,
            "--dump-core" => {
                i += 1;
                match rest.get(i).map(String::as_str) {
                    Some(name) => match cinch::coretext::Stage::parse(name) {
                        Some(stage) => opts.dump_core = Some(stage),
                        None => {
                            eprintln!(
                                "cinch: --dump-core takes one of {}",
                                cinch::coretext::Stage::spellings().join(", ")
                            );
                            exit(2);
                        }
                    },
                    None => {
                        eprintln!("cinch: --dump-core needs a stage");
                        exit(2);
                    }
                }
            }
            other if other.starts_with("--dump-core=") => {
                let name = &other["--dump-core=".len()..];
                match cinch::coretext::Stage::parse(name) {
                    Some(stage) => opts.dump_core = Some(stage),
                    None => {
                        eprintln!(
                            "cinch: --dump-core takes one of {}",
                            cinch::coretext::Stage::spellings().join(", ")
                        );
                        exit(2);
                    }
                }
            }
            "--max-simplifier-iterations" => {
                i += 1;
                match rest.get(i).and_then(|n| n.parse::<u32>().ok()) {
                    Some(n) => opts.max_simplifier_iterations = Some(n),
                    None => {
                        eprintln!("cinch: --max-simplifier-iterations needs a non-negative count");
                        exit(2);
                    }
                }
            }
            "--no-direct-dict-calls" => opts.no_direct_dict_calls = true,
            "--no-saturate-partial" => opts.no_saturate_partial = true,
            "--no-late-known-ctor" => opts.no_late_known_ctor = true,
            "--no-inline" => opts.no_inline = true,
            "--no-contify" => opts.no_contify = true,
            "--no-specialise-arguments" => opts.no_specialise_arguments = true,
            "--inline-model" => {
                i += 1;
                match rest.get(i).map(String::as_str) {
                    Some(v @ ("threshold" | "benefit")) => {
                        opts.inline_model = Some(v.to_string());
                    }
                    _ => {
                        eprintln!("cinch: --inline-model needs `threshold` or `benefit`");
                        exit(2);
                    }
                }
            }
            "--no-reclaim" => opts.no_reclaim = true,
            "--no-query-cache" => opts.no_query_cache = true,
            "--no-runtime-dispatch" => opts.no_runtime_dispatch = true,
            "--target-cpu=native" => opts.target_cpu_native = true,
            "--target-cpu" => {
                i += 1;
                match rest.get(i).map(String::as_str) {
                    Some("native") => opts.target_cpu_native = true,
                    Some("generic") | Some("baseline") => opts.target_cpu_native = false,
                    _ => {
                        eprintln!("cinch: --target-cpu expects `native` or `generic`");
                        exit(2);
                    }
                }
            }
            "--lax-prim-verify" => opts.prim_verify = Some(cinch::prim_verify::PrimVerifyMode::Lax),
            "--jpl" => opts.jpl = true,
            "--deny-todo" => opts.deny_todo = true,
            "--replay-only" => opts.replay_only = true,
            "--proof-cache" => {
                i += 1;
                match rest.get(i) {
                    Some(path) => opts.proof_cache = Some(PathBuf::from(path)),
                    None => {
                        eprintln!("cinch: --proof-cache needs a directory path");
                        exit(2);
                    }
                }
            }
            s if s.starts_with("--proof-cache=") => {
                opts.proof_cache = Some(PathBuf::from(&s["--proof-cache=".len()..]));
            }
            "--prim-verify" => {
                i += 1;
                match rest.get(i).and_then(|v| cinch::prim_verify::PrimVerifyMode::parse(v)) {
                    Some(m) => opts.prim_verify = Some(m),
                    None => {
                        eprintln!("cinch: --prim-verify needs one of `default`, `strict`, `lax`, or `off`");
                        exit(2);
                    }
                }
            }
            s if s.starts_with("--prim-verify=") => {
                let v = &s["--prim-verify=".len()..];
                match cinch::prim_verify::PrimVerifyMode::parse(v) {
                    Some(m) => opts.prim_verify = Some(m),
                    None => {
                        eprintln!("cinch: --prim-verify needs one of `default`, `strict`, `lax`, or `off`");
                        exit(2);
                    }
                }
            }
            "--no-stack-alloc" => opts.no_stack_alloc = true,
            "--array-report" => opts.array_report = true,
            "--array-report-json" => opts.array_report_json = true,
            "--array-target" => {
                i += 1;
                match rest.get(i).map(String::as_str) {
                    Some(v) if cinch::array_ir::ArrayTarget::from_str(v).is_some() => {
                        opts.array_target = Some(v.to_string());
                    }
                    _ => {
                        eprintln!(
                            "cinch: --array-target takes one of {}",
                            cinch::array_ir::ArrayTarget::all_names()
                        );
                        exit(2);
                    }
                }
            }
            other if other.starts_with("--array-target=") => {
                let v = &other["--array-target=".len()..];
                if cinch::array_ir::ArrayTarget::from_str(v).is_some() {
                    opts.array_target = Some(v.to_string());
                } else {
                    eprintln!(
                        "cinch: --array-target takes one of {}",
                        cinch::array_ir::ArrayTarget::all_names()
                    );
                    exit(2);
                }
            }
            "--array-report-out" => {
                i += 1;
                match rest.get(i) {
                    Some(p) => opts.array_report_out = Some(PathBuf::from(p)),
                    None => {
                        eprintln!("cinch: --array-report-out needs a path");
                        exit(2);
                    }
                }
            }
            "--array-kernels-out" => {
                i += 1;
                match rest.get(i) {
                    Some(p) => opts.array_kernels_out = Some(PathBuf::from(p)),
                    None => {
                        eprintln!("cinch: --array-kernels-out needs a path");
                        exit(2);
                    }
                }
            }
            "--stack-frame-limit" => {
                i += 1;
                match rest.get(i).and_then(|n| n.parse::<u64>().ok()) {
                    Some(n) => opts.stack_frame_limit = Some(n),
                    None => {
                        eprintln!("cinch: --stack-frame-limit needs a byte count");
                        exit(2);
                    }
                }
            }
            "--escape-report" => opts.escape_report = true,
            "--format" => {
                i += 1;
                match rest.get(i).map(|s| s.as_str()) {
                    Some("text") => opts.format = OutputFormat::Text,
                    Some("sarif") => opts.format = OutputFormat::Sarif,
                    _ => {
                        eprintln!("cinch: --format takes `text` or `sarif`");
                        exit(2);
                    }
                }
            }
            other if other.starts_with("--format=") => {
                match &other["--format=".len()..] {
                    "text" => opts.format = OutputFormat::Text,
                    "sarif" => opts.format = OutputFormat::Sarif,
                    _ => {
                        eprintln!("cinch: --format takes `text` or `sarif`");
                        exit(2);
                    }
                }
            }
            "--print-link-plan" => opts.print_link_plan = true,
            "--allow-raw-link" => {
                i += 1;
                match rest.get(i) {
                    Some(name) => opts.allow_raw_link.push(name.to_string()),
                    None => {
                        eprintln!("cinch: --allow-raw-link needs a package name");
                        exit(2);
                    }
                }
            }
            "--target" => {
                i += 1;
                match rest.get(i) {
                    Some(triple) => opts.target = Some(triple.to_string()),
                    None => {
                        eprintln!("cinch: --target needs a triple such as aarch64-apple-darwin");
                        exit(2);
                    }
                }
            }
            "--shared" => opts.shared = true,
            "--native-object" => {
                i += 1;
                match rest.get(i) {
                    Some(path) => opts.native_objects.push(PathBuf::from(path)),
                    None => { eprintln!("cinch: --native-object needs a path"); exit(2); }
                }
            }
            "--runtime-archive" => {
                i += 1;
                match rest.get(i) {
                    Some(path) => opts.runtime_archive = Some(PathBuf::from(path)),
                    None => {
                        eprintln!("cinch: --runtime-archive needs a path to libcinchruntime.a");
                        exit(2);
                    }
                }
            }
            "--opt-level" => {
                if !matches!(mode, Mode::Build | Mode::Run | Mode::EmitObject) {
                    eprintln!("cinch: --opt-level applies to build, run and emit-object");
                    exit(2);
                }
                i += 1;
                match rest.get(i).and_then(|level| level.parse::<u8>().ok()).filter(|level| *level <= 3) {
                    Some(level) => opts.opt_level = Some(level),
                    None => {
                        eprintln!("cinch: --opt-level needs 0, 1, 2 or 3");
                        exit(2);
                    }
                }
            }
            "--target-version" => {
                i += 1;
                match rest.get(i) {
                    Some(version) => opts.target_version = Some(version.to_string()),
                    None => {
                        eprintln!("cinch: --target-version needs a version such as 14.0");
                        exit(2);
                    }
                }
            }
            "--package-object" if matches!(mode, Mode::Check | Mode::EmitIr | Mode::EmitObject | Mode::Build | Mode::Run) => {
                i += 1;
                match rest.get(i) {
                    Some(path) => opts.package_objects.push(PathBuf::from(path)),
                    None => {
                        eprintln!("cinch: --package-object needs a path");
                        exit(2);
                    }
                }
            }
            // Everything after `--` is the run program's own argument
            // list, verbatim: `cinch run prog.cinch -- --rebuild x`.
            "--" => {
                opts.program_args.extend(rest[i + 1..].iter().cloned());
                break;
            }
            f if file.is_none() => file = Some(f),
            // After the entry file, a word that is not one of the flags
            // above belongs to the program `run` executes. `--` is the
            // escape for a program argument that looks like a flag.
            other => opts.program_args.push(other.to_string()),
        }
        i += 1;
    }
    let Some(file) = file else {
        eprint!("{USAGE}");
        exit(2);
    };
    match driver_opts(
        mode,
        std::path::Path::new(file),
        out.map(std::path::Path::new),
        &opts,
    ) {
        Ok(code) => {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            exit(code);
        }
        Err(e) => {
            let _ = std::io::Write::flush(&mut std::io::stdout());
            eprintln!("cinch: {e}");
            exit(1);
        }
    }
}
