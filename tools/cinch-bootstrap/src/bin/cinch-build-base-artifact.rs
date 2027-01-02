fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if std::env::var_os("CINCH_BASE_ARTIFACT_CLANG_WRAPPER").is_some() {
        let code = cinch_bootstrap::shard_ir::clang_main(&args);
        std::process::exit(code & 0xff);
    }
    if let Err(error) = cinch_bootstrap::base_artifact::cli(&args) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
