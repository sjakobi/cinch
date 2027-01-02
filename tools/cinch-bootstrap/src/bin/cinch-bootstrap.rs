//! Pure-std replacement for tooling/bootstrap.py (+ helper utilities for shell/Rust tests).
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cinch_bootstrap::bootstrap::{self, BootstrapContext, DEFAULT_STABLE_SHARDS, DEV_SHARDS};
use cinch_bootstrap::build_slots;
use cinch_bootstrap::json::Json;
use cinch_bootstrap::pack_interfaces::{self, PackedInterfaces};
use cinch_bootstrap::roots_merge;
use cinch_bootstrap::shared_cache;
use cinch_bootstrap::stdlib_closure;
use cinch_bootstrap::sys;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(first) = args.first().map(String::as_str) {
        match first {
            "stdlib-closure" => return run_stdlib_closure(&args[1..]),
            "collect-sources" => return run_collect_sources(&args[1..]),
            "inspect-package" => return run_inspect_package(&args[1..]),
            "pack-interfaces" => return run_pack_interfaces(&args[1..]),
            "set-opt-iface-hash" => return run_set_opt_iface_hash(&args[1..]),
            "merge-roots" => return run_merge_roots(&args[1..]),
            "add-roots" => return run_add_roots(&args[1..]),
            "write-pins" => return run_write_pins(&args[1..]),
            "cache" => return run_cache(&args[1..]),
            _ => {}
        }
    }
    match run_main(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("bootstrap: {msg}");
            ExitCode::from(1)
        }
    }
}

fn run_cache(args: &[String]) -> ExitCode {
    let sub = args.first().map(String::as_str).unwrap_or("status");
    if matches!(sub, "-h" | "--help") {
        println!(
            "usage: cinch-bootstrap cache <status|gc|clear> [options]\n\n\
             commands:\n  \
               status                   show CINCH_SHARED_CACHE disk usage by bucket\n  \
               gc [options]             prune old/over-budget entries (protects active pins & stage3-seed)\n  \
               clear                    delete the entire shared cache directory\n\n\
             gc options:\n  \
               --max-gb N               size cap in GiB (default: 8)\n  \
               --max-mb N               size cap in MiB\n  \
               --max-age-days D         evict entries older than D days (default: 14)\n  \
               --dry-run                show what would be removed without deleting"
        );
        return ExitCode::SUCCESS;
    }
    let Some(cache_root) = bootstrap::resolve_shared_cache() else {
        eprintln!("cache: shared cache is disabled (CINCH_SHARED_CACHE=0 or HOME unset)");
        return ExitCode::from(1);
    };
    let rest = if args.is_empty() { &[][..] } else { &args[1..] };
    let res: Result<(), String> = (|| match sub {
        "status" => {
            if !rest.is_empty() {
                Err(format!("cache status: unexpected arguments: {}", rest.join(" ")))
            } else {
                shared_cache::print_status(&cache_root);
                Ok(())
            }
        }
        "clear" => {
            if !rest.is_empty() {
                Err(format!("cache clear: unexpected arguments: {}", rest.join(" ")))
            } else {
                let freed = shared_cache::clear(&cache_root)?;
                println!(
                    "cache clear: removed {} ({} freed)",
                    cache_root.display(),
                    bootstrap::format_bytes(freed)
                );
                Ok(())
            }
        }
        "gc" => {
            let mut max_bytes: Option<u64> = None;
            let mut max_age_days: Option<u64> = None;
            let mut dry_run = false;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--dry-run" => dry_run = true,
                    "--max-gb" => {
                        i += 1;
                        let gb = rest
                            .get(i)
                            .and_then(|s| s.parse::<u64>().ok())
                            .ok_or("--max-gb requires a non-negative integer")?;
                        max_bytes = Some(gb.saturating_mul(1024 * 1024 * 1024));
                    }
                    s if s.starts_with("--max-gb=") => {
                        let gb = s["--max-gb=".len()..]
                            .parse::<u64>()
                            .map_err(|_| "--max-gb requires a non-negative integer")?;
                        max_bytes = Some(gb.saturating_mul(1024 * 1024 * 1024));
                    }
                    "--max-mb" => {
                        i += 1;
                        let mb = rest
                            .get(i)
                            .and_then(|s| s.parse::<u64>().ok())
                            .ok_or("--max-mb requires a non-negative integer")?;
                        max_bytes = Some(mb.saturating_mul(1024 * 1024));
                    }
                    s if s.starts_with("--max-mb=") => {
                        let mb = s["--max-mb=".len()..]
                            .parse::<u64>()
                            .map_err(|_| "--max-mb requires a non-negative integer")?;
                        max_bytes = Some(mb.saturating_mul(1024 * 1024));
                    }
                    "--max-age-days" => {
                        i += 1;
                        let d = rest
                            .get(i)
                            .and_then(|s| s.parse::<u64>().ok())
                            .ok_or("--max-age-days requires a non-negative integer")?;
                        max_age_days = Some(d);
                    }
                    s if s.starts_with("--max-age-days=") => {
                        let d = s["--max-age-days=".len()..]
                            .parse::<u64>()
                            .map_err(|_| "--max-age-days requires a non-negative integer")?;
                        max_age_days = Some(d);
                    }
                    other => {
                        return Err(format!("cache gc: unrecognized argument: {other}"));
                    }
                }
                i += 1;
            }
            let opts = if max_bytes.is_none() && max_age_days.is_none() {
                shared_cache::GcOptions {
                    dry_run,
                    ..shared_cache::GcOptions::default()
                }
            } else {
                shared_cache::GcOptions {
                    max_bytes,
                    max_age_days,
                    dry_run,
                }
            };
            let ctx = BootstrapContext::from_env();
            let report = shared_cache::gc(&ctx, &cache_root, &opts)?;
            let verb = if report.dry_run { "would remove" } else { "removed" };
            println!(
                "cache gc: {verb} {} entries ({}), {} -> {} in {}",
                report.removed_entries,
                bootstrap::format_bytes(report.removed_bytes),
                bootstrap::format_bytes(report.before_bytes),
                bootstrap::format_bytes(report.after_bytes),
                cache_root.display()
            );
            Ok(())
        }
        other => Err(format!(
            "unsupported cache subcommand: {other} (expected status, gc, or clear)"
        )),
    })();
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bootstrap: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_merge_roots(args: &[String]) -> ExitCode {
    if args.len() != 3 {
        eprintln!("usage: cinch-bootstrap merge-roots <base> <ours> <theirs>");
        return ExitCode::from(2);
    }
    match roots_merge::merge_roots_files(
        Path::new(&args[0]),
        Path::new(&args[1]),
        Path::new(&args[2]),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("merge-roots: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_add_roots(args: &[String]) -> ExitCode {
    let mut additions: Option<PathBuf> = None;
    let mut target: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--into" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("add-roots: --into requires a path");
                    return ExitCode::from(2);
                };
                target = Some(PathBuf::from(val));
            }
            s if s.starts_with("--into=") => {
                target = Some(PathBuf::from(&s["--into=".len()..]));
            }
            s if s.starts_with('-') => {
                eprintln!("add-roots: unknown option: {s}");
                return ExitCode::from(2);
            }
            pos => {
                if additions.is_some() {
                    eprintln!("add-roots: unexpected extra argument: {pos}");
                    return ExitCode::from(2);
                }
                additions = Some(PathBuf::from(pos));
            }
        }
        i += 1;
    }
    let Some(add_path) = additions else {
        eprintln!("usage: cinch-bootstrap add-roots <requested-roots.json> [--into <roots.json>]");
        return ExitCode::from(2);
    };
    let target_path = target.unwrap_or_else(|| {
        sys::find_repo_root().join("compiler/pins/library-object-roots.json")
    });
    match roots_merge::add_roots_file(&target_path, &add_path) {
        Ok(added) => {
            println!(
                "add-roots: merged {added} new root(s) into {}",
                target_path.display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("add-roots: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_stdlib_closure(args: &[String]) -> ExitCode {
    if args.len() != 1 {
        eprintln!("usage: cinch-bootstrap stdlib-closure <dest-dir>");
        return ExitCode::from(2);
    }
    let root = sys::find_repo_root();
    let dest = PathBuf::from(&args[0]);
    let res = (|| -> Result<(), String> {
        let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for entry in fs::read_dir(&dest).map_err(|e| format!("read {}: {e}", dest.display()))? {
            let entry = entry.map_err(|e| format!("read_dir: {e}"))?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("cinch") && path.is_file() {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                files.insert(name, fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?);
            }
        }
        for m in [
            "text/lex",
            "text/scan",
            "text/parse",
            "text/json",
            "text/builder",
            "text/string-builder",
            "text/fnv",
            "data/array",
            "data/bytes/word",
        ] {
            let p = root.join(format!("packages/stdlib/{m}.cinch"));
            files.insert(
                format!("{m}.cinch"),
                fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?,
            );
        }
        let resolved = stdlib_closure::resolve_stdlib_closure(&root, &files)?;
        for (name, data) in resolved {
            let out = dest.join(&name);
            if !out.exists() {
                if let Some(parent) = out.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("create {}: {e}", parent.display()))?;
                }
                fs::write(&out, data).map_err(|e| format!("write {}: {e}", out.display()))?;
            }
        }
        Ok(())
    })();
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("bootstrap stdlib-closure: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_collect_sources(args: &[String]) -> ExitCode {
    let mut ctx = BootstrapContext::from_env();
    let dest = match args {
        [] => None,
        [root] => {
            ctx.root = PathBuf::from(root);
            None
        }
        [flag, dir] if flag == "--output-dir" => Some(PathBuf::from(dir)),
        _ => {
            eprintln!("usage: cinch-bootstrap collect-sources [root | --output-dir NEW_DIR]");
            return ExitCode::from(2);
        }
    };
    match ctx.collect_compiler_sources(None) {
        Ok(sources) => {
            // The ladder needs exactly the same generated modules as bootstrap.
            // Start in a new directory so stale programs cannot join the project.
            if let Some(dir) = dest {
                let write = || -> std::io::Result<()> {
                    fs::create_dir(&dir)?;
                    for (name, data) in &sources {
                        let path = dir.join(name);
                        fs::create_dir_all(path.parent().unwrap())?;
                        fs::write(path, data)?;
                    }
                    Ok(())
                };
                if let Err(e) = write() {
                    eprintln!("bootstrap collect-sources: {}: {e}", dir.display());
                    return ExitCode::from(1);
                }
                return ExitCode::SUCCESS;
            }
            let mut map = BTreeMap::new();
            for (name, data) in sources {
                let text = match String::from_utf8(data) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("bootstrap collect-sources: non-UTF8 source {name}: {e}");
                        return ExitCode::from(1);
                    }
                };
                map.insert(name, Json::Str(text));
            }
            println!("{}", Json::Object(map).to_canonical());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("bootstrap collect-sources: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_inspect_package(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("usage: cinch-bootstrap inspect-package <cpk-path> <metadata|editable|module> [arg]");
        return ExitCode::from(2);
    }
    let path = Path::new(&args[0]);
    let mode = args[1].as_str();
    let arg = args.get(2).map(String::as_str);
    let res = (|| -> Result<Vec<u8>, String> {
        let data = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let mut pkg = PackedInterfaces::parse(&data)?;
        let doc = if mode == "module" {
            let target = arg.ok_or("inspect-package module requires a module name")?;
            let docs = pkg.documents()?;
            let mut matches: Vec<Json> = docs
                .into_iter()
                .filter(|(name, _, _)| name == target)
                .map(|(_, _, doc)| doc)
                .collect();
            if matches.len() != 1 {
                return Err(format!("expected 1 document for module {target}, found {}", matches.len()));
            }
            matches.pop().unwrap()
        } else {
            if mode == "editable" {
                let contracts = Path::new(arg.ok_or("inspect-package editable requires contracts dir")?);
                fs::create_dir_all(contracts)
                    .map_err(|e| format!("create {}: {e}", contracts.display()))?;
                pkg.write_documents(contracts)?;
                pkg.full_metadata().unwrap_or_else(|_| Json::Object(BTreeMap::new()))
            } else {
                pkg.full_metadata()?
            }
        };
        Ok(pack_interfaces::canonical(&doc))
    })();
    match res {
        Ok(bytes) => {
            let _ = std::io::stdout().write_all(&bytes);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("bootstrap inspect-package: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_pack_interfaces(args: &[String]) -> ExitCode {
    let mut positional = Vec::new();
    let mut objects: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--objects" {
            i += 1;
            if i >= args.len() {
                eprintln!("pack-interfaces: --objects requires a path");
                return ExitCode::from(2);
            }
            objects = Some(PathBuf::from(&args[i]));
        } else {
            positional.push(args[i].clone());
        }
        i += 1;
    }
    if positional.len() != 2 {
        eprintln!("usage: cinch-bootstrap pack-interfaces <inputs> <output> [--objects <objects.json>]");
        return ExitCode::from(2);
    }
    let res = (|| -> Result<(), String> {
        let rows = pack_interfaces::read_manifest(Path::new(&positional[0]))?;
        let meta = match objects {
            Some(ref p) => Some(pack_interfaces::read_abi(p)?.1),
            None => None,
        };
        let bytes = pack_interfaces::pack(&rows, meta.as_ref())?;
        pack_interfaces::publish(Path::new(&positional[1]), &bytes)?;
        Ok(())
    })();
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("pack-interfaces: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_write_pins(args: &[String]) -> ExitCode {
    let mut rev_arg: Option<String> = None;
    let mut desc_arg: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!(
                    "usage: cinch-bootstrap write-pins [--revision <git-rev>] [--description <text>]\n\n\
                     Resolves <git-rev> (default: HEAD) to a 40-char commit SHA, extracts its native\n\
                     seed/stdlib archive, computes the exact source_sha256, and writes both\n\
                     compiler/pins/stage0.lock.json and compiler/pins/library-provider.lock.json."
                );
                return ExitCode::SUCCESS;
            }
            "--revision" => {
                i += 1;
                rev_arg = args.get(i).cloned();
            }
            "--description" => {
                i += 1;
                desc_arg = args.get(i).cloned();
            }
            other if rev_arg.is_none() && !other.starts_with('-') => {
                rev_arg = Some(other.to_string());
            }
            other => {
                eprintln!("write-pins: unrecognized argument: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let res = (|| -> Result<(), String> {
        let ctx = BootstrapContext::from_env();
        let rev_spec = rev_arg.as_deref().unwrap_or("HEAD");
        let rev_out = std::process::Command::new("git")
            .args(["rev-parse", "--verify", &format!("{rev_spec}^{{commit}}")])
            .current_dir(&ctx.root)
            .output()
            .map_err(|e| format!("git rev-parse: {e}"))?;
        if !rev_out.status.success() {
            return Err(format!(
                "git rev-parse {rev_spec} failed: {}",
                String::from_utf8_lossy(&rev_out.stderr).trim()
            ));
        }
        let commit = String::from_utf8_lossy(&rev_out.stdout).trim().to_string();
        let archive = ctx.native_source_archive(&commit)?;
        let tmp_dir = ctx
            .build
            .join(format!("pin-hash-{}.tmp", std::process::id()));
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir)
            .map_err(|e| format!("create {}: {e}", tmp_dir.display()))?;
        let extract_res = (|| -> Result<String, String> {
            cinch_bootstrap::tar::extract_safe(&archive, &tmp_dir)?;
            let sources = ctx.seed_sources(&tmp_dir)?;
            Ok(bootstrap::source_hash(&sources))
        })();
        let _ = fs::remove_dir_all(&tmp_dir);
        let source_sha = extract_res?;

        let old_lock = ctx.library_provider_lock().ok();
        let abi = old_lock
            .as_ref()
            .and_then(|l| l.get_i64("runtime_abi"))
            .unwrap_or(10);
        let base_desc = desc_arg.unwrap_or_else(|| {
            format!("ABI {abi} pinned snapshot at {}.", &commit[..12.min(commit.len())])
        });
        for (rel, role_desc) in [
            ("compiler/pins/stage0.lock.json", base_desc.replace("pinned snapshot", "stage0")),
            (
                "compiler/pins/library-provider.lock.json",
                base_desc.replace("pinned snapshot", "library-provider"),
            ),
        ] {
            let doc = format!(
                "{{\n  \"commit\": \"{commit}\",\n  \"description\": {},\n  \"revision\": \"{commit}\",\n  \"runtime_abi\": {abi},\n  \"schema\": 1,\n  \"source_hash\": \"{source_sha}\",\n  \"source_sha256\": \"{source_sha}\"\n}}\n",
                Json::Str(role_desc).to_canonical()
            );
            let dst = ctx.root.join(rel);
            fs::write(&dst, doc).map_err(|e| format!("write {}: {e}", dst.display()))?;
        }
        println!("write-pins: updated stage0.lock.json & library-provider.lock.json -> commit={commit} source_sha256={source_sha}");
        Ok(())
    })();
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("write-pins: {e}");
            ExitCode::from(1)
        }
    }
}

fn run_set_opt_iface_hash(args: &[String]) -> ExitCode {
    if args.len() != 3 {
        eprintln!("usage: cinch-bootstrap set-opt-iface-hash <cpk-path> <module> <new-hash>");
        return ExitCode::from(2);
    }
    let path = Path::new(&args[0]);
    let module = &args[1];
    let new_hash = &args[2];
    let res = (|| -> Result<(), String> {
        let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let mut pkg = PackedInterfaces::parse(&bytes)?;
        let docs = pkg.documents()?;
        let mut meta = pkg.metadata()?;
        let opt_entry = meta
            .as_object_mut()
            .and_then(|m| m.get_mut("optimisations"))
            .and_then(|o| o.as_object_mut())
            .and_then(|o| o.get_mut(module))
            .and_then(|e| e.as_object_mut())
            .ok_or_else(|| format!("optimisations entry for {module} not found"))?;
        opt_entry.insert("iface_hash".into(), Json::Str(new_hash.clone()));
        let repacked = pack_interfaces::pack(&docs, Some(&meta))?;
        pack_interfaces::publish(path, &repacked)?;
        Ok(())
    })();
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("set-opt-iface-hash: {e}");
            ExitCode::from(1)
        }
    }
}

fn print_help() {
    println!(
        "usage: cinch-bootstrap [options] <command>\n\n\
         commands: build, smoke, check, status, pins, hydrate, clean, cache, merge-roots, add-roots\n\n\
         options:\n  \
           --from DIR               hydrate: prebuilt bootstrap tree\n  \
           --stage {{0,1,2,3}}        stage to build or smoke (default: 1)\n  \
           --stage0 PATH            override Stage 0 seed binary (or CINCH_STAGE0_BIN)\n  \
           --seed-stage3 PATH|auto  bootstrap from an existing Stage 3 binary (skips stages 0/1)\n  \
           -j, --jobs N             parallel clang shard jobs\n  \
           --dev                    development build (no PGO, stable {DEV_SHARDS} shards, object cache)\n  \
           --shards N               shard count (CINCH_BOOTSTRAP_SHARDS; default {DEFAULT_STABLE_SHARDS} stable)\n  \
           --balanced-shards        use balanced IR sharding instead of stable sharding\n  \
           --pgo / --no-pgo         enable or disable PGO\n  \
           --retrain-pgo            retrain PGO profile instead of reusing cached profile\n  \
           --pgo-seed               also link Stage 1 with PGO\n  \
           --no-shared-cache        disable cross-lane shared cache (CINCH_SHARED_CACHE=0)\n  \
           --library-artifact PATH  verified current-source base receipt for stages 2/3\n  \
           --all                    clean: remove entire bootstrap build directory"
    );
}

fn run_main(args: &[String]) -> Result<(), String> {
    let mut command: Option<String> = None;
    let mut prebuilt: Option<PathBuf> = None;
    let mut stage: u32 = 1;
    let mut jobs_flag: Option<i64> = None;
    let mut dev = false;
    let mut shards_flag: Option<i64> = None;
    let mut balanced_shards = false;
    let mut pgo_flag: Option<bool> = None;
    let mut retrain_pgo = false;
    let mut pgo_seed_flag = false;
    let mut no_shared_cache = false;
    let mut seed_stage3_spec: Option<String> = None;
    let mut stage0_bin: Option<PathBuf> = None;
    let mut library_artifact: Option<PathBuf> = None;
    let mut clean_all = false;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--from" => {
                i += 1;
                prebuilt = Some(PathBuf::from(args.get(i).ok_or("--from requires a directory")?));
            }
            "--stage" => {
                i += 1;
                let v: u32 = args
                    .get(i)
                    .ok_or("--stage requires a value")?
                    .parse()
                    .map_err(|_| "--stage must be 0, 1, 2, or 3")?;
                if v > 3 {
                    return Err("--stage must be 0, 1, 2, or 3".into());
                }
                stage = v;
            }
            "--stage0" => {
                i += 1;
                stage0_bin = Some(PathBuf::from(
                    args.get(i).ok_or("--stage0 requires a path")?,
                ));
            }
            "--seed-stage3" => {
                i += 1;
                let val = args
                    .get(i)
                    .ok_or("--seed-stage3 requires a path or 'auto'")?;
                seed_stage3_spec = Some(val.clone());
            }
            "-j" | "--jobs" => {
                i += 1;
                let v: i64 = args
                    .get(i)
                    .ok_or("--jobs requires a value")?
                    .parse()
                    .map_err(|_| "--jobs (or CINCH_BOOTSTRAP_JOBS) must be a positive integer")?;
                jobs_flag = Some(v);
            }
            "--dev" => dev = true,
            "--shards" => {
                i += 1;
                let v: i64 = args
                    .get(i)
                    .ok_or("--shards requires a value")?
                    .parse()
                    .map_err(|_| "--shards must be an integer")?;
                shards_flag = Some(v);
            }
            "--balanced-shards" => balanced_shards = true,
            "--pgo" => pgo_flag = Some(true),
            "--no-pgo" => pgo_flag = Some(false),
            "--retrain-pgo" => retrain_pgo = true,
            "--pgo-seed" => pgo_seed_flag = true,
            "--no-shared-cache" => no_shared_cache = true,
            "--library-artifact" => {
                i += 1;
                library_artifact = Some(PathBuf::from(
                    args.get(i).ok_or("--library-artifact requires a path")?,
                ));
            }
            "--all" => clean_all = true,
            s if s.starts_with("--from=") => {
                prebuilt = Some(PathBuf::from(&s["--from=".len()..]));
            }
            s if s.starts_with("--stage=") => {
                let v: u32 = s["--stage=".len()..]
                    .parse()
                    .map_err(|_| "--stage must be 0, 1, 2, or 3")?;
                if v > 3 {
                    return Err("--stage must be 0, 1, 2, or 3".into());
                }
                stage = v;
            }
            s if s.starts_with("--stage0=") => {
                stage0_bin = Some(PathBuf::from(&s["--stage0=".len()..]));
            }
            s if s.starts_with("--seed-stage3=") => {
                seed_stage3_spec = Some(s["--seed-stage3=".len()..].to_string());
            }
            s if s.starts_with("--jobs=") => {
                let v: i64 = s["--jobs=".len()..]
                    .parse()
                    .map_err(|_| "--jobs (or CINCH_BOOTSTRAP_JOBS) must be a positive integer")?;
                jobs_flag = Some(v);
            }
            s if s.starts_with("-j") && s.len() > 2 => {
                let v: i64 = s[2..]
                    .parse()
                    .map_err(|_| "--jobs (or CINCH_BOOTSTRAP_JOBS) must be a positive integer")?;
                jobs_flag = Some(v);
            }
            s if s.starts_with("--shards=") => {
                let v: i64 = s["--shards=".len()..]
                    .parse()
                    .map_err(|_| "--shards must be an integer")?;
                shards_flag = Some(v);
            }
            s if s.starts_with("--library-artifact=") => {
                library_artifact = Some(PathBuf::from(&s["--library-artifact=".len()..]));
            }
            s if s.starts_with('-') => {
                return Err(format!("unrecognized option: {s}"));
            }
            cmd => {
                if command.is_some() {
                    return Err(format!("unexpected extra argument: {cmd}"));
                }
                command = Some(cmd.to_string());
            }
        }
        i += 1;
    }

    let cmd = command.ok_or("missing command (expected build, smoke, check, status, pins, hydrate, or clean)")?;
    if !matches!(
        cmd.as_str(),
        "build" | "smoke" | "check" | "status" | "pins" | "hydrate" | "clean"
    ) {
        return Err(format!("unsupported command: {cmd}"));
    }

    let mut ctx = BootstrapContext::from_env();
    let resolved_stage0 = stage0_bin.or_else(|| {
        env::var("CINCH_STAGE0_BIN")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    });
    ctx.override_build_seed = resolved_stage0.as_deref().map(sys::resolve_path);
    ctx.library_artifact = library_artifact.as_deref().map(sys::resolve_path);
    ctx.override_seed_runtime = env::var("CINCH_STAGE0_RUNTIME")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|s| sys::resolve_path(Path::new(&s)))
        .or_else(|| {
            if ctx.override_build_seed.is_some() {
                ctx.library_artifact
                    .as_ref()
                    .and_then(|p| {
                        let dir = if p.is_dir() { p.as_path() } else { p.parent()? };
                        Some(dir.join("libcinchruntime.a"))
                    })
                    .filter(|p| p.is_file())
            } else {
                None
            }
        });
    ctx.shared_cache = if no_shared_cache {
        None
    } else {
        bootstrap::resolve_shared_cache()
    };
    ctx.jobs = bootstrap::resolve_jobs(jobs_flag)?;
    ctx.pgo = bootstrap::resolve_pgo(pgo_flag)?;
    ctx.pgo_reuse = bootstrap::resolve_pgo_reuse(retrain_pgo)?;
    let env_pgo_seed = env::var("CINCH_BOOTSTRAP_PGO_SEED")
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    ctx.pgo_seed =
        pgo_seed_flag || matches!(env_pgo_seed.as_str(), "1" | "yes" | "on" | "true");

    let resolved_seed_spec = seed_stage3_spec.or_else(|| {
        env::var("CINCH_SEED_STAGE3")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    });
    if let Some(ref spec) = resolved_seed_spec {
        ctx.seed_stage3 = Some(ctx.resolve_seed_stage3(spec)?);
    }

    let requested_shards: Option<i64> = match shards_flag {
        Some(v) => Some(v),
        None => match env::var("CINCH_BOOTSTRAP_SHARDS") {
            Ok(s) if !s.is_empty() => Some(
                s.parse::<i64>()
                    .map_err(|_| "CINCH_BOOTSTRAP_SHARDS must be an integer")?,
            ),
            _ => None,
        },
    };
    let env_partition = env::var("CINCH_SHARD_PARTITION").unwrap_or_default();
    let force_balanced = balanced_shards || env_partition == "balanced";
    let shards_val: i64 = if dev {
        if pgo_flag == Some(true) {
            return Err("--dev builds without a profile; drop --pgo".into());
        }
        ctx.pgo = false;
        ctx.stable_shards = true;
        requested_shards.unwrap_or(DEV_SHARDS as i64)
    } else if force_balanced || requested_shards == Some(1) {
        ctx.stable_shards = false;
        requested_shards.unwrap_or(ctx.jobs as i64)
    } else {
        ctx.stable_shards = true;
        requested_shards.unwrap_or(DEFAULT_STABLE_SHARDS as i64)
    };
    if !(1..=4096).contains(&shards_val) || (ctx.stable_shards && shards_val < 2) {
        return Err("--shards must be between 1 and 4096, and at least 2 for a stable partition".into());
    }
    ctx.shards = shards_val as usize;
    if env::var("CINCH_SHARD_CACHE").map_or(true, |s| s.is_empty()) {
        env::set_var("CINCH_SHARD_CACHE", ctx.shard_cache_dir());
    }

    bootstrap::environment()?;
    fs::create_dir_all(&ctx.build)
        .map_err(|e| format!("create {}: {e}", ctx.build.display()))?;

    let _stage_lock = if cmd != "status" {
        build_slots::hold(&format!("{cmd} stage{stage} {}", ctx.build.display()))?;
        let lock = bootstrap::lock_bootstrap_tree(&ctx.build)?;
        if !matches!(cmd.as_str(), "pins" | "hydrate" | "clean") {
            ctx.hydrate_from_shared_cache()?;
            let candidate = ctx.runtime_provider()?;
            let selected = cinch_bootstrap::base_artifact::selected_provider(
                &ctx, &candidate.configuration, &candidate.identity,
            )?;
            ctx.frozen_sources = Some(ctx.collect_compiler_sources(selected.runtime_artifact())?);
        }
        Some(lock)
    } else {
        None
    };

    match cmd.as_str() {
        "build" => {
            ctx.build_stage(stage)?;
        }
        "pins" => {
            ctx.build_pins()?;
        }
        "hydrate" => {
            let from = prebuilt.ok_or("hydrate needs --from DIR")?;
            ctx.hydrate(&sys::resolve_path(&from))?;
        }
        "smoke" => {
            let compiler = ctx.build_stage(stage)?;
            ctx.smoke(stage, &compiler)?;
        }
        "check" => {
            ctx.check_fixed_point()?;
        }
        "clean" => {
            ctx.clean(clean_all)?;
        }
        "status" => {
            ctx.status()?;
        }
        _ => unreachable!(),
    }
    Ok(())
}
