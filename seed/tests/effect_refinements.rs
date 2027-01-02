//! Shared runtime-effect decisions and actual interface round trips.
mod common;
#[path = "common/nested_progress.rs"]
mod nested_progress;
#[path = "common/portable_effects.rs"]
mod portable_effects;

use common::cinch_corpus::source;
use common::source_frontend::{check_package_document, check_sources};

fn example(name: &str) -> &'static str {
    source("effect_refinements", name)
}

fn refuses(name: &str, reason: &str) {
    let msg = check_sources(example(name), "Main.cinch").expect_err(name);
    assert!(msg.contains(reason), "{name}: {msg}");
}

#[test]
fn application_demand() {
    check_sources(example("demand"), "Main.cinch").unwrap();
    refuses("strict", "undeclared-diverges");
    refuses("unknown", "undeclared-diverges");
}

#[test]
fn fold_descent() {
    check_sources(example("children"), "Main.cinch").unwrap();
    refuses("parent", "terminat");
    refuses("strict_seed", "terminat");
}

// A stage emits the package-only schema. Recompute the original
// contract identity so that a mutation must fail replay, not hashing.
fn read_api(doc: &serde_json::Value) -> Result<cinch::interface::Iface, String> {
    use cinch_bootstrap::{json, module_build::fnv_decimal, pack_interfaces::pack};
    if doc["schema"] != 10 {
        return cinch::interface::Iface::from_json(&doc.to_string()).map_err(|e| e.to_string());
    }
    let raw = json::parse(&doc.to_string()).unwrap();
    let mut contract = raw.clone();
    let fields = contract.as_object_mut().unwrap();
    for field in ["compiler", "source_hash"] {
        fields.insert(field.into(), json::Json::Str(String::new()));
    }
    fields.insert("units".into(), json::Json::Array(Vec::new()));
    let hash = fnv_decimal(contract.to_canonical().as_bytes());
    let bytes = pack(&[("Api".to_string(), hash, raw)], None).unwrap();
    let dir = common::project("effect-replay", &[]);
    let path = dir.join("test.cpk");
    std::fs::write(&path, bytes).unwrap();
    let read = cinch::interface::read_package(&path);
    common::cleanup(&dir);
    read.map(|mut rows| rows.remove(0).0)
        .map_err(|e| e.to_string())
}

#[test]
fn checked_interface() {
    let (api, document) =
        check_package_document(example("package"), "Api", example("client")).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&document).unwrap();
    let mut renamed = json.clone();
    let defs = renamed["exports"]["native_module"]["declarations"]
        .as_array_mut()
        .unwrap();
    let ignore = defs
        .iter_mut()
        .find(|row| row[0] == "DFun" && row[1] == "i.Api$2eignore")
        .unwrap();
    ignore[2][0][0][0][1] = "unusedCallback".into();
    let same = read_api(&renamed).unwrap();
    assert_eq!(same.iface_hash(), api.iface_hash());
    if json["schema"] != 10 {
        assert_ne!(same.body_hash(), api.body_hash());
    }
    let rows = &mut json["exports"]["effect_refinements"];
    use serde_json::json;
    assert_eq!(rows[0], "cinch/invocation/2");
    let arg = |i| json!(["arg", i]);
    assert_eq!(
        rows[1],
        json!([
            "Api.forward",
            [
                2,
                ["global", "data/list.foldl", [arg(0), ["int", "0"], arg(1)]]
            ]
        ])
    );
    assert_eq!(rows[2], json!(["Api.ignore", [2, arg(1)]]));
    assert_eq!(
        rows[3],
        json!([
            "Api.relay",
            [2, ["global", "Api.forward", [arg(0), arg(1)]]]
        ])
    );
    rows[1][1] = json!([2, arg(1)]);
    assert!(read_api(&json).is_err());
    json["exports"]["effect_refinements"][0] = "unknown".into();
    let future = read_api(&json).unwrap();
    let migrated = json["schema"] == 10;
    if !migrated {
        assert_ne!(future.iface_hash(), api.iface_hash());
    }
    json["exports"]
        .as_object_mut()
        .unwrap()
        .remove("effect_refinements");
    let old = read_api(&json).unwrap();
    if migrated {
        assert_eq!(old.iface_hash(), api.iface_hash());
    } else {
        assert_ne!(old.iface_hash(), api.iface_hash());
    }
}

#[test]
fn forwarded_shutdown() {
    use common::cinch_corpus::fill;
    let stage = common::external_frontend::configured().unwrap().is_some();
    let (row, poll) = if stage {
        ("[Async r, Cancel r, IO r]", "pollCancel")
    } else {
        ("[IO r]", "poll-cancel")
    };
    for case in ["poll_exit", "poll_both"] {
        let body = fill(example(case), &[("poll", poll)]);
        let text = fill(example("forward_worker"), &[("body", &body), ("row", row)]);
        let result = check_sources(&text, "Main.cinch");
        if case == "poll_exit" {
            result.unwrap();
        } else {
            let msg = result.unwrap_err();
            assert!(msg.contains("shutdown"), "{msg}");
        }
    }
}

#[test]
fn task_shutdown() {
    use common::cinch_corpus::fill;
    let stage = common::external_frontend::configured().unwrap().is_some();
    let (template, poll) = example(if stage { "worker_stage" } else { "worker_seed" })
        .split_once("-- poll")
        .unwrap();
    for (case, expected, wrapped) in [
        ("poll_exit", true, true),
        ("poll_both", false, true),
        ("poll_exit", true, false),
        ("poll_alias", true, false),
        ("poll_absent", false, false),
        ("poll_both", false, false),
        ("poll_discard", false, false),
        ("poll_hidden", false, false),
        ("poll_cleanup", true, false),
        ("poll_stuck", false, false),
        ("poll_inverted", false, false),
        ("poll_unrelated", false, false),
    ] {
        let body = fill(example(case), &[("poll", poll.trim())]);
        let launch = example(if wrapped {
            "launch_closure"
        } else {
            "scope_background"
        });
        let text = fill(template, &[("body", &body), ("launch", launch)]);
        match check_sources(&text, "Main.cinch") {
            Ok(()) => assert!(expected, "{case} wrongly accepted"),
            Err(msg) => assert!(
                !expected && msg.contains("shutdown"),
                "{case} failed with {msg}"
            ),
        }
    }
}

#[test]
fn reachable_actions() {
    for case in ["elements", "short_circuit"] {
        check_sources(example(case), "Main.cinch").unwrap_or_else(|e| panic!("{case}: {e}"));
    }
    for case in ["more", "element_counterexample", "present"] {
        refuses(case, "undeclared-diverges");
    }
}

#[test]
fn producer_progress() {
    for case in ["stream", "skip"] {
        let result = common::source_frontend::check_project_source(example(case));
        if case == "stream" {
            result.unwrap();
        } else {
            assert!(result.unwrap_err().contains("undeclared-diverges"));
        }
    }
}

#[test]
fn scope_progress() {
    let stage = common::external_frontend::configured().unwrap().is_some();
    let template = example(if stage { "scope_stage" } else { "scope_seed" });
    for (name, accepts) in [
        ("scope_background", true),
        ("scope_foreground", false),
        ("scope_timer", true),
        ("scope_winner", true),
        ("scope_losers", false),
    ] {
        let text = common::cinch_corpus::fill(template, &[("launch", example(name))]);
        match check_sources(&text, "Main.cinch") {
            Ok(()) => assert!(accepts, "{name} wrongly accepted"),
            Err(msg) => assert!(
                !accepts && msg.contains("undeclared-diverges"),
                "{name}: {msg}"
            ),
        }
    }
}

#[test]
fn application_results_and_distinct_call_contexts() {
    check_sources(example("higher_order_pair"), "Main.cinch").unwrap();
    for case in [
        "higher_order_safe",
        "higher_order_beta",
        "higher_order_beta_bad",
        "higher_order_pass_bad",
        "higher_order_changed",
        "higher_order_split",
        "higher_order_unknown",
        "higher_order_strict",
        "higher_order_named",
    ] {
        let program =
            common::cinch_corpus::fill(example("higher_order"), &[("body", example(case).trim())]);
        let result = check_sources(&program, "Main.cinch");
        if matches!(case, "higher_order_safe" | "higher_order_beta") {
            result.unwrap();
        } else {
            let msg = result.expect_err(case);
            assert!(msg.contains("undeclared-diverges"), "{case}: {msg}");
        }
    }
}

#[test]
fn same_source_as_the_portable_client() {
    // Reuse both halves of the interface tests verbatim. The only
    // change is whether the dependency comes from source or a package.
    let (api, _) = example("portable_api").split_once("-- entry").unwrap();
    let check = |client| check_sources(&[api, example(client)].concat(), "Main.cinch");
    check("portable_client").unwrap();
    for case in ["portable_bad", "portable_remote_bad"] {
        let msg = check(case).expect_err(case);
        assert!(msg.contains("undeclared-diverges"), "{msg}");
    }
}
