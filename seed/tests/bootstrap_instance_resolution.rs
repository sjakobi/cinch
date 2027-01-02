//! Checked implicit factory selection and evidence/guard reconstruction in Cinch.
mod common;
#[test]
fn instance_factories_preserve_scope_coherence_and_actual_method_semantics() {
    let dir = common::project("instance_resolution", &[
        ("cinch/type.cinch", include_str!("../../compiler/cinch/type.cinch")),
        ("cinch/core.cinch", include_str!("../../compiler/cinch/core.cinch")),
        ("cinch/dictionary.cinch", include_str!("../../compiler/cinch/dictionary.cinch")),
        ("cinch/inputs.cinch", include_str!("../../compiler/cinch/inputs.cinch")),
        ("Main.cinch", include_str!("../../compiler/programs/Run.InstanceResolution.cinch")),
    ]);
    // Supply actual checked method implementations. A string naming an
    // unregistered dictionary cannot itself justify a numeric equation.
    let family = cinch::driver::parse_prelude(&[]).unwrap();
    let provider = cinch::driver::parse_source(common::cinch_corpus::source("bootstrap_instance_resolution", "instance_factories_preserve_scope_coherence_and_actual_method_semantics"), "proof-provider.cinch", &family.base, &family.exported_fixities).unwrap();
    let mut context = cinch::driver::StagingCx::default(); context.fixities = family.fixities; context.fixities.extend(provider.fixities);
    let (_, interfaces, _) = cinch::check::check_program_multi(&family.modules, &provider.modules, &std::collections::HashMap::new(), &context).unwrap();
    // Module identities contain slashes. The manifest carries the identity,
    // so the temporary filename can be independent of the module path.
    let rows = interfaces.iter().enumerate().map(|(index, interface)| {
        let path = dir.join(format!("{index}.cinchif"));
        std::fs::write(&path, interface.to_json()).unwrap();
        cinch::json_util::Json::Arr(vec![cinch::json_util::Json::Str(interface.module.clone()), cinch::json_util::Json::Str(interface.iface_hash()), cinch::json_util::Json::Str(path.display().to_string())])
    }).collect();
    std::fs::write(dir.join("interfaces.json"), cinch::json_util::Json::obj(vec![("schema", cinch::json_util::Json::Num(1.0)), ("interfaces", cinch::json_util::Json::Arr(rows))]).to_text()).unwrap();
    let exe = common::build(&dir, "Main.cinch", "instance-resolution").expect("build the Cinch checked-instance runner");
    for size in [0, 1, 17, 129, 4096] {
        std::fs::write(dir.join("nonce.txt"), vec![b'x'; size]).unwrap();
        let output = std::process::Command::new(&exe).current_dir(&dir).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "instance/guard check at nonce {size}; failing group is exit code; project {}\n{}", dir.display(), String::from_utf8_lossy(&output.stderr));
    }
    common::cleanup(&dir);
}
