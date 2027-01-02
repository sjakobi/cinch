//! Keep an imported callback opaque by compiling the provider first and
//! removing its source before invoking the selected compiler on Main.
use crate::common;
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::Command};

fn checked(command: &mut Command) -> std::process::Output {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

pub fn build(dir: &Path, file: &str) {
    build_with_client_flags(dir, file, &[])
}

/// Vary only the client profile. Keep the provider at its ordinary module ABI.
pub fn build_with_client_flags(dir: &Path, file: &str, client_flags: &[&str]) {
    let exe = dir.join("program");
    if let Some(frontend) = common::external_frontend::configured().unwrap() {
        let objects = env::var_os("CINCH_TEST_OBJECTS").unwrap();
        let base: serde_json::Value = serde_json::from_slice(&fs::read(&objects).unwrap()).unwrap();
        let compile = |mode: &str| {
            let mut command = Command::new(&frontend.compiler);
            // Linking a provider also materializes the pinned library.
            // Inherit the stage runner's compiler heap limit.
            command
                .current_dir(dir)
                .arg(mode)
                .env("CINCH_RC_DEBUG", "0");
            if mode == "--emit-ir" {
                command.args(client_flags);
            }
            command.arg("--interfaces");
            command
        };
        checked(
            compile("--emit-object")
                .arg(&frontend.interfaces)
                .arg("--objects")
                .arg(&objects)
                .args([file, "provider.ll", "provider.o", "provider.cpk"]),
        );
        fs::remove_file(dir.join(file)).unwrap();
        let object = dir.join("provider.o");
        let metadata = dir.join("provider.cpk");
        let digest = |file: &Path| format!("{:x}", Sha256::digest(fs::read(file).unwrap()));
        let config = serde_json::json!({
            "schema": 1, "target": base["target"],
            "object": object, "object_sha256": digest(&object),
            "metadata": metadata, "metadata_sha256": digest(&metadata)
        });
        fs::write(dir.join("objects.json"), config.to_string()).unwrap();
        checked(compile("--emit-ir").args([
            "provider.cpk",
            "--objects",
            "objects.json",
            "Main.cinch",
            "program.ll",
        ]));
        let mut link = Command::new(env::var_os("CINCH_CLANG").unwrap_or_else(|| "clang".into()));
        link.current_dir(dir)
            .args(["-O2", "program.ll", "provider.o"]);
        // --emit-object combines the base and the module in provider.o.
        // Linking the base again would define its symbols twice.
        link.arg(env::var_os("CINCH_TEST_RUNTIME_ARCHIVE").unwrap())
            .args(["-o", "program"]);
        if cfg!(target_os = "linux") {
            link.args(["-ldl", "-lpthread", "-lm"]);
        }
        checked(&mut link);
    } else {
        let profile = cinch::core::TargetProfile::native();
        assert_eq!(
            common::build_executable_with_profile(dir, "Main.cinch", &exe, &profile).unwrap(),
            0
        );
    }
}
