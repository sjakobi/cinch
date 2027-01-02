mod common;

use common::cinch_corpus::source;
use common::source_frontend::{check_sources, run_source};

fn run(name: &str) {
    let text = source("shape_syntax", name);
    assert_eq!(
        run_source(text).unwrap_or_else(|e| panic!("{name}: {e}")),
        42
    );
}

fn refuse(name: &str) {
    let text = source("shape_syntax", name);
    let needle = text.split('"').nth(1).unwrap();
    match check_sources(text, "Main.cinch") {
        Err(message) if message.contains(needle) => {}
        other => panic!("{name}: {other:?}"),
    }
}

// Inspect the executed entry point. Generic definitions can legitimately
// remain in the module even when a concrete call is fully specialized.
#[test]
fn static_views() {
    for case in ["inline", "local_partial", "open", "two_shapes"] {
        let src = source("shape_syntax", case);
        let ir = common::source_frontend::emit_optimized_ir(src).unwrap();
        let body = ["main.main", "Main.main", "cinch.typed.main"]
            .iter()
            .find_map(|name| {
                let start = format!("define i64 @\"{name}\"()");
                ir.split_once(&start)?
                    .1
                    .split_once("\n}")
                    .map(|(entry, _)| entry)
            })
            .unwrap_or_else(|| panic!("{case}: missing compiled main"));
        if matches!(case, "inline" | "two_shapes") {
            assert!(
                !body.contains("alloc.") && !body.contains("cinch_alloc"),
                "{case}: {body}"
            );
        }
        for marker in [".dictionary\"", ".dict#h", "@__apply(", "lookup_field"] {
            assert!(!body.contains(marker), "{case}: {marker}\n{body}");
        }
    }
}

#[test]
fn direct_read() {
    // An opaque caller prevents the optimizer from folding a known record
    // literal into a constant before it has to implement the projection.
    run("direct_read");
    let ir =
        common::source_frontend::emit_optimized_ir(source("shape_syntax", "direct_read")).unwrap();
    let reader = ir
        .split("\ndefine ")
        .find(|definition| {
            let header = definition.lines().next().unwrap_or("");
            header.contains("read$2dconfig") || header.contains("read-config")
        })
        .expect("non-inlined reader");
    let body = reader.split_once("\n}").unwrap().0;
    for marker in [
        ".dictionary\"",
        ".dict#h",
        "@__apply(",
        "lookup_field",
        "instance-method:",
        "alloc.",
        "cinch_alloc",
    ] {
        assert!(!body.contains(marker), "{marker} in reader: {body}");
    }
}

#[test]
fn projections() {
    run("slots");
    refuse("bad_projection");
}

#[test]
fn infer_remainder() {
    run("forall");
}

#[test]
fn records() {
    run("records");
}

#[test]
fn sections() {
    run("sections");
}

#[test]
fn sequencing() {
    run("sequencing");
}

#[test]
fn named() {
    run("named");
}

#[test]
fn width() {
    run("width");
}

#[test]
fn inline() {
    run("inline");
    run("two_shapes");
}

#[test]
fn literal_shape_domains_under_quantifiers_and_effects() {
    run("quantified_and_effectful");
}

#[test]
fn open() {
    run("open");
}

#[test]
fn effects() {
    run("effects");
}

#[test]
fn reject_slot_message() {
    refuse("slot_message");
    let text = source("shape_syntax", "slot_many");
    let error = check_sources(text, "Main.cinch").unwrap_err();
    // The seed spells the prelude String with its defining module.
    let diagnostic = error.replace("data/string.String", "String");
    let mut remaining = diagnostic.as_str();
    for piece in [
        "Engine",
        "slot input expected String, found Bool",
        "slot log expected Bool, found String",
        "2 other slots agree",
    ] {
        remaining = remaining
            .split_once(piece)
            .unwrap_or_else(|| panic!("{error}"))
            .1;
    }
}

#[test]
fn reject_cycle() {
    refuse("cycle");
}

#[test]
fn reject_duplicate() {
    refuse("duplicate");
}

#[test]
fn reject_effect_cycle() {
    refuse("effect_cycle");
}

#[test]
fn reject_wrong() {
    refuse("wrong");
}

#[test]
fn reject_missing() {
    refuse("missing");
}

#[test]
fn reject_typo() {
    refuse("typo");
}

#[test]
fn reject_nominal() {
    refuse("nominal");
}

#[test]
fn reject_strict() {
    refuse("strict");
}

#[test]
fn reject_no_exit() {
    refuse("no_exit");
}

#[test]
fn modules() {
    run("modules");
    run("contracts");
    run("exported_function");
    refuse("private_contract");
}
#[test]
fn indexed_views() {
    run("indexed");
    // The pinned string hash puts both dune and fog in bit 5. The
    // candidate passes the mask, but must fail exact label matching.
    refuse("indexed_collision");
}

#[test]
fn caller_records() {
    run("caller");
    run("caller_update");
    run("caller_poly");
    run("caller_partial");
    run("caller_owners");
    refuse("caller_wrong");
    refuse("caller_missing");
}

#[test]
fn public_contracts() {
    let producer = source("shape_syntax", "package");
    let (_, doc) = common::source_frontend::check_package_document(
        producer,
        "Api",
        source("shape_syntax", "consumer"),
    )
    .unwrap();
    let json: serde_json::Value = serde_json::from_str(&doc).unwrap();
    // A client needs the body to specialize the update for its own record.
    let decls = json["exports"]["native_module"]["declarations"]
        .as_array()
        .expect("portable declarations");
    assert!(
        decls
            .iter()
            .any(|d| d[0] == "DFun" && d[1] == "i.Api$2erename"),
        "missing portable rename body"
    );
    let rows = json["exports"]["structural_aliases"]
        .as_array()
        .expect("public aliases");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], "Options");
    assert_eq!(rows[0]["fields"][0]["name"], "port");
    assert_eq!(rows[1]["name"], "App");
    assert_eq!(rows[1]["effects"], "[IO, STM]");
}

#[test]
fn partial() {
    run("partial");
    run("local_partial");
    run("top_partial");
}
#[test]
fn reject_extra() {
    refuse("extra");
}
#[test]
fn nested() {
    run("nested");
}

#[test]
fn reject_duplicate_name() {
    refuse("duplicate_name");
}

#[test]
fn reject_duplicate_effect() {
    refuse("duplicate_effect");
}

#[test]
fn reject_open_alias() {
    refuse("open_alias");
}

#[test]
fn reject_row_change() {
    refuse("row_change");
}

#[test]
fn reject_abstract() {
    refuse("abstract");
}

#[test]
fn surface() {
    run("surface");
}

#[test]
fn documentation_keeps_written_types() {
    let text = source("shape_syntax", "surface");
    let docs = common::stage3_cli::doc_extract(text, Some("Main"), "Main.cinch").unwrap();
    let rendered = common::stage3_cli::doc_render(text, "Main.cinch").unwrap();
    for expected in [
        "error = String",
        "Engine { ..e }",
        "shape Options = { port: Int }",
        "effects App = [IO, STM]",
        "Options -> Int",
        "{ port: Int } -> App Int",
        "forall b {..}",
    ] {
        assert!(rendered.contains(expected), "{expected}: {rendered}");
    }
    assert!(
        !rendered.contains("View$") && !rendered.contains("source$"),
        "{rendered}"
    );
    assert!(docs.orphans.is_empty(), "{:?}", docs.orphans);
}

#[test]
fn checked_documentation_recovers_slot_labels() {
    let text = source("named_type_parameters", "positional_layout");
    let rendered = common::stage3_cli::doc_render(text, "Main.cinch").unwrap();
    assert!(
        rendered.contains("left = Int") && rendered.contains("right = Int"),
        "{rendered}"
    );
}

#[test]
fn manual_examples_match_the_shared_corpus() {
    let reference = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../reference");
    for (file, cases) in [
        (
            "03-expressions-and-patterns.md",
            &[
                "sections",
                "records",
                "sequencing",
                "named",
                "partial",
                "local_partial",
                "contracts",
                "caller",
                "width",
                "open",
            ][..],
        ),
        ("04-types-and-kinds.md", &["slots", "forall"]),
        ("09-effects-and-capabilities.md", &["effects"]),
        ("27-language-server.md", &["surface"]),
    ] {
        let manual = std::fs::read_to_string(reference.join(file)).unwrap();
        for case in cases {
            let (_, program) = source("shape_syntax", case).split_once('\n').unwrap();
            assert!(
                manual.split("```cinch\n").skip(1).any(|block| block
                    .split("```")
                    .next()
                    .unwrap()
                    .trim()
                    == program.trim()),
                "{file}: {case}"
            );
        }
    }
}
