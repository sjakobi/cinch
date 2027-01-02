mod common;

use common::{cinch_corpus, external_frontend, source_frontend};

#[test]
fn nested_instance_reaches_the_back_edge_of_a_long_cycle() {
    let source = cinch_corpus::source("dict_specialization", "cycle");
    let (code, _, ir) = source_frontend::run_project_with_ir(source).unwrap();
    assert_eq!(code, 42);
    if external_frontend::configured().unwrap().is_none() {
        return;
    }
    let names = [
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta",
    ];
    for (name, next) in names.iter().zip(names.iter().cycle().skip(1)) {
        let marker = format!(".{name}$dict");
        let workers: Vec<_> = ir
            .split("\ndefine ")
            .filter(|definition| {
                definition
                    .lines()
                    .next()
                    .is_some_and(|line| line.contains(&marker))
            })
            .map(|definition| definition.split("\n}").next().unwrap())
            .collect();
        // Inspect both the entry wrapper and its private tail worker.
        let edge = format!(".{next}$dict");
        assert!(
            workers.iter().any(|body| body.contains(&edge)),
            "missing specialized edge from {name} to {next}"
        );
        for body in workers {
            assert!(!body.contains("@__apply"), "indirect dispatch in {body}");
        }
    }
}

fn assert_dict_kernel_inlined(ir: &str) {
    let kernel_bodies: Vec<_> = ir
        .split("\ndefine ")
        .filter(|definition| {
            definition
                .lines()
                .next()
                .is_some_and(|line| line.contains("dict$2dkernel") || line.contains("dict-kernel"))
        })
        .map(|definition| definition.split("\n}").next().unwrap())
        .collect();
    assert!(
        !kernel_bodies.is_empty(),
        "missing dict-kernel definition in emitted IR"
    );
    let forbidden = [
        "@__apply",
        ".mk(",
        ".dictionary(",
        "algebra$2fbits",
        "data$2fmachine",
        "Bits_Flags",
        "Eq_Flags",
        "Eq_Idx",
        "Ord_Idx",
        "mask$2deq",
        "mask-eq",
        "Eq_Tuple2",
        "Eq_Option",
    ];
    for body in kernel_bodies {
        for needle in forbidden {
            assert!(
                !body.contains(needle),
                "unexpected `{needle}` in inlined dict-kernel IR:\n{body}"
            );
        }
    }
}

#[test]
fn simple_dicts_and_bits_inline_without_dict_allocs() {
    let source = cinch_corpus::source("dict_specialization", "simple_dicts_inline");
    let (code, _, ir) = source_frontend::run_project_with_ir(source).unwrap();
    assert_eq!(code, 42);
    if external_frontend::configured().unwrap().is_none() {
        return;
    }
    assert_dict_kernel_inlined(&ir);
}

#[test]
fn cross_module_dicts_and_bits_inline_in_whole_scope() {
    let source = cinch_corpus::source("dict_specialization", "cross_module_dicts");
    let files = cinch_corpus::project_files("dict_specialization", source);
    let (code, _, ir) = source_frontend::run_project_ir_at_scope(&files, true).unwrap();
    assert_eq!(code, 42);
    if external_frontend::configured().unwrap().is_none() {
        return;
    }
    assert_dict_kernel_inlined(&ir);
}

#[test]
fn unused_callers_cannot_starve_a_live_dictionary_worker() {
    // More distinct keys than both old eight-worker budgets combined.
    let template = cinch_corpus::source("dict_specialization", "demand");
    let instance = cinch_corpus::source("dict_specialization", "demand_2");
    let caller = cinch_corpus::source("dict_specialization", "demand_3");
    let render = |text, i: usize| cinch_corpus::fill(text, &[("i", &i.to_string())]);
    let instances = (0..=16)
        .map(|i| render(instance, i))
        .collect::<Vec<_>>()
        .join("\n");
    let unused = (0..16)
        .map(|i| render(caller, i))
        .collect::<Vec<_>>()
        .join("\n");
    for (before, after) in [(unused.as_str(), ""), ("", unused.as_str())] {
        let source = cinch_corpus::fill(
            template,
            &[
                ("instances", &instances),
                ("before", before),
                ("after", after),
            ],
        );
        let (code, _, ir) = source_frontend::run_project_with_ir(&source).unwrap();
        assert_eq!(code, 42);
        if external_frontend::configured().unwrap().is_some() {
            assert!(ir
                .lines()
                .any(|line| line.contains("call ") && line.contains(".loop$dict")));
            assert!(!ir
                .lines()
                .any(|line| line.contains("call ") && line.contains(".loop.r")));
        }
    }
}

#[path = "common/separate_provider.rs"]
mod separate_provider;

fn run_import(case: &str, provider: &str, release: bool) -> Option<String> {
    let entry = cinch_corpus::source("dict_specialization", case);
    let files = cinch_corpus::project_files("dict_specialization", entry);
    let dir = common::project(case, &files);
    if release {
        separate_provider::build_with_client_flags(&dir, provider, &["--release"]);
    } else {
        separate_provider::build(&dir, provider);
    }
    let output = std::process::Command::new(dir.join("program"))
        .env("CINCH_LEAK_CHECK", "1")
        .env("CINCH_RC_DEBUG", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(42), "{case}: {stderr}");
    assert!(stderr.contains("leaked=0"), "{case}: {stderr}");
    let ir = external_frontend::configured()
        .unwrap()
        .map(|_| std::fs::read_to_string(dir.join("program.ll")).unwrap());
    common::cleanup(&dir);
    ir
}

#[test]
fn nested_client_instances_specialize_an_imported_recursive_worker() {
    if let Some(ir) = run_import("imported_stepper", "Stepper.cinch", true) {
        let marker = "run$2dsteps$dict";
        assert!(ir
            .lines()
            .any(|line| line.contains("call ") && line.contains(marker)));
        let body = ir
            .split("\ndefine ")
            .find(|f| f.lines().next().is_some_and(|line| line.contains(marker)))
            .expect("client-local specialized worker");
        assert!(!body.contains("@__apply"), "indirect dispatch in {body}");
    }
}

#[test]
fn scoped_self_call_owns_the_fresh_tail_argument_after_fusion() {
    // Module lowering keeps the elaborated call prefix until RuntimeIr.
    // In whole-program lowering PE can expose the edge before ANF instead.
    run_import("scoped_tail", "Queue.cinch", false);
}
