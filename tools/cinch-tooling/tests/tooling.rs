use cinch_bootstrap::{json::{self,Json},sys};
use cinch_tooling::{bench,layout,module_build,profile,verification};
use std::{collections::BTreeMap,fs,path::Path};
fn parse(s:&str)->Json{json::parse(s).unwrap()}
fn fixture()->sys::TempDir{let dir=sys::TempDir::new("cinch-tooling-tests-").unwrap();for part in verification::PARTS{fs::create_dir(dir.path().join(part)).unwrap();}dir}
#[test]
fn graph_has_deterministic_order_and_transitive_closure(){let sources=BTreeMap::from([("Main.cinch".into(),b"module Main where\n  import B\n  import A\n".to_vec()),("B.cinch".into(),b"module B where\n  import A\n  import B\n  import External\n".to_vec()),("A.cinch".into(),b"module A where\n".to_vec())]);let graph=module_build::module_graph(sources).unwrap();assert_eq!(graph.order,["A","B","Main"]);assert_eq!(graph.imports["B"],["A"]);assert_eq!(graph.closure["Main"],["A","B"]);}
#[test]
fn graph_reports_import_cycle_path(){let sources=BTreeMap::from([("A.cinch".into(),b"  import B\n".to_vec()),("B.cinch".into(),b"  import A\n".to_vec())]);assert!(module_build::module_graph(sources).err().unwrap().contains("A -> B -> A"));}
#[test]
fn fnv_matches_interface_source_hash(){assert_eq!(module_build::fnv_decimal(b""),"14695981039346656037");assert_eq!(module_build::fnv_decimal(b"hello"),"11831194018420276491");}
#[test]
fn abi_delta_keeps_only_changed_facts(){let base=parse(r#"{"constructors":{"same":1,"changed":1},"dictionaries":{"old":2},"method_families":[{"class":"A","slots":1}]}"#);let produced=parse(r#"{"units":["unit"],"facts":{"constructors":{"same":1,"changed":3},"dictionaries":null,"method_families":[{"class":"A","slots":1},{"class":"B","slots":2}]}}"#);let delta=module_build::delta_of("M","contract",&produced,&base).unwrap();assert_eq!(delta.get("constructors"),Some(&parse(r#"{"changed":3}"#)));assert_eq!(delta.get("dictionaries"),Some(&parse("{}")));assert_eq!(delta.get("method_families"),Some(&parse(r#"[{"class":"B","slots":2}]"#)));}
#[test]
fn manifest_merge_replaces_families_and_prepends_interfaces(){let base=parse(r#"{"units":["base"],"constructors":{"C":0},"dictionaries":{},"method_families":[{"class":"A","slots":1},{"class":"B","slots":1}],"interfaces":[]}"#);let delta=parse(r#"{"module":"M","iface_hash":"hash","units":["module"],"constructors":{"C":2},"dictionaries":{"D":1},"method_families":[{"class":"A","slots":2}]}"#);let rows=BTreeMap::from([("M".into(),("M".into(),"hash".into(),parse(r#"{"module":"M"}"#)))]);let merged=module_build::merge_manifest(&base,&[delta],&rows,"123").unwrap();assert_eq!(merged.get("units"),Some(&parse(r#"["base","module"]"#)));assert_eq!(merged.get("method_families"),Some(&parse(r#"[{"class":"A","slots":2},{"class":"B","slots":1}]"#)));assert_eq!(merged.get_str("object_content_hash"),Some("123"));assert_eq!(base.get("constructors"),Some(&parse(r#"{"C":0}"#)));}
#[test]
fn snapshot_detects_mutations_and_added_inputs(){let root=fixture();let evidence=sys::TempDir::new("cinch-evidence-").unwrap();fs::write(root.path().join("compiler/A.cinch"),"module A where\n").unwrap();fs::write(root.path().join("tools/Cargo.toml"),"[package]\n").unwrap();let(snapshot,manifest)=verification::capture(root.path(),evidence.path()).unwrap();verification::audit(&snapshot,&manifest).unwrap();fs::write(snapshot.join("compiler/A.cinch"),"changed").unwrap();assert!(verification::audit(&snapshot,&manifest).unwrap_err().contains("compiler/A.cinch"));fs::write(snapshot.join("compiler/A.cinch"),"module A where\n").unwrap();fs::write(snapshot.join("compiler/B.cinch"),"added").unwrap();assert!(verification::audit(&snapshot,&manifest).is_err());}
#[test]
fn generated_cache_and_brand_inputs_are_excluded(){let root=fixture();let before=verification::inputs(root.path()).unwrap();for relative in ["seed/target/release/cinch","tools/test/target/debug/tool","design/brand/logo.svg","experiments/malleable-syntax/examples/.generated/Main.cinch","experiments/malleable-syntax/editor/tree-sitter-project/src/parser.c"]{let path=root.path().join(relative);fs::create_dir_all(path.parent().unwrap()).unwrap();fs::write(path,"generated").unwrap();}assert_eq!(verification::inputs(root.path()).unwrap(),before);}
#[cfg(unix)]#[test]
fn snapshots_follow_internal_links_but_reject_escapes_and_cycles(){use std::os::unix::fs::symlink;let root=fixture();let evidence=sys::TempDir::new("cinch-snapshot-links-").unwrap();fs::create_dir(root.path().join("compiler/real")).unwrap();fs::write(root.path().join("compiler/real/A.cinch"),"original").unwrap();symlink("real",root.path().join("compiler/linked")).unwrap();let(snapshot,manifest)=verification::capture(root.path(),evidence.path()).unwrap();assert!(!fs::symlink_metadata(snapshot.join("compiler/linked")).unwrap().file_type().is_symlink());fs::write(root.path().join("compiler/real/A.cinch"),"live edit").unwrap();verification::audit(&snapshot,&manifest).unwrap();assert_eq!(fs::read_to_string(snapshot.join("compiler/linked/A.cinch")).unwrap(),"original");symlink("..",root.path().join("compiler/real/cycle")).unwrap();assert!(verification::inputs(root.path()).unwrap_err().contains("cycle"));fs::remove_file(root.path().join("compiler/real/cycle")).unwrap();let outside=sys::TempDir::new("cinch-outside-").unwrap();symlink(outside.path(),root.path().join("compiler/outside")).unwrap();assert!(verification::inputs(root.path()).unwrap_err().contains("leaves"));}
#[test]
fn frozen_gates_keep_serial_dependencies_and_private_targets(){let root=fixture();for name in ["cinch-bootstrap","cinch-tooling","cinch-malleable"]{let path=root.path().join("tools").join(name);fs::create_dir_all(&path).unwrap();fs::write(path.join("Cargo.toml"),"").unwrap();}let evidence=Path::new("/tmp/evidence");let gates=verification::gates(root.path(),evidence);let names:Vec<_>=gates.iter().map(|g|g.name.as_str()).collect();assert!(names.iter().position(|n|*n=="compiler-bin-build")<names.iter().position(|n|*n=="malleable-syntax"));let syntax=gates.iter().find(|g|g.name=="malleable-syntax").unwrap();assert!(syntax.command[0].ends_with("tooling/verify-malleable.sh"));assert!(syntax.command.contains(&"/tmp/evidence/cargo/compiler/debug/cinch".into()));let compiler=gates.iter().find(|g|g.name=="compiler").unwrap();let runtime=gates.iter().find(|g|g.name=="runtime").unwrap();assert!(compiler.command.contains(&"/tmp/evidence/cargo/compiler".into()));assert!(runtime.command.contains(&"/tmp/evidence/cargo/runtime".into()));assert!(gates.iter().all(|g|!g.command.iter().any(|w|w.contains("python"))));}
#[test]
fn verification_rejects_reusing_evidence_before_capture(){let root=fixture();let evidence=sys::TempDir::new("cinch-evidence-reuse-").unwrap();fs::write(evidence.path().join("prior"),"receipt").unwrap();assert!(verification::verify(root.path(),evidence.path()).unwrap_err().contains("already exists"));}
#[test]
fn cargo_timings_sum_all_completed_builds(){let text="   Finished release [optimized] target(s) in 1m 2.50s\nnoise\nFinished dev target(s) in 0.25s\n";assert_eq!(profile::cargo_seconds(text),62.75);assert_eq!(profile::nearest_rank(&[3.0,1.0,2.0],0.95),3.0);assert_eq!(profile::median(&[1.0,4.0,2.0,3.0]),2.5);}
#[test]
fn trace_prefers_comparable_rollups(){let trace=parse(r#"{"traceEvents":[{"name":"ExecuteCompiler","dur":1000000},{"name":"Total ExecuteCompiler","dur":2000000},{"name":"Total Optimizer","dur":500000}]}"#);let summary=profile::summarize_trace(&trace).unwrap();assert_eq!(cinch_tooling::number(summary.get("ExecuteCompiler").unwrap()),1.0);assert_eq!(cinch_tooling::number(summary.get("Optimizer").unwrap()),0.5);}
#[test]
fn sample_markers_preserve_depth_and_self_counts(){let report="Call graph:\n    100 root  (in cinch)\n      + 80 child  (in cinch)\n        ! 50 grandchild  (in cinch)\nTotal number in stack\n";let parsed=profile::parse_sample(report,15,None);assert_eq!(parsed.get_i64("samples"),Some(100));let selfs=parsed.get("self").unwrap().as_array().unwrap();assert!(selfs.contains(&parse(r#"["root",20.0]"#)));assert!(selfs.contains(&parse(r#"["child",30.0]"#)));assert!(selfs.contains(&parse(r#"["grandchild",50.0]"#)));}
#[test]
fn unresolved_sample_frames_use_link_time_symbol_offsets(){let symbols=vec![(0x100001000,"_start".into()),(0x100001100,"_work".into())];assert_eq!(profile::resolve_frame("??? (in cinch) load address 0x105000000 + 0x110",Some(&symbols)),"work");assert!(profile::parse_sample("no graph",15,None).get("error").is_some());}
#[test]
fn workloads_retain_all_leaves_and_definitions(){let directory=sys::TempDir::new("cinch-profile-workloads-").unwrap();for name in ["many-small","wide-graph","deep-chain","huge-module"]{let file=profile::workload(name,directory.path()).unwrap();let source=fs::read_to_string(file).unwrap();assert!(source.contains("main: Int"));assert!(source.contains("main ="));if name=="huge-module"{assert!(source.contains("def199 1"));}if name=="wide-graph"{assert!(source.contains("leaf39/leaf39"));}}assert!(profile::workload("unknown",directory.path()).is_err());}
#[test]
fn staged_check_commands_require_explicit_provider(){let directory=sys::TempDir::new("cinch-check-command-").unwrap();let compiler=directory.path().join("cinch");assert!(profile::check_commands(&compiler,"pipeline",Path::new("s.cinch"),Path::new("o.ll"),Path::new("diag")).is_err());for name in ["base.cpk","base-objects.json"]{fs::write(directory.path().join(name),"").unwrap();}let commands=profile::check_commands(&compiler,"pipeline",Path::new("s.cinch"),Path::new("o.ll"),Path::new("diag")).unwrap();assert!(commands["emit-ir"].contains(&"--objects".into()));let seed=profile::check_commands(&compiler,"seed",Path::new("s.cinch"),Path::new("o.ll"),Path::new("diag")).unwrap();assert_eq!(&seed["check"][1..],["check","s.cinch"]);}
#[test]
fn layout_classifies_live_and_historical_records(){assert_eq!(layout::category_of("runtime-results.json"),"runtime");assert_eq!(layout::category_of("arbitrary.json"),"other");assert!(layout::live_text("compiler/pins/a.json"));assert!(!layout::live_text("compiler/evidence/other/a.json"));let root=sys::TempDir::new("cinch-layout-").unwrap();let organized=BTreeMap::from([("pin.json".into(),vec!["compiler/pins/pin.json".into()])]);let sample=concat!("`../boot","strap/pin.json` /elsewhere/boot","strap/pin.json build/boot","strap/cache.json");let errors=layout::reference_errors("README.md",sample,root.path(),&organized);assert_eq!(errors.len(),2);assert!(errors.iter().any(|e|e.contains("moved to compiler/pins")));assert!(!errors.iter().any(|e|e.contains("/elsewhere")));}
#[test]
fn benchmark_detects_cpu_regression_and_workload_mismatch(){let previous=parse(r#"{"schema":1,"cli":"seed","host":{},"timings":{"a":{"cpu_ms":10,"wall_ms":20}}}"#);let current=parse(r#"{"schema":1,"cli":"seed","host":{},"timings":{"a":{"cpu_ms":12,"wall_ms":100}}}"#);assert_eq!(bench::cpu_regressions(&previous,&current,0.15).unwrap().len(),1);assert!(bench::cpu_regressions(&previous,&current,0.3).unwrap().is_empty());let mismatch=parse(r#"{"schema":1,"cli":"pipeline","host":{},"timings":{}}"#);assert!(bench::cpu_regressions(&previous,&mismatch,0.15).is_err());assert!(bench::fixture_case(2).contains("'symbol00001 -> 1"));}

#[test]
fn editor_query_checks_reject_bad_nodes_strings_and_parentheses(){
 let(names,strings)=cinch_tooling::editors::query_names("(unit_name) @name ; comment\n[\"unit\" \"end\"]\n(#match? @name \"^prefix\")");
 assert!(names.contains("unit_name"));
 assert!(strings.contains("unit"));
 assert!(!strings.contains("^prefix"));
 assert!(cinch_tooling::editors::balanced("(name \"(\")"));
 assert!(!cinch_tooling::editors::balanced("(name"));
 assert!(!cinch_tooling::editors::balanced(")"));
}

#[test]
fn editor_structural_checks_use_the_actual_repository_files(){
 let root=Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
 assert_eq!(cinch_tooling::editors::sublime(root).unwrap(),0);
 assert_eq!(cinch_tooling::editors::zed(root).unwrap(),0);
}

#[test]
fn real_stage_tooling_gates_follow_fixed_point_and_share_only_tooling_cache(){
 let gates=verification::gates(Path::new("/source"),Path::new("/evidence"));
 let fixed=gates.iter().position(|g|g.name=="self-hosting").unwrap();
 let tooling:Vec<_>=gates.iter().enumerate().filter(|(_,g)|g.name=="tooling"||g.name.starts_with("tooling-")).collect();
 assert_eq!(tooling.len(),7);
 for(index,gate)in tooling{
  assert!(index>fixed);
  let at=gate.command.iter().position(|a|a=="--target-dir").unwrap();
  assert_eq!(gate.command[at+1],"/evidence/cargo/tooling");
  assert!(gate.command.iter().any(|a|a=="--locked"));
 }
 assert!(gates.iter().position(|g|g.name=="run-stage3-lsp").unwrap()>fixed);
}

#[test]
fn compiler_architecture_lint_enforces_budgets_layers_and_facades(){
 let root=sys::TempDir::new("cinch-arch-lint-").unwrap();
 let comp=root.path().join("compiler/cinch");
 fs::create_dir_all(comp.join("core")).unwrap();
 fs::create_dir_all(comp.join("runtime-ir")).unwrap();
 fs::create_dir_all(comp.join("infer")).unwrap();
 // 1. Facade module + illegal internal consumer
 fs::write(comp.join("core.cinch"),"export module cinch/core/syntax\n").unwrap();
 fs::write(comp.join("core/syntax.cinch"),"import cinch/parse/decl\n").unwrap();
 // 2. Backend -> infer.* inversion + infer.* -> tv.* inversion + oversized new module
 fs::write(comp.join("runtime-ir/expr.cinch"),"import cinch/infer/driver\nimport cinch/core\n").unwrap();
 fs::write(comp.join("infer/driver.cinch"),"import cinch/tv/driver\n").unwrap();
 let big="-- line\n".to_string()+&"-- line\n".repeat(layout::DEFAULT_MODULE_MAX_LOC+5);
 fs::write(comp.join("too-big.cinch"),big).unwrap();

 let errors=layout::check_compiler_architecture(root.path()).unwrap();
 assert!(errors.iter().any(|e|e.contains("cinch/too-big.cinch")&&e.contains("exceeds ceiling")),"{errors:?}");
 assert!(errors.iter().any(|e|e.contains("cinch/runtime-ir/expr.cinch")&&e.contains("legacy facade cinch/core")),"{errors:?}");
 assert!(errors.iter().any(|e|e.contains("cinch/runtime-ir/expr.cinch")&&e.contains("cinch/infer/driver")),"{errors:?}");
 assert!(errors.iter().any(|e|e.contains("cinch/core/syntax.cinch")&&e.contains("cinch/parse/decl")),"{errors:?}");
 assert!(errors.iter().any(|e|e.contains("cinch/infer/driver.cinch")&&e.contains("cinch/tv/driver")),"{errors:?}");

 // Real repo tree must pass cleanly.
 let repo=Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
 assert_eq!(layout::check_compiler_architecture(repo).unwrap(),Vec::<String>::new());
}

#[test]
fn compiler_layout_rejects_stray_regression_programs_and_archives() {
    let root = sys::TempDir::new("cinch-layout-").unwrap();
    let compiler = root.path().join("compiler");
    for dir in ["cinch", "programs", "evidence"] {
        fs::create_dir_all(compiler.join(dir)).unwrap();
    }
    assert!(layout::check_layout(root.path()).unwrap().is_empty());
    fs::write(compiler.join("scratch.cinch"), "").unwrap();
    fs::create_dir(compiler.join("repros")).unwrap();
    let errors = layout::check_layout(root.path()).unwrap();
    assert!(errors.iter().any(|e| e.contains("compiler/scratch.cinch")));
    assert!(errors.iter().any(|e| e.contains("compiler/repros")));
}
