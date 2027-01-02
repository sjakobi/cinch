//! Versioned interface bodies retain actual defining identity and dependencies.
mod common;

use cinch::interface::{Iface, SCHEMA_VERSION};
use common::source_frontend::check_source_interfaces;
use cinch::total::{CheckedGraph, Definition, Expr, Sort};

#[test]
fn exported_bodies_are_closed_versioned_contracts_for_the_defining_value() {
    let source = common::cinch_corpus::source("interface_total_bodies", "exported_bodies_are_closed_versioned_contracts_for_the_defining_value");
    let unmarked = source.replace("  #[diverges]\n", "");
    let refusal = check_source_interfaces(&unmarked, "body-interfaces.cinch")
        .err().expect("unchecked recursion must not supply totality authority");
    assert!(refusal.contains("`loop` is not proved terminating"), "{refusal}");
    let interfaces = check_source_interfaces(source, "body-interfaces.cinch").unwrap();
    let a = interfaces.iter().find(|i| i.module == "A").unwrap();
    assert_eq!(a.schema, SCHEMA_VERSION);
    let width = a.exports.values.iter().find(|v| v.name == "width").unwrap();
    let body = width.total_body.as_ref().expect("actual closed width body is a contract");
    assert_eq!(body.get("A.width").unwrap().parameters, [Sort::Nat]);
    assert_eq!(body.get("A.width").unwrap().result, Sort::Nat);
    assert!(body.get("main.main").is_none(), "unrelated seed/user bodies do not enter the contract");
    assert!(a.exports.values.iter().find(|v| v.name == "loop").unwrap().total_body.is_none(), "a pure-looking recursive scheme supplies no totality authority");
    let facade = interfaces.iter().find(|i| i.module == "Facade").unwrap();
    let measure = facade.exports.values.iter().find(|v| v.name == "measure").unwrap();
    assert_eq!(measure.symbol, "A.width");
    assert_eq!(measure.total_body.as_ref(), Some(body));
    // Interface serialization orders imports canonically, independently
    // of the dependency traversal order used while checking.
    let document = a.to_json();
    let decoded = Iface::from_json(&document).unwrap();
    assert_eq!(decoded.to_json(), document);
    assert_eq!(decoded.exports.values.iter().find(|v| v.name == "width").unwrap().total_body.as_ref(), Some(body));
    let changed = check_source_interfaces(&source.replace("then 1 else 4", "then 2 else 4"), "body-interfaces.cinch").unwrap();
    let changed = changed.iter().find(|i| i.module == "A").unwrap();
    assert_ne!(a.iface_hash(), changed.iface_hash(), "actual body changes invalidate semantic consumers despite identical value schemes");
    let string = interfaces.iter().find(|i| i.module == "data/string").unwrap();
    let actual = string.exports.values.iter().find(|v| v.name == "utf8-encode-width").unwrap();
    assert!(actual.total_body.as_ref().unwrap().get("data/string.utf8-encode-width").is_some(),
        "the actual remaining header's measure carries checked semantics");
    let into = string.exports.values.iter().find(|v| v.name == "utf8-encode-into").unwrap();
    let resolved = into.resolved.as_ref().expect("actual remaining dependent measure header is portable");
    assert_eq!(resolved.measures.len(), 1);
    assert_eq!(resolved.measures[0].identity, "data/string.utf8-encode-width");
    assert_eq!(&resolved.measures[0].total_body, actual.total_body.as_ref().unwrap());
    assert!(resolved.measures[0].resolved.measures.is_empty());
    let decoded = Iface::from_json(&string.to_json()).unwrap();
    assert_eq!(decoded.to_json(), string.to_json(), "canonical interface roundtrip");
    assert_eq!(decoded.exports.values.iter().find(|v| v.name == "utf8-encode-into").unwrap().resolved.as_ref(), Some(resolved));


    let mut missing = a.clone();
    missing.schema = SCHEMA_VERSION - 1;
    assert!(Iface::from_json(&missing.to_json()).is_err(), "old readers must not ignore new semantic fields");
    let mut unrelated = a.clone();
    let extra = Definition { identity: "unrelated".into(), parameters: vec![], result: Sort::Nat, body: Expr::Number { sort: Sort::Nat, decimal: "0".into() } };
    let mut definitions = body.definitions().cloned().collect::<Vec<_>>(); definitions.push(extra);
    unrelated.exports.values.iter_mut().find(|v| v.name == "width").unwrap().total_body = Some(CheckedGraph::check(definitions).unwrap());
    assert!(Iface::from_json(&unrelated.to_json()).is_err(), "closed root payloads may not smuggle unrelated definitions");
    let mut wrong_root = a.clone();
    wrong_root.exports.values.iter_mut().find(|v| v.name == "width").unwrap().symbol = "A.different".into();
    assert!(Iface::from_json(&wrong_root.to_json()).is_err());
    let forged = document.replace("\"NatCmp\"", "\"AssumeClassSlot\"");
    assert_ne!(forged, document, "the forged operation must replace a checked comparison");
    assert!(Iface::from_json(&forged).is_err());
}
