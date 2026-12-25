//! The relational-metaprogramming editor surface (design note section 11.4),
//! driven over the server's JSON-RPC protocol.
//!
//! Each case opens the fixture project from disk and asserts one concrete
//! response. The fixture's two lint rules differ only in whether their
//! `suggest_edit` survives an in-memory re-check, so the quick-fix case can
//! assert that the unverifiable one is withheld rather than offered.

mod common;
use cinch::json_util::{parse_json, Json};
use common::stage3_cli::Stage3LspClient;
use std::path::{Path, PathBuf};

struct LspServer(Stage3LspClient);

impl LspServer {
    fn new() -> Self {
        Self(Stage3LspClient::spawn())
    }

    fn handle(&mut self, body: &str) -> Vec<String> {
        let parsed = parse_json(body).expect("valid JSON-RPC request");
        let is_request = parsed.get("id").is_some();
        let method = parsed.get("method").and_then(Json::as_str).unwrap_or("");
        self.0.send_raw(body);
        let mut out = Vec::new();
        if is_request {
            while let Some(msg) = self.0.recv_raw() {
                let is_resp = parse_json(&msg).ok().and_then(|j| j.get("id").cloned()).is_some();
                out.push(msg);
                if is_resp {
                    break;
                }
            }
        } else if method == "textDocument/didOpen" || method == "textDocument/didChange" {
            if let Some(msg) = self.0.recv_raw() {
                out.push(msg);
            }
        }
        out
    }
}

/// A scratch copy of the fixture project, so a check's `build/` output never
/// lands in the source tree.
fn fixture() -> PathBuf {
    static CTR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = CTR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cinch_lsp_meta_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lsp-meta");
    for entry in std::fs::read_dir(&src).expect("fixture dir") {
        let entry = entry.expect("dir entry");
        if entry.path().is_file() {
            std::fs::copy(entry.path(), dir.join(entry.file_name())).expect("copy fixture");
        }
    }
    dir
}

fn main_path(root: &Path) -> PathBuf {
    root.join("Main.cinch")
}

fn main_uri(root: &Path) -> String {
    format!("file://{}", main_path(root).display())
}

fn request(server: &mut LspServer, id: f64, method: &str, params: Json) -> Json {
    let body = Json::obj(vec![
        ("jsonrpc", Json::Str("2.0".to_string())),
        ("id", Json::Num(id)),
        ("method", Json::Str(method.to_string())),
        ("params", params),
    ])
    .to_text();
    let out = server.handle(&body);
    assert_eq!(out.len(), 1, "{method} answers once: {out:?}");
    parse_json(&out[0]).expect("the response is JSON")
}

/// A server rooted at `root`, initialized, with the fixture opened.
fn opened(root: &Path) -> (LspServer, Vec<Json>) {
    let mut server = LspServer::new();
    request(
        &mut server,
        1.0,
        "initialize",
        Json::obj(vec![("rootUri", Json::Str(format!("file://{}", root.display())))]),
    );
    let text = std::fs::read_to_string(main_path(root)).expect("read fixture");
    let body = Json::obj(vec![
        ("jsonrpc", Json::Str("2.0".to_string())),
        ("method", Json::Str("textDocument/didOpen".to_string())),
        (
            "params",
            Json::obj(vec![(
                "textDocument",
                Json::obj(vec![
                    ("uri", Json::Str(main_uri(root))),
                    ("languageId", Json::Str("cinch".to_string())),
                    ("version", Json::Num(1.0)),
                    ("text", Json::Str(text)),
                ]),
            )]),
        ),
    ])
    .to_text();
    let notes: Vec<Json> = server
        .handle(&body)
        .iter()
        .map(|out| parse_json(out).expect("a JSON notification"))
        .collect();
    (server, notes)
}

/// Every published diagnostic for the fixture file, from the open notes.
fn published(notes: &[Json]) -> Vec<Json> {
    notes
        .iter()
        .filter(|n| {
            n.get("params")
                .and_then(|p| p.get("uri"))
                .and_then(Json::as_str)
                .is_some_and(|u| u.ends_with("Main.cinch"))
        })
        .flat_map(|n| {
            n.get("params")
                .and_then(|p| p.get("diagnostics"))
                .and_then(Json::as_arr)
                .unwrap_or(&[])
                .to_vec()
        })
        .collect()
}

fn diag_with<'a>(diags: &'a [Json], code: &str) -> &'a Json {
    diags
        .iter()
        .find(|d| d.get("code").and_then(Json::as_str) == Some(code))
        .unwrap_or_else(|| panic!("no `{code}` diagnostic in {diags:#?}"))
}

fn position(line: u32, character: u32) -> Json {
    Json::obj(vec![
        ("line", Json::Num(line as f64)),
        ("character", Json::Num(character as f64)),
    ])
}

/// The 0-based line whose text contains `needle`.
fn line_of(source: &str, needle: &str) -> u32 {
    source
        .lines()
        .position(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("`{needle}` not in the fixture")) as u32
}

// ------------------------------------------------------- feature 2: diagnostics

#[test]
fn a_meta_diagnostic_publishes_its_code_and_flow_as_related_information() {
    let root = fixture();
    let (_, notes) = opened(&root);
    let diags = published(&notes);
    let diag = diag_with(&diags, "alpha-body");
    // The rule's own code, not the checker's `meta-lint` wrapper.
    assert_eq!(diag.get("code").and_then(Json::as_str), Some("alpha-body"));
    // The `code_flow` step is related information pointing at the body.
    let related = diag
        .get("relatedInformation")
        .and_then(Json::as_arr)
        .unwrap_or_else(|| panic!("no relatedInformation: {diag:#?}"));
    assert_eq!(related.len(), 1, "{related:#?}");
    assert_eq!(
        related[0]
            .get("message")
            .and_then(Json::as_str),
        Some("the body is defined here"),
        "{related:#?}"
    );
    let source = std::fs::read_to_string(main_path(&root)).unwrap();
    let body_line = line_of(&source, "alpha = 1");
    assert_eq!(
        related[0]
            .get("location")
            .and_then(|l| l.get("range"))
            .and_then(|r| r.get("start"))
            .and_then(|p| p.get("line"))
            .and_then(Json::as_num),
        Some(body_line as f64),
        "the flow step points at the declaration, not the diagnostic site: {related:#?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn only_a_rechecking_suggest_edit_becomes_a_quick_fix() {
    let root = fixture();
    let (mut server, notes) = opened(&root);
    // Both diagnostics published, so the withheld fix below is withheld for
    // verification, not for absence of the diagnostic.
    let diags = published(&notes);
    diag_with(&diags, "alpha-body");
    diag_with(&diags, "alpha-unverified");

    let source = std::fs::read_to_string(main_path(&root)).unwrap();
    let line = line_of(&source, "alpha = 1");
    let resp = request(
        &mut server,
        2.0,
        "textDocument/codeAction",
        Json::obj(vec![
            ("textDocument", Json::obj(vec![("uri", Json::Str(main_uri(&root)))])),
            (
                "range",
                Json::obj(vec![
                    ("start", position(line, 0)),
                    ("end", position(line, 0)),
                ]),
            ),
        ]),
    );
    let actions = resp
        .get("result")
        .and_then(Json::as_arr)
        .unwrap_or_else(|| panic!("no action list: {resp:#?}"));
    let titles: Vec<&str> = actions
        .iter()
        .filter_map(|a| a.get("title").and_then(Json::as_str))
        .collect();
    assert!(
        titles.iter().any(|t| t.contains("alpha-body")),
        "the verified fix is offered: {titles:?}"
    );
    assert!(
        !titles.iter().any(|t| t.contains("alpha-unverified")),
        "the fix whose edit does not re-check is withheld: {titles:?}"
    );
    let fix = actions
        .iter()
        .find(|a| a.get("title").and_then(Json::as_str).is_some_and(|t| t.contains("alpha-body")))
        .expect("the verified fix");
    assert_eq!(fix.get("isPreferred"), Some(&Json::Bool(true)), "{fix:#?}");
    assert_eq!(fix.get("kind").and_then(Json::as_str), Some("quickfix"));
    let changes = fix
        .get("edit")
        .and_then(|e| e.get("changes"))
        .and_then(|c| c.get(&main_uri(&root)))
        .and_then(Json::as_arr)
        .expect("a text edit for the fixture file");
    assert_eq!(changes.len(), 1, "{changes:#?}");
    let new_text = changes[0]
        .get("newText")
        .and_then(Json::as_str)
        .expect("a replacement");
    assert!(new_text.contains(common::cinch_corpus::source("lsp_meta", "only_a_rechecking_suggest_edit_becomes_a_quick_fix")), "{new_text}");
    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------------------------------- feature 3: badges

#[test]
fn a_lsp_badge_lattice_renders_its_converged_cells_as_an_inlay_hint() {
    let root = fixture();
    let (mut server, _) = opened(&root);
    let resp = request(
        &mut server,
        3.0,
        "textDocument/inlayHint",
        Json::obj(vec![("textDocument", Json::obj(vec![("uri", Json::Str(main_uri(&root)))]))]),
    );
    let hints = resp.get("result").and_then(Json::as_arr).expect("hints");
    let hint = hints
        .iter()
        .find(|h| h.get("label").and_then(Json::as_str).is_some_and(|l| l.contains("Hits")))
        .unwrap_or_else(|| panic!("no badge hint: {hints:#?}"));
    let label = hint.get("label").and_then(Json::as_str).unwrap_or("");
    // The joined `Max Nat` cells, never the bottom a lattice starts at.
    assert!(label.contains("[Hits: 9]"), "{label}");
    assert!(label.contains("[Hits: 1]"), "{label}");
    // The hint sits on the `meta lattice` definition line.
    let source = std::fs::read_to_string(main_path(&root)).unwrap();
    let line = line_of(&source, "meta lattice Touches");
    assert_eq!(
        hint.get("position").and_then(|p| p.get("line")).and_then(Json::as_num),
        Some(line as f64),
        "{hint:#?}"
    );

    // Hovering the badge unpacks the first cell's derivation.
    let hover = request(
        &mut server,
        4.0,
        "textDocument/hover",
        Json::obj(vec![
            ("textDocument", Json::obj(vec![("uri", Json::Str(main_uri(&root)))])),
            ("position", position(line, 0)),
        ]),
    );
    let value = hover
        .get("result")
        .and_then(|r| r.get("contents"))
        .and_then(|c| c.get("value"))
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("no badge hover: {hover:#?}"));
    assert!(value.contains("Hits"), "{value}");
    // Both joined cells appear, with their maxima, not the raw assertions.
    assert!(value.contains("'alpha` = 9"), "{value}");
    assert!(value.contains("'beta` = 1"), "{value}");    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------------------------------- feature 4: lenses

#[test]
fn code_lenses_report_live_row_counts() {
    let root = fixture();
    let (mut server, _) = opened(&root);
    let resp = request(
        &mut server,
        5.0,
        "textDocument/codeLens",
        Json::obj(vec![("textDocument", Json::obj(vec![("uri", Json::Str(main_uri(&root)))]))]),
    );
    let lenses = resp.get("result").and_then(Json::as_arr).expect("lenses");
    let titles: Vec<&str> = lenses
        .iter()
        .filter_map(|l| l.get("command").and_then(|c| c.get("title")).and_then(Json::as_str))
        .collect();
    // `Route` has two facts; `Seen` gets one row from the rule.
    assert!(titles.iter().any(|t| t.starts_with("2 rows")), "{titles:?}");
    assert!(titles.iter().any(|t| t.starts_with("1 rows")), "{titles:?}");
    // The `open data` lens counts variants.
    assert!(
        titles.iter().any(|t| t.contains("variant") && t.contains("across")),
        "{titles:?}"
    );
    // Each lens sits on its declaration's line.
    let source = std::fs::read_to_string(main_path(&root)).unwrap();
    let route_line = line_of(&source, "meta table Route");
    assert!(
        lenses.iter().any(|l| {
            l.get("range")
                .and_then(|r| r.get("start"))
                .and_then(|p| p.get("line"))
                .and_then(Json::as_num)
                == Some(route_line as f64)
        }),
        "{lenses:#?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// -------------------------------------------------- feature 5: attributes

#[test]
fn attribute_completion_offers_declared_names_with_typed_fields() {
    let root = fixture();
    let (mut server, _) = opened(&root);
    let source = std::fs::read_to_string(main_path(&root)).unwrap();
    // The cursor sits just after `#[` on the fixture's attribute line, so
    // the list is open and no name has been typed yet.
    let line = line_of(&source, common::cinch_corpus::source("lsp_meta", "attribute_completion_offers_declared_names_with_typed_fields"));
    let resp = request(
        &mut server,
        6.0,
        "textDocument/completion",
        Json::obj(vec![
            ("textDocument", Json::obj(vec![("uri", Json::Str(main_uri(&root)))])),
            ("position", position(line, 2)),
        ]),
    );
    let items = resp
        .get("result")
        .and_then(|r| r.get("items"))
        .and_then(Json::as_arr)
        .expect("items");
    // The fixture's `meta attr route` is a candidate (prefix `#[` is empty).
    let route = items
        .iter()
        .find(|i| i.get("label").and_then(Json::as_str) == Some("route"))
        .unwrap_or_else(|| panic!("`route` not offered: {items:#?}"));
    let detail = route.get("detail").and_then(Json::as_str).unwrap_or("");
    assert!(detail.contains(common::cinch_corpus::source("lsp_meta", "attribute_completion_offers_declared_names_with_typed_fields_2")), "{detail}");
    assert!(detail.contains(common::cinch_corpus::source("lsp_meta", "attribute_completion_offers_declared_names_with_typed_fields_3")), "{detail}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_unknown_attribute_is_diagnosed_with_an_edit_distance_suggestion() {
    let root = fixture();
    let mut server = LspServer::new();
    request(
        &mut server,
        1.0,
        "initialize",
        Json::obj(vec![("rootUri", Json::Str(format!("file://{}", root.display())))]),
    );
    let text = std::fs::read_to_string(main_path(&root)).unwrap().replace(
        common::cinch_corpus::source("lsp_meta", "an_unknown_attribute_is_diagnosed_with_an_edit_distance_suggestion"),
        common::cinch_corpus::source("lsp_meta", "an_unknown_attribute_is_diagnosed_with_an_edit_distance_suggestion_2"),
    );
    let body = Json::obj(vec![
        ("jsonrpc", Json::Str("2.0".to_string())),
        ("method", Json::Str("textDocument/didOpen".to_string())),
        (
            "params",
            Json::obj(vec![(
                "textDocument",
                Json::obj(vec![
                    ("uri", Json::Str(main_uri(&root))),
                    ("languageId", Json::Str("cinch".to_string())),
                    ("version", Json::Num(1.0)),
                    ("text", Json::Str(text)),
                ]),
            )]),
        ),
    ])
    .to_text();
    let notes: Vec<Json> = server
        .handle(&body)
        .iter()
        .map(|out| parse_json(out).expect("a notification"))
        .collect();
    let diags = published(&notes);
    let typo = diags
        .iter()
        .find(|d| d.get("code").and_then(Json::as_str) == Some("unknown-attribute"))
        .unwrap_or_else(|| panic!("no typo diagnostic: {diags:#?}"));
    let message = typo.get("message").and_then(Json::as_str).unwrap_or("");
    assert!(message.contains("unknown attribute `rute`"), "{message}");
    assert!(message.contains("did you mean `#[route]`"), "{message}");
    let _ = std::fs::remove_dir_all(&root);
}

// ------------------------------------------------- feature 6: rule steps

#[test]
fn hovering_a_rule_step_shows_its_row_count_and_samples() {
    let root = fixture();
    let (mut server, _) = opened(&root);
    let source = std::fs::read_to_string(main_path(&root)).unwrap();
    // The `guard` line of the rule, whose prefix (`r <- Route`) has 2 rows.
    let guard = line_of(&source, "guard (r.name == \"/a\")");
    let hover = request(
        &mut server,
        7.0,
        "textDocument/hover",
        Json::obj(vec![
            ("textDocument", Json::obj(vec![("uri", Json::Str(main_uri(&root)))])),
            ("position", position(guard, 2)),
        ]),
    );
    let value = hover
        .get("result")
        .and_then(|r| r.get("contents"))
        .and_then(|c| c.get("value"))
        .and_then(Json::as_str)
        .unwrap_or("");
    assert!(value.contains("rows"), "{value}");
    assert!(value.contains("seen-from-route"), "{value}");
    let _ = std::fs::remove_dir_all(&root);
}

// -------------------------------------------- feature 7: call hierarchy

#[test]
fn the_call_hierarchy_walks_meta_calls_in_both_directions() {
    let root = fixture();
    let (mut server, _) = opened(&root);
    let source = std::fs::read_to_string(main_path(&root)).unwrap();
    let quad = line_of(&source, "quad x = double x");
    let prepared = request(
        &mut server,
        8.0,
        "textDocument/prepareCallHierarchy",
        Json::obj(vec![
            ("textDocument", Json::obj(vec![("uri", Json::Str(main_uri(&root)))])),
            ("position", position(quad, 0)),
        ]),
    );
    let items = prepared
        .get("result")
        .and_then(Json::as_arr)
        .unwrap_or(&[]);
    let item = items
        .iter()
        .find(|i| i.get("name").and_then(Json::as_str).is_some_and(|n| n.ends_with("quad")))
        .unwrap_or_else(|| panic!("`quad` not prepared: {items:#?}"));
    let incoming = request(
        &mut server,
        9.0,
        "callHierarchy/incomingCalls",
        Json::obj(vec![("item", item.clone())]),
    );
    let callers: Vec<&str> = incoming
        .get("result")
        .and_then(Json::as_arr)
        .unwrap_or_else(|| panic!("no callers: {incoming:#?}"))
        .iter()
        .filter_map(|c| c.get("from").and_then(|f| f.get("name")).and_then(Json::as_str))
        .collect();
    assert!(callers.iter().any(|c| c.ends_with("main")), "{callers:?}");
    let outgoing = request(
        &mut server,
        10.0,
        "callHierarchy/outgoingCalls",
        Json::obj(vec![("item", item.clone())]),
    );
    let callees: Vec<&str> = outgoing
        .get("result")
        .and_then(Json::as_arr)
        .unwrap_or_else(|| panic!("no callees: {outgoing:#?}"))
        .iter()
        .filter_map(|c| c.get("to").and_then(|f| f.get("name")).and_then(Json::as_str))
        .collect();
    assert!(callees.iter().any(|c| c.ends_with("double")), "{callees:?}");
    let _ = std::fs::remove_dir_all(&root);
}
