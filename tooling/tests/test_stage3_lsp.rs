mod stage3_support;
use stage3_support::*;
use std::fs;

fn fixture(name: &str) -> &'static str {
    static FILES: std::sync::LazyLock<std::collections::HashMap<String, String>> =
        std::sync::LazyLock::new(|| {
            fs::read_dir(root().join("seed/tests/cinch/stage3_lsp")).unwrap()
                .map(|entry| {
                    let path = entry.unwrap().path();
                    (path.file_stem().unwrap().to_str().unwrap().to_string(), fs::read_to_string(path).unwrap())
                }).collect()
        });
    &FILES[name]
}
const URI: &str = "file:///workspace/Main.cinch";
fn start(src: &str) -> (Lsp,Json) { let mut c = Lsp::new(); c.initialize(); let n = c.open(URI,src); (c,n) }
fn diags(n: &Json) -> &[Json] { n["params"]["diagnostics"].arr() }
fn empty_diags(n: &Json) { assert!(diags(n).is_empty(),"{n:?}"); }
fn kind(g: &Json, k: &str) { assert_eq!(g["status"]["kind"],text(k),"{g:?}"); }
fn steps(g: &Json, expected: &[(&str,&str)]) { let actual: Vec<_> = g["steps"].arr().iter().map(|s| (s["tactic"].str(),s["outcome"].str())).collect(); assert_eq!(actual,expected); }
fn has_hyp(g: &Json, name: &str, status: Option<&str>) { assert!(g["hypotheses"].arr().iter().any(|h| h["name"].str() == name && status.is_none_or(|s|h["status"].str()==s)),"{g:?}"); }
fn invalidated(g: &Json) { let hs: Vec<_> = g["hypotheses"].arr().iter().filter(|h|h["status"].str()=="invalidated").collect(); assert!(!hs.is_empty(),"{g:?}"); contains(hs[0]["invalidationDetail"].str(),"stale evidence"); }
#[test] fn lsp_modules_and_cli_wired() {
    for f in ["cinch/proof-goals.cinch","cinch/lsp.cinch"] { assert!(root().join("compiler").join(f).is_file()); }
    let s = fs::read_to_string(root().join("compiler/programs/Run.Pipeline.cinch")).unwrap(); contains(&s,"cinch/lsp"); contains(&s,"\"lsp\"");
}
#[test] fn initialize_capabilities_and_shutdown() {
    let mut c = Lsp::new(); let init = c.initialize(); let caps = &init["result"]["capabilities"];
    assert_eq!(caps["textDocumentSync"].num(),1); for key in ["hoverProvider","definitionProvider"] { assert_eq!(caps[key],Json::Bool(true)); }
    assert_eq!(caps["codeLensProvider"],obj(&[("resolveProvider",Json::Bool(false))]));
    assert_eq!(caps["completionProvider"]["triggerCharacters"],array(&[text(".")]));
    assert_eq!(caps["semanticTokensProvider"]["full"],Json::Bool(true));
    assert_eq!(caps["experimental"]["proofGoalProvider"],Json::Bool(true));
    assert_eq!(caps["experimental"]["elabInfoProvider"],Json::Bool(true));
    let sample_lens = obj(&[("range",obj(&[])),("command",obj(&[("title",text("2 rows")),("command",text("cinch.meta.inspect"))]))]);
    assert_eq!(c.request("codeLens/resolve",sample_lens.clone())["result"],sample_lens);
    assert_eq!(c.request("codeLens/resolve",Json::Null)["error"]["code"].num(),-32602);
    assert_eq!(c.request("textDocument/rename",obj(&[]))["error"]["code"].num(),-32601); c.close();
}
#[test] fn proved_tactics_hover_and_cursor_anywhere() {
    let src = fixture("proved_tactics_hover_and_cursor_anywhere_in_span"); let (mut c,n) = start(src); empty_diags(&n);
    for offset in [0,2,5,7] {
        let md = c.hover(URI,src,"by omega",offset); for n in ["Proved by `omega`","⊢","h : n <= 16384"] { contains(&md,n); }
        let g = c.goal(URI,src,"by omega",offset); kind(&g,"proved"); assert_eq!(g["status"]["byTactic"],text("omega")); assert_eq!(g["declaration"],text("frame-bound")); has_hyp(&g,"h",Some("active"));
    }
    let g = c.goal(URI,src,"by assumption",5); kind(&g,"proved"); assert_eq!(g["status"]["byTactic"],text("assumption")); has_hyp(&g,"bound",None);
}
#[test]
fn primitive_proof_through_a_helper() {
    check_editor_proof("primitive_proof_through_a_helper", &[], "proved");
}

#[test]
fn editor_proofs_follow_the_selected_target() {
    let case = "editor_target_width";
    check_editor_proof(case, &["--target", "x86_64-unknown-linux-gnu"], "failed");
    check_editor_proof(case, &["--target", "wasm32-unknown-unknown"], "proved");
}

fn check_editor_proof(case: &str, args: &[&str], expected: &str) {
    let src = fixture(case);
    let mut client = Lsp::with_args(args);
    client.initialize();
    let diagnostics = client.open(URI, src);
    let goal = client.goal(URI, src, "by bv_decide", 3);
    client.close();

    let path = root().join(format!("seed/tests/cinch/stage3_lsp/{case}.cinch"));
    let mut cmd = std::process::Command::new(compiler());
    cmd.args(args)
        .arg("--interfaces")
        .arg(base())
        .arg("proof-state")
        .arg(path)
        .arg("--json");
    let output = run(cmd);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let state = parse(std::str::from_utf8(&output.stdout).unwrap());
    for result in [&goal, &state["goals"][0]] {
        kind(result, expected);
        if expected == "failed" {
            contains(result["status"]["reason"].str(), "Disproved");
        }
    }
    if expected == "proved" {
        empty_diags(&diagnostics);
    } else {
        let [diagnostic] = diags(&diagnostics) else {
            panic!("{diagnostics:?}")
        };
        contains(diagnostic["message"].str(), "Disproved");
    }
}

#[test] fn failing_proof_and_goals_list() {
    let src = fixture("failing_proof_and_proof_goals_list"); let (mut c,n) = start(src); assert!(!diags(&n).is_empty());
    let md = c.hover(URI,src,"by omega",3); contains(&md,"Unsolved goal"); contains(&md,"⊢ i < n");
    let g = c.goal(URI,src,"by omega",3); kind(&g,"failed"); assert_eq!(g["goal"],text("i < n")); assert_eq!(g["declaration"],text("bad"));
    let gs = c.goals(URI); assert_eq!(gs.arr().len(),2); assert_eq!(gs[0]["declaration"],text("bad")); kind(&gs[0],"failed"); assert_eq!(gs[1]["declaration"],text("good")); kind(&gs[1],"proved");
}
#[test] fn stale_mutable_fact_shows_invalidated_hypothesis() {
    let src = fixture("stale_mutable_fact_shows_invalidated_hypothesis"); let (mut c,n) = start(src);
    assert!(diags(&n).iter().any(|d|d["message"].str().contains("stale evidence")));
    let md = c.hover(URI,src,"by omega",4); for n in ["Unsolved goal","invalidated","stale evidence"] { contains(&md,n); }
    let g = c.goal(URI,src,"by omega",4); kind(&g,"failed"); contains(g["status"]["reason"].str(),"stale evidence"); invalidated(&g);
}
#[test] fn multistep_tactic_block_reports_outcomes() {
    let src = fixture("multistep_tactic_block_reports_per_step_outcomes"); let (mut c,n) = start(src); empty_diags(&n);
    let md = c.hover(URI,src,"assumption",2); contains(&md,"Proved by `linear`"); contains(&md,"Tactic trace");
    let g = c.goal(URI,src,"assumption",2); kind(&g,"proved"); assert_eq!(g["status"]["byTactic"],text("linear")); steps(&g,&[("refl","failed"),("assumption","failed"),("linear","succeeded")]);
}
#[test] fn proof_hole_and_value_hole() {
    let src = fixture("proof_hole_and_value_hole"); let (mut c,_) = start(src); let gs = c.goals(URI); assert_eq!(gs.arr().len(),2);
    for (i,site,goal) in [(0,"proofHole","i < n"),(1,"valueHole","String")] { kind(&gs[i],"hole"); assert_eq!(gs[i]["siteKind"],text(site)); assert_eq!(gs[i]["goal"],text(goal)); }
}
#[test] fn multifile_workspace_hover_definition_completion_and_tokens() {
    let util = fixture("multifile_workspace_hover_definition_completion_and_semantic_tokens_util");
    let main = fixture("multifile_workspace_hover_definition_completion_and_semantic_tokens_main");
    let util_uri = "file:///workspace/Util.cinch"; let mut c = Lsp::new(); c.initialize(); empty_diags(&c.open(util_uri,util)); empty_diags(&c.open(URI,main));
    let md = c.hover(URI,main,"quad 21",0); contains(&md,"quad:"); contains(&md,"Int");
    let d = c.at("textDocument/definition",URI,main,"quad 21",0); assert_eq!(d["result"]["uri"],text(util_uri)); assert_eq!(d["result"]["range"]["start"]["line"].num(),4);
    let comp = c.at("textDocument/completion",URI,main,"quad 21",2); assert!(comp["result"]["items"].arr().iter().any(|i|i["label"].str()=="quad"));
    let sem = c.request("textDocument/semanticTokens/full",doc(URI)); let data = sem["result"]["data"].arr(); assert!(data.len()>=5 && data.len()%5==0);
    let g = c.goal(URI,main,"by decide",3); assert_eq!(g["range"]["start"]["line"].num(),position(main,"by decide",3).0 as i64); kind(&g,"proved");
    let bad = main.replace("1 + 1 == 2","1 + 1 == 3"); assert!(!diags(&c.change(URI,&bad)).is_empty()); kind(&c.goal(URI,&bad,"by decide",3),"failed"); empty_diags(&c.close_doc(URI));
}

#[test]
fn document_newline_fringe_preserves_cross_file_definition() {
    let util = fixture("multifile_workspace_hover_definition_completion_and_semantic_tokens_util");
    let main = fixture("multifile_workspace_hover_definition_completion_and_semantic_tokens_main");
    let util_uri = "file:///workspace/Util.cinch";
    let mut client = Lsp::new();
    client.initialize();
    empty_diags(&client.open(util_uri, util));

    let padding = fixture("document_newline_fringe_preserves_cross_file_definition");
    for ending in ["", "\n", "\r\n"] {
        let source = format!("{main}{}{ending}", padding.trim_end());
        empty_diags(&client.open(URI, &source));
        let definition = client.at("textDocument/definition", URI, &source, "quad 21", 0);
        let result = &definition["result"];
        assert_eq!(result["uri"], text(util_uri));
        assert_eq!(result["range"]["start"]["line"].num(), 4);
        empty_diags(&client.close_doc(URI));
    }
}

#[test] fn fallback_and_direct_failing_proof() {
    let src = fixture("fallback_and_direct_failing_proof_and_disproved"); let (mut c,n) = start(src); assert!(!diags(&n).is_empty());
    let gs = c.goals(URI); assert_eq!(gs.arr().len(),3); let g = &gs[0]; assert_eq!(g["declaration"],text("tactic-fallback")); kind(g,"proved"); assert_eq!(g["status"]["byTactic"],text("omega")); steps(g,&[("refl","failed"),("omega","succeeded")]);
    let g = &gs[1]; assert_eq!(g["declaration"],text("bad-disproved")); kind(g,"failed"); contains(g["status"]["reason"].str(),"disproved");
    let g = &gs[2]; assert_eq!(g["declaration"],text("bad-direct")); assert_eq!(g["siteKind"],text("proofFailure")); kind(g,"failed"); contains(g["goal"].str(),"Eq b a"); has_hyp(g,"h",None);
}
#[test] fn todo_goals_hover_fin_and_warnings() {
    let src = fixture("todo_proof_goals_hover_fin_and_warnings"); let (mut c,n) = start(src); let ds = diags(&n);
    assert!(!ds.iter().any(|d|d["severity"].num()==1)); let ws: Vec<_> = ds.iter().filter(|d|d["severity"].num()==2).collect(); assert_eq!(ws.len(),4);
    for w in &ws { contains(w["message"].str(),"unfinished proof (`by todo`)"); assert!(w["range"]["end"]["character"].num()>w["range"]["start"]["character"].num()); }
    for reason in ["handle carry later","caller guarantees i < n"] { assert!(ws.iter().any(|w|w["message"].str().contains(reason))); }
    for offset in [0,2,4,6] { let md = c.hover(URI,src,"= by todo",2+offset); for n in ["**Unfinished proof (`by todo`)**","h : n <= 10","⊢"] { contains(&md,n); } let g = c.goal(URI,src,"= by todo",2+offset); assert_eq!(g["declaration"],text("plain-todo")); assert_eq!(g["siteKind"],text("proofTodo")); assert_eq!(g["status"],obj(&[("kind",text("todo")),("reason",Json::Null)])); assert_eq!(g["tactic"],text("todo")); has_hyp(&g,"h",Some("active")); }
    for offset in [0,4,10,20,27] { let md = c.hover(URI,src,"by todo \"handle carry later\"",offset); contains(&md,"**Unfinished proof (`by todo`)** — handle carry later"); contains(&md,"⊢"); let g = c.goal(URI,src,"by todo \"handle carry later\"",offset); assert_eq!(g["declaration"],text("reason-todo")); assert_eq!(g["siteKind"],text("proofTodo")); assert_eq!(g["status"],obj(&[("kind",text("todo")),("reason",text("handle carry later"))])); assert_eq!(g["tactic"],text("todo \"handle carry later\"")); }
    for offset in [0,4,12,30] {
        let needle = "by todo \"caller guarantees i < n\"";
        let md = c.hover(URI,src,needle,offset);
        contains(&md,"**Unfinished proof (`by todo`)**");
        contains(&md,"caller guarantees i < n");
        contains(&md,"⊢ i < n");
        let g = c.goal(URI,src,needle,offset);
        assert_eq!(g["declaration"],text("make-fin"));
        assert_eq!(g["siteKind"],text("proofTodo"));
        assert_eq!(g["status"],obj(&[("kind",text("todo")),("reason",text("caller guarantees i < n"))]));
        assert_eq!(g["goal"],text("i < n"));
    }
    for offset in [0,7,15] {
        let needle = "by todo \"direct reason\"";
        let md = c.hover(URI,src,needle,offset);
        contains(&md,"**Unfinished proof (`by todo`)**");
        contains(&md,"direct reason");
        contains(&md,"⊢ i < n");
        let g = c.goal(URI,src,needle,offset);
        assert_eq!(g["declaration"],text("direct-todo"));
        assert_eq!(g["siteKind"],text("proofTodo"));
        assert_eq!(g["status"],obj(&[("kind",text("todo")),("reason",text("direct reason"))]));
        assert_eq!(g["goal"],text("i < n"));
    }
}
#[test] fn mixed_goals_in_source_order() {
    let (mut c,_) = start(fixture("mixed_proof_goals_list_in_source_order")); let gs = c.goals(URI); assert_eq!(gs.arr().len(),5);
    for (g,(decl,k)) in gs.arr().iter().zip([("g1-proved","proved"),("g2-todo-plain","todo"),("g3-todo-reason","todo"),("g4-failed","failed"),("g5-hole","hole")]) { assert_eq!(g["declaration"],text(decl)); kind(g,k); }
    assert_eq!(gs[1]["status"]["reason"],Json::Null); assert_eq!(gs[2]["status"]["reason"],text("later"));
}
#[test] fn omega_fallback_to_todo() {
    let src = fixture("or_else_omega_fallback_to_todo"); let (mut c,n) = start(src); let ds = diags(&n); assert!(!ds.iter().any(|d|d["severity"].num()==1)); let ws: Vec<_> = ds.iter().filter(|d|d["severity"].num()==2).collect(); assert_eq!(ws.len(),1); contains(ws[0]["message"].str(),"need stronger invariant");
    let gs = c.goals(URI); assert_eq!(gs.arr().len(),2); let g = &gs[0]; assert_eq!(g["declaration"],text("ok-fallback")); assert_eq!(g["siteKind"],text("tactic")); kind(g,"proved"); assert_eq!(g["status"]["byTactic"],text("omega")); steps(g,&[("omega","succeeded"),("todo \"never reached\"","skipped")]);
    let g = &gs[1]; assert_eq!(g["declaration"],text("caught-fallback")); assert_eq!(g["siteKind"],text("tactic")); assert_eq!(g["status"],obj(&[("kind",text("todo")),("reason",text("need stronger invariant"))])); steps(g,&[("omega","failed"),("todo","succeeded")]); assert_eq!(g["steps"][1]["detail"],text("need stronger invariant"));
    for offset in [0,5,14,24] { let md = c.hover(URI,src,"by omega <|> todo \"need stronger invariant\"",offset); for n in ["**Unfinished proof (`by todo`)** — need stronger invariant","Tactic trace","`omega`: ✗ failed","`todo`: ✓ succeeded"] { contains(&md,n); } }
}
#[test] fn todo_stale_hypotheses_and_warning_policies() {
    let src = fixture("todo_with_stale_hypothesis_and_deny_warnings"); let (mut c,_) = start(src); let g = c.goal(URI,src,"by todo \"re-prove after mutation\"",4); assert_eq!(g["status"],obj(&[("kind",text("todo")),("reason",text("re-prove after mutation"))])); invalidated(&g);
    for attr in ["#[deny-warnings]","#[profile(\"jpl\")]"] {
        let denied = fixture("todo_with_stale_hypothesis_and_deny_warnings_denied").replace("#[deny-warnings]",attr); let n = c.change(URI,&denied); let ds = diags(&n);
        assert_eq!(ds.iter().filter(|d|d["severity"].num()==1).count(),1,"{n:?}"); assert_eq!(ds.iter().filter(|d|d["severity"].num()==2).count(),0,"{n:?}");
    }
}

#[test]
fn written_shapes_and_named_slots_survive_checking() {
    let source = fs::read_to_string(root().join("seed/tests/cinch/shape_syntax/surface.cinch")).unwrap();
    let (mut client, notes) = start(&source);
    empty_diags(&notes);
    for (site, offset, expected) in [
        ("start True", 0, "Engine { ..e }"),
        ("start True", 0, "e.output"),
        ("engine =", 0, "Engine { input = Bool, output = Int }"),
        ("data Engine", 5, "error = String"),
        ("read-port {", 0, "Options -> Int"),
        ("Options ->", 0, "shape Options"),
        ("serve config", 0, "{ port: Int } -> App Int"),
        ("App Int", 0, "effects App"),
        ("choose x", 0, "forall b {..}"),
    ] {
        let md = client.hover(URI, &source, site, offset);
        contains(&md, expected);
        assert!(!md.contains('$') && !md.contains(" :: ") && !md.contains("Engine: data"), "{md}");
    }
    let comp = client.at("textDocument/completion", URI, &source, "read-port {", 0);
    let entries = comp["result"]["items"].arr();
    for entry in entries {
        let label = entry["label"].str();
        assert!(!label.starts_with("View$") && !label.starts_with("Shape$") && !label.starts_with("view$"), "{entry:?}");
    }
    let port = entries.iter().find(|i| i["label"].str() == "read-port").unwrap();
    contains(port["detail"].str(), "Options -> Int");
    let def = client.at("textDocument/definition", URI, &source, "Options ->", 0);
    assert_eq!(def["result"]["range"]["start"]["line"].num(), position(&source, "shape Options", 0).0 as i64);
    let tokens = client.request("textDocument/semanticTokens/full", doc(URI));
    let (mut line, mut col) = (0, 0);
    let mut keywords = Vec::new();
    for token in tokens["result"]["data"].arr().chunks_exact(5) {
        line += token[0].num();
        col = if token[0].num() == 0 { col + token[1].num() } else { token[1].num() };
        if token[3].num() == 0 && col == 0 {
            keywords.push((line, token[2].num()));
        }
    }
    for word in ["shape", "effects"] {
        assert!(keywords.contains(&(position(&source, word, 0).0 as i64, word.len() as i64)), "{keywords:?}");
    }
    let changed = source.replace("Options", "Settings");
    empty_diags(&client.change(URI, &changed));
    contains(&client.hover(URI, &changed, "read-port {", 0), "Settings -> Int");
    client.close();
}

#[test]
fn optic_postfix_completion_badges_lenses_elab_info_and_verified_quick_fixes() {
    let src = fixture("optic_completion_and_elab_info");
    let (mut c, notes) = start(src);
    empty_diags(&notes);

    // 1. Concrete postfix/optic `.field` completion on `acct.` (`Account`).
    let field_comp = c.at("textDocument/completion", URI, src, "acct.port", 5);
    let field_items = field_comp["result"]["items"].arr();
    for expected in ["host", "port", "endpoint"] {
        let item = field_items.iter().find(|i| i["label"].str() == expected)
            .unwrap_or_else(|| panic!("missing field {expected} in {field_items:?}"));
        contains(item["detail"].str(), "Lens Account");
    }
    assert!(!field_items.iter().any(|i| i["label"].str() == "main"), "{field_items:?}");

    // 2. Chained sum prism completion on `acct.endpoint.` (`Endpoint`).
    let chained = src.replace("acct.endpoint", "acct.endpoint.");
    let _ = c.change(URI, &chained);
    let prism_comp = c.at("textDocument/completion", URI, &chained, "acct.endpoint.", 14);
    let prism_items = prism_comp["result"]["items"].arr();
    for ctor in ["Tcp", "Unix"] {
        let item = prism_items.iter().find(|i| i["label"].str() == ctor)
            .unwrap_or_else(|| panic!("missing prism {ctor} in {prism_items:?}"));
        contains(item["detail"].str(), "Prism");
    }
    empty_diags(&c.change(URI, src));

    // 3. Function-level `#[lsp-badge("Hot")]` inlay hint.
    let hints = c.request("textDocument/inlayHint", doc(URI))["result"].clone();
    assert!(hints.arr().iter().any(|h| h["label"].str().contains("[Hot]")), "{hints:?}");

    // 4. `meta/elab-info` on tactic steps, `meta rule` intermediate rows, and symbols.
    let proof_src = fixture("multistep_tactic_block_reports_per_step_outcomes");
    empty_diags(&c.change(URI, proof_src));
    let tac_info = c.at("meta/elab-info", URI, proof_src, "assumption", 2)["result"].clone();
    assert_eq!(tac_info["kind"], text("tactic"));
    assert_eq!(tac_info["status"], text("proved"));
    assert_eq!(tac_info["goalAfter"], text("True"));
    assert_eq!(tac_info["steps"].arr().len(), 3);

    // 5. Relational `meta` surface: lattice badges, lenses, `meta/elab-info` rule steps, and verified `suggest_edit` quick-fixes.
    let meta_src = fs::read_to_string(root().join("seed/tests/fixtures/lsp-meta/Main.cinch")).unwrap();
    let _ = c.change(URI, &meta_src);

    let rule_info = c.at("meta/elab-info", URI, &meta_src, "guard (r.name == \"/a\")", 2)["result"].clone();
    assert_eq!(rule_info["kind"], text("metaRuleStep"));
    assert_eq!(rule_info["rule"], text("seen-from-route"));
    assert_eq!(rule_info["rowCount"].num(), 2);

    let sym_info = c.at("meta/elab-info", URI, &meta_src, "quad 2", 1)["result"].clone();
    assert_eq!(sym_info["kind"], text("symbol"));
    assert_eq!(sym_info["name"], text("quad"));

    let meta_hints = c.request("textDocument/inlayHint", doc(URI))["result"].clone();
    assert!(meta_hints.arr().iter().any(|h| {
        let l = h["label"].str();
        l.contains("[Hits: 9]") && l.contains("[Hits: 1]")
    }), "{meta_hints:?}");

    let lenses = c.request("textDocument/codeLens", doc(URI))["result"].clone();
    let titles: Vec<_> = lenses.arr().iter().map(|l| l["command"]["title"].str()).collect();
    assert!(titles.iter().any(|t| t.starts_with("2 rows")), "{titles:?}");
    assert!(titles.iter().any(|t| t.starts_with("1 rows")), "{titles:?}");
    assert!(titles.iter().any(|t| t.contains("rule step")), "{titles:?}");
    assert!(titles.iter().any(|t| t.contains("variant") && t.contains("across")), "{titles:?}");

    let (alpha_line, _) = position(&meta_src, "alpha = 1", 0);
    let actions = c.request("textDocument/codeAction", obj(&[
        ("textDocument", obj(&[("uri", text(URI))])),
        ("range", obj(&[
            ("start", obj(&[("line", Json::Num(alpha_line as i64)), ("character", Json::Num(0))])),
            ("end", obj(&[("line", Json::Num(alpha_line as i64)), ("character", Json::Num(1))])),
        ])),
    ]))["result"].clone();
    let action_titles: Vec<_> = actions.arr().iter().map(|a| a["title"].str()).collect();
    assert!(action_titles.iter().any(|t| t.contains("alpha-body")), "{action_titles:?}");
    assert!(!action_titles.iter().any(|t| t.contains("alpha-unverified")), "{action_titles:?}");

    c.close();
}

#[test]
fn datalog_table_hover_and_indexed_badges() {
    let src = fixture("datalog_hover_and_csr_badges");
    let (mut c, notes) = start(src);
    empty_diags(&notes);

    let assert_no_jargon = |hover: &str| {
        assert!(
            !hover.contains("CSR") && !hover.contains("rodata") && !hover.contains("XIDT"),
            "unexpected internal jargon in user-facing LSP hover:\n{hover}"
        );
    };

    // 1. Hover + `meta/elab-info` on top-level `Table Open` (`routes`: 3 converged rows, 2 insert sites).
    let routes_hover = c.hover(URI, src, "routes = open", 2);
    contains(&routes_hover, "3");
    contains(&routes_hover, "converged row(s)");
    contains(&routes_hover, "2");
    contains(&routes_hover, "`meta insert` site(s)");
    contains(&routes_hover, "Indexed by:");
    assert_no_jargon(&routes_hover);

    let routes_elab = c.at("meta/elab-info", URI, src, "routes = open", 2)["result"].clone();
    assert_eq!(routes_elab["kind"], text("convergedTable"));
    assert_eq!(routes_elab["rowCount"].num(), 3);
    assert_eq!(routes_elab["insertSites"].num(), 2);
    assert!(!routes_elab["indexes"].arr().is_empty(), "{routes_elab:?}");

    // 2. Hover + `meta/elab-info` on `TotalTable` (`role-quotas`: 2 converged rows).
    let total_hover = c.hover(URI, src, "role-quotas = close-total", 3);
    contains(&total_hover, "TotalTable");
    contains(&total_hover, "2");
    contains(&total_hover, "converged row(s)");
    assert_no_jargon(&total_hover);

    let total_elab = c.at("meta/elab-info", URI, src, "role-quotas = close-total", 3)["result"].clone();
    assert_eq!(total_elab["kind"], text("convergedTable"));
    assert_eq!(total_elab["rowCount"].num(), 2);

    // 3. Hover + `meta/elab-info` on `meta/attr` table (`endpoint-tag`: 1 converged attachment row).
    let attr_hover = c.hover(URI, src, "endpoint-tag = attr", 3);
    contains(&attr_hover, "1");
    contains(&attr_hover, "converged row(s)");
    assert_no_jargon(&attr_hover);

    // 4. Hover, inlay hints, and `meta/elab-info` on single-key and composite 2-key indexed lookups.
    let single_probe_hover = c.hover(URI, src, "query/by (.path) p routes", 6);
    contains(&single_probe_hover, "Indexed lookup");
    contains(&single_probe_hover, "[indexed]");
    contains(&single_probe_hover, ".path");
    assert_no_jargon(&single_probe_hover);

    let pair_probe_hover = c.hover(URI, src, "query/by (\\r -> (r.method, r.path))", 6);
    contains(&pair_probe_hover, "Indexed lookup");
    contains(&pair_probe_hover, "[indexed]");
    contains(&pair_probe_hover, "(.method, .path)");
    contains(&pair_probe_hover, "single-row scalar lookup");
    assert_no_jargon(&pair_probe_hover);

    let pair_probe_elab =
        c.at("meta/elab-info", URI, src, "query/by (\\r -> (r.method, r.path))", 6)["result"].clone();
    assert_eq!(pair_probe_elab["kind"], text("indexedTableLookup"));
    assert_eq!(pair_probe_elab["badge"], text("[indexed]"));
    assert_eq!(pair_probe_elab["column"], text("(.method, .path)"));
    assert_eq!(pair_probe_elab["fusedOne"], Json::Bool(true));
    contains(pair_probe_elab["reason"].str(), "first matching row via index on");
    contains(pair_probe_elab["reason"].str(), "routes.method+path");
    let fallback = c.at("meta/elab-info", URI, src, "query/by (.path) p rows", 6)["result"].clone();
    assert_eq!(fallback["kind"], text("relationalFallback"));
    contains(fallback["reason"].str(), "by requires a direct static table");

    // Give the CLI the same module name, declarations and interfaces as the editor.
    let project = Temp::new();
    project.source("Main.cinch", src);
    for (name, plan) in [("find-by-pair", &pair_probe_elab), ("scan-by-path", &fallback)] {
        let mut cmd = std::process::Command::new(compiler());
        cmd.current_dir(&project.0).arg("--interfaces").arg(base())
            .args(["meta", "stats", "--explain-plan", name, "Main.cinch"]);
        let output = run(cmd);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let report = String::from_utf8(output.stdout).unwrap();
        assert!(report.lines().any(|line| line.trim() == plan["reason"].str()), "{report} {plan:?}");
    }

    let hints = c.request("textDocument/inlayHint", doc(URI))["result"].clone();
    assert!(
        hints.arr().iter().any(|h| h["label"].str().contains("[indexed]")),
        "expected `[indexed]` inlay hint on indexed table lookups, got: {hints:?}"
    );
    for h in hints.arr() {
        assert_no_jargon(h["label"].str());
        assert_no_jargon(h["tooltip"].str());
    }

    let lenses = c.request("textDocument/codeLens", doc(URI))["result"].clone();
    let lens_titles: Vec<_> = lenses.arr().iter().map(|l| l["command"]["title"].str()).collect();
    assert!(
        lens_titles.iter().any(|t| t.contains("3 converged row(s)") && t.contains("2 meta insert site(s)")),
        "expected converged row/site code lens on `routes`, got: {lens_titles:?}"
    );

    c.close();
}
