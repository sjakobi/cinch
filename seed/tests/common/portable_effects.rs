//! Exercise the real interface writer, importer and witness replay.
use super::{example, read_api};
use crate::common::source_frontend::check_package_document;
use serde_json::{json, Value};

fn rule<'a>(doc: &'a mut Value, symbol: &str) -> &'a mut Value {
    let rows = doc["exports"]["effect_refinements"].as_array_mut().unwrap();
    let row = rows
        .iter_mut()
        .skip(1)
        .find(|row| row[0] == symbol)
        .unwrap();
    &mut row[1]
}

#[test]
fn reexported_actuals_preserve_provenance_and_branch_conditions() {
    let (api, wire) =
        check_package_document(example("portable_api"), "Api", example("portable_client")).unwrap();
    let mut doc: Value = serde_json::from_str(&wire).unwrap();
    assert_eq!(
        doc["exports"]["effect_refinements"][0],
        "cinch/invocation/2"
    );
    let arg = |i| json!(["arg", i]);
    let once = json!(["call", 0, [arg(1)]]);
    assert_eq!(rule(&mut doc, "Api.apply"), &json!([2, once]));
    assert_eq!(
        rule(&mut doc, "Api.twice"),
        &json!([2, ["call", 0, [once]]])
    );
    let guarded = json!([
        3,
        [
            "if",
            ["call", 0, [arg(2)]],
            ["call", 1, [arg(2)]],
            ["ctor", "False"]
        ]
    ]);
    for name in ["Api.choose", "Api.decide"] {
        assert_eq!(rule(&mut doc, name), &guarded);
    }
    assert_eq!(
        rule(&mut doc, "Api.relay"),
        &json!([3, ["global", "Api.choose", [arg(2), arg(1), arg(0)]]])
    );
    assert_eq!(
        rule(&mut doc, "Api.reduce"),
        &json!([3, ["global", "data/list.foldl", [arg(2), arg(0), arg(1)]]])
    );
    // Repack each mutation, including a freshly computed outer digest.
    // Malformed positions and arity, stale guards and duplicated calls
    // must all be rejected before the client can use the contract.
    for replacement in [
        json!([3, arg(4)]),
        json!([2, arg(1)]),
        json!([
            3,
            [
                "if",
                ["call", 1, [arg(2)]],
                ["call", 0, [arg(2)]],
                ["ctor", "False"]
            ]
        ]),
        Value::Null,
    ] {
        let mut bad = doc.clone();
        *rule(&mut bad, "Api.choose") = replacement;
        assert!(read_api(&bad).is_err());
    }
    let mut dropped = doc.clone();
    *rule(&mut dropped, "Api.twice") = json!([2, once]);
    assert!(read_api(&dropped).is_err());

    // A compatible edit to the witness and contract changes the public
    // identity, even with unchanged function types. Schema 10 migration
    // checks both documents and then drops the witness and its contract.
    let mut changed = doc.clone();
    let body = changed["exports"]["native_module"]["declarations"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row[0] == "DFun" && row[1] == "i.Api$2echoose")
        .unwrap();
    body[2][0][1][1][1][1] = "k".into();
    assert!(read_api(&changed).is_err());
    rule(&mut changed, "Api.choose")[1][1][1] = 1.into();
    let edited = read_api(&changed).unwrap();
    if doc["schema"] != 10 {
        assert_ne!(api.iface_hash(), edited.iface_hash());
    }

    // Only the two-argument projection was expressible in version 1.
    doc["exports"]["effect_refinements"] = json!(["cinch/invocation/1", ["Api.discard", "unused"]]);
    read_api(&doc).unwrap();
    doc["exports"]["effect_refinements"][1][1] = "foldl".into();
    assert!(read_api(&doc).is_err());
}

#[test]
fn a_second_invocation_must_use_the_first_result() {
    let result = check_package_document(example("portable_api"), "Api", example("portable_bad"));
    match result {
        Err(message) => assert!(message.contains("undeclared-diverges"), "{message}"),
        Ok(_) => panic!("a second invocation can enter the looping branch"),
    }
}

#[test]
fn an_imported_callback_can_be_observed() {
    match check_package_document(
        example("portable_api"),
        "Api",
        example("portable_remote_bad"),
    ) {
        Err(message) => assert!(message.contains("undeclared-diverges"), "{message}"),
        Ok(_) => panic!("a directly invoked imported callback can loop"),
    }
}
