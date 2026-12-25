use cinch_gates_bench::formal_gates::{run_formal_gates, FormalGatesConfig};
use cinch_gates_bench::util::find_repo_root;
use std::env;
use std::path::PathBuf;
use std::process;

fn print_help() {
    println!(
        "Usage: cinch-formal-gates [OPTIONS]\n\n\
         Run unified Cinch formal verification CI gates.\n\n\
         Options:\n  \
         --cinch <PATH>         Path to cinch compiler binary (default: cinch)\n  \
         --repo-root <PATH>     Repository root (default: auto-detected)\n  \
         --wave-sweep           Run the cache-line audit, JPL SIMD proofs, and unsafe audits\n  \
         --entry <PATH>         Entry .cinch program(s) to build with --prim-verify=strict\n  \
         --verify-prims <PATH>  Source .cinch file(s) to check via `cinch verify-prims --policy=jpl --audit-unsafe`\n  \
         --out-dir <PATH>       Output directory for `cinch build`\n  \
         --manifest <PATH>      Build manifest(s) to check with TCB allowlist\n  \
         --allowlist <PATH>     Path to tcb_allowlist.json\n  \
         --strict-jpl           Enforce kernel-proof/kernel-cert only in TCB allowlist check\n  \
         --run-bin <PATH>       Compiled binary/binaries to run under CINCH_RC_DEBUG=1 CINCH_LEAK_CHECK=1\n  \
         --cinchif <PATH>       .cinchif file(s) to audit for kernel ABI & 128B cache-line isolation\n  \
         --abi-spec <PATH>      Optional JSON spec for kernel ABI verification\n  \
         --abi-target <TRIPLE>  Optional clang --target triple for kernel ABI verification\n  \
         --json                 Emit pure JSON summary to stdout\n  \
         --json-out <PATH>      Write JSON summary to a file (alias: --out)\n  \
         -h, --help             Show this help message"
    );
}

fn take_arg(args: &[String], idx: &mut usize, flag: &str) -> String {
    if let Some((_, val)) = args[*idx].split_once('=') {
        return val.to_string();
    }
    if *idx + 1 >= args.len() {
        eprintln!("cinch-formal-gates: missing value for {flag}");
        process::exit(2);
    }
    *idx += 1;
    args[*idx].clone()
}

fn main() {
    let default_root = find_repo_root();
    let args: Vec<String> = env::args().skip(1).collect();

    let mut cinch = "cinch".to_string();
    let mut repo_root = default_root.clone();
    let mut wave_sweep = false;
    let mut entries: Vec<PathBuf> = Vec::new();
    let mut verify_prims: Vec<PathBuf> = Vec::new();
    let mut out_dir: Option<PathBuf> = None;
    let mut manifests: Vec<PathBuf> = Vec::new();
    let mut allowlist: Option<PathBuf> = None;
    let mut strict_jpl = false;
    let mut run_bins: Vec<PathBuf> = Vec::new();
    let mut cinchifs: Vec<PathBuf> = Vec::new();
    let mut abi_spec: Option<PathBuf> = None;
    let mut abi_target: Option<String> = None;
    let mut json_mode = false;
    let mut json_out: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "-h" || a == "--help" {
            print_help();
            process::exit(0);
        } else if a == "--wave-sweep" {
            wave_sweep = true;
        } else if a == "--strict-jpl" {
            strict_jpl = true;
        } else if a == "--json" {
            json_mode = true;
        } else if a == "--cinch" || a.starts_with("--cinch=") {
            cinch = take_arg(&args, &mut i, "--cinch");
        } else if a == "--repo-root" || a.starts_with("--repo-root=") {
            repo_root = PathBuf::from(take_arg(&args, &mut i, "--repo-root"));
        } else if a == "--entry" || a.starts_with("--entry=") {
            entries.push(PathBuf::from(take_arg(&args, &mut i, "--entry")));
        } else if a == "--verify-prims" || a.starts_with("--verify-prims=") {
            verify_prims.push(PathBuf::from(take_arg(&args, &mut i, "--verify-prims")));
        } else if a == "--out-dir" || a.starts_with("--out-dir=") {
            out_dir = Some(PathBuf::from(take_arg(&args, &mut i, "--out-dir")));
        } else if a == "--manifest" || a.starts_with("--manifest=") {
            manifests.push(PathBuf::from(take_arg(&args, &mut i, "--manifest")));
        } else if a == "--allowlist" || a.starts_with("--allowlist=") {
            allowlist = Some(PathBuf::from(take_arg(&args, &mut i, "--allowlist")));
        } else if a == "--run-bin" || a.starts_with("--run-bin=") {
            run_bins.push(PathBuf::from(take_arg(&args, &mut i, "--run-bin")));
        } else if a == "--cinchif" || a.starts_with("--cinchif=") {
            cinchifs.push(PathBuf::from(take_arg(&args, &mut i, "--cinchif")));
        } else if a == "--abi-spec" || a.starts_with("--abi-spec=") {
            abi_spec = Some(PathBuf::from(take_arg(&args, &mut i, "--abi-spec")));
        } else if a == "--abi-target" || a.starts_with("--abi-target=") {
            abi_target = Some(take_arg(&args, &mut i, "--abi-target"));
        } else if a == "--json-out"
            || a.starts_with("--json-out=")
            || a == "--out"
            || a.starts_with("--out=")
        {
            json_out = Some(PathBuf::from(take_arg(&args, &mut i, "--json-out")));
        } else {
            eprintln!("cinch-formal-gates: unknown argument `{a}`");
            process::exit(2);
        }
        i += 1;
    }

    let allowlist_path = allowlist
        .unwrap_or_else(|| repo_root.join("tooling/verification/tcb_allowlist.json"));

    let cfg = FormalGatesConfig {
        cinch,
        repo_root,
        wave_sweep,
        entries,
        verify_prims,
        out_dir,
        manifests,
        allowlist: allowlist_path,
        strict_jpl,
        run_bins,
        cinchifs,
        abi_spec,
        abi_target,
        json_mode,
        json_out,
    };

    process::exit(run_formal_gates(&cfg));
}
