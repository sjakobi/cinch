
//! Rung 1 of the bootstrap ladder: `Cinch.Parse` reads the language's
//! own surface grammar into the shared contract tree.
//!
//! The Cinch program this test runs is
//! `compiler/programs/Run.Parse.cinch` (shipped as the entry, with
//! `__DIR__` substituted for the project directory), beside
//! `compiler/cinch/parse.cinch` and the toolkit. It parses the two
//! hand-checked examples and the whole prelude corpus and writes
//! `report.txt`; the test reads that back. The evidence pinned here:
//!
//!   * `examples/compiler/fib.cinch` and `classes.cinch` parse with ZERO
//!     unmodeled nodes, and their declaration names, constructor names
//!     and fixity facts are the hand-listed ones;
//!   * each prelude, regression and example source is parsed in its
//!     own process and checked against its own unmodeled count;
//!   * the agreement relation against the compiler's own parser: for each
//!     corpus module the compiler parses, every declaration name the
//!     compiler finds is also found by `Cinch.Parse`, unless the
//!     module has an unmodeled node to account for the miss. A missing
//!     name with no unmodeled node is the silent drop this catches.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const AST_SRC: &str = include_str!("../../compiler/cinch/ast.cinch");
const REPORT_SRC: &str = include_str!("../../compiler/cinch/report.cinch");
const PARSE_SRC: &str = include_str!("../../compiler/cinch/parse.cinch");
const RUN: &str = include_str!("../../compiler/programs/Run.Parse.cinch");
const FIB: &str = include_str!("../../examples/compiler/fib.cinch");
const CLASSES: &str = include_str!("../../examples/compiler/classes.cinch");

/// Coverage is a number: each corpus module's unmodeled-node count, measured
/// module by module. A regression fails here, and so does an improvement, on
/// purpose: the table is the record of what the parser covers, and the
/// failure message prints the whole measured table to replace this one.
const EXPECTED_UNMODELED: &[(&str, usize)] = &[
    ("algebra/arithmetic", 0),
    ("algebra/bits", 0),
    ("algebra/group", 0),
    ("data/core", 0),
    ("relation/eq", 0),
    ("algebra/semigroup", 0),
    ("algebra/monoid", 0),
    ("algebra/semiring", 0),
    ("data/ordering", 0),
    ("relation/ord", 0),
    ("category/foldable", 0),
    ("function/combinators", 0),
    ("category/functor", 0),
    ("data/hash", 0),
    ("category/applicative", 2),
    ("category/alternative", 0),
    ("category/filterable", 0),
    ("category/monad", 0),
    ("category/traversable", 0),
    ("data/from-list", 0),
    ("data/list", 0),
    ("data/enum", 0),
    ("data/nat", 0),
    ("prim/machine", 0),
    ("prim/wide", 0),
    ("data/bytes", 0),
    ("effect/sequencing", 0),
    ("data/option", 0),
    ("data/char", 0),
    ("data/bytes-builder", 0),
    ("data/int", 0),
    ("prim/simd-ext", 0),
    ("data/string", 0),
    ("data/json", 0),
    ("data/result", 0),
    ("text/codec", 0),
    ("data/bool", 0),
    ("data/from-map", 0),
    ("data/machine", 0),
    ("data/map", 0),
    ("data/producer", 0),
    ("text/show", 0),
    ("data/symbol", 0),
    ("data/reflect", 0),
    ("data/target", 0),
    ("effect/concurrent", 0),
    ("effect/dispose", 0),
    ("data/path", 0),
    ("effect/throw", 0),
    ("prim/sys/darwin", 0),
    ("prim/sys/linux", 0),
    ("prim/sys/bsd", 0),
    ("prim/sys/posix", 0),
    ("prim/sys/windows", 0),
    ("prim/sys/portable", 0),
    ("prim/sys", 0),
    ("effect/fs", 0),
    ("effect/io", 0),
    ("foreign/managed", 0),
    ("foreign/ptr", 0),
    ("prelude", 0),
    ("stdlib-byte-split-literal-depth-host-stack-repro", 0),
    ("stdlib-byte-view-nested-abi-repro", 0),
    ("stdlib-byte-view-nested-abi-sequenced", 0),
    ("stdlib-csv-char-contract-repro", 0),
    ("stdlib-csv-expected-text-stack-repro", 0),
    ("01-bounded-index", 0),
    ("02-vector-filter", 0),
    ("03-map-fusion", 1),
    ("04-productive-stream", 0),
    ("05-schema-generator", 4),
    ("06-counter-upgrade", 0),
    ("07-rejected-programs", 0),
    ("08-platform-simd", 1),
    ("09-foreign-codec", 0),
    ("10-wasm-component", 0),
    ("11-structured-tasks", 0),
    ("12-runtime-effects", 1),
];

/// A corpus module: its declared name, the path the test writes it under,
/// and the source.
fn corpus() -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    // Pathless scans give every implicit module the same name, "main".
    // Use the package identities so one module cannot hide another in the map.
    for (module, _, src) in cinch::driver::base_package().ordered_module_entries().unwrap() {
        out.push((module.name.clone(), module.path.clone(), src.to_owned()));
    }
    // Keep the five standalone parser regressions separate even though
    // they all declare Main. Other files in this suite are test fragments.
    let suite = common::cinch_corpus::root().join("bootstrap_parse");
    for entry in std::fs::read_dir(suite).expect("read parser regressions") {
        let path = entry.expect("parser regression").path();
        let case = path.file_stem().unwrap().to_str().unwrap();
        if case.starts_with("stdlib-") && path.extension().is_some_and(|ext| ext == "cinch") {
            let src = common::cinch_corpus::source("bootstrap_parse", case);
            out.push((case.to_owned(), format!("regressions/{case}"), src.to_owned()));
        }
    }
    let exdir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../examples/source");
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&exdir)
        .unwrap_or_else(|e| panic!("read {}: {e}", exdir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "cinch").unwrap_or(false))
        .collect();
    entries.sort();
    for p in entries {
        let src =
            std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
        let key = p.file_stem().unwrap().to_string_lossy().into_owned();
        // A relative path: the copy lands under the project's `corpus/`,
        // never back in the repository (joining an absolute path replaces
        // the directory it is joined onto).
        out.push((key.clone(), format!("examples/source/{key}"), src));
    }
    out
}

/// One module's parse result from the report.
#[derive(Default)]
struct ModuleFacts {
    unmodeled: usize,
    failed: bool,
    decls: BTreeSet<String>,
    ctors: BTreeSet<String>,
    fixities: BTreeSet<(String, usize, String)>,
}

fn parse_report(text: &str) -> (BTreeMap<String, ModuleFacts>, Vec<String>) {
    let mut mods: BTreeMap<String, ModuleFacts> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    let touch = |mods: &mut BTreeMap<String, ModuleFacts>, name: &str| {
        mods.entry(name.to_string()).or_default();
    };
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        match f.as_slice() {
            ["D", module, name] => {
                touch(&mut mods, module);
                mods.get_mut(*module).unwrap().decls.insert(name.to_string());
            }
            ["C", module, ctor] => {
                touch(&mut mods, module);
                mods.get_mut(*module).unwrap().ctors.insert(ctor.to_string());
            }
            ["X", module, assoc, prec, op] => {
                touch(&mut mods, module);
                mods.get_mut(*module)
                    .unwrap()
                    .fixities
                    .insert((assoc.to_string(), prec.parse().unwrap(), op.to_string()));
            }
            [module, "unmodeled", n] => {
                touch(&mut mods, module);
                mods.get_mut(*module).unwrap().unmodeled = n.parse().unwrap();
            }
            [module, "failed", ..] => {
                touch(&mut mods, module);
                mods.get_mut(*module).unwrap().failed = true;
            }
            _ => {}
        }
        if let Some(first) = f.first() {
            if !order.contains(&first.to_string()) {
                order.push(first.to_string());
            }
        }
    }
    (mods, order)
}

/// A declaration's name, as the compiler's own parser sees it.
fn decl_name(d: &cinch::ast::Decl) -> Option<String> {
    use cinch::ast::Decl::*;
    match d {
        Signature(s) => Some(s.name.text.clone()),
        Instance(i) => i.name.as_ref().map(|n| n.text.clone()),
        Data(x) => Some(x.name.text.clone()),
        OpenData(x) => Some(x.name.text.clone()),
        TypeAlias(x) => Some(x.name.text.clone()),
        Codata(x) => Some(x.name.text.clone()),
        ValueSig { name, .. } => Some(name.text.clone()),
        Equation { eq, .. } => Some(eq.name.text.clone()),
        Foreign(x) => Some(x.name.text.clone()),
        OpaqueType(x) => Some(x.name.text.clone()),
        Effect(x) => Some(x.name.text.clone()),
        Attributed { inner, .. } => decl_name(inner),
        _ => None,
    }
}

/// Every top-level declaration name the compiler's parser finds in a
/// corpus module, or `None` when the compiler itself refuses the source.
fn compiler_names(
    base: &cinch::parser::FixityTable,
    tables: &std::collections::HashMap<String, cinch::parser::FixityTable>,
    src: &str,
    path: &str,
) -> Option<BTreeSet<String>> {
    let parsed = cinch::driver::parse_source(src, path, base, tables).ok()?;
    let mut out = BTreeSet::new();
    for m in &parsed.modules {
        for d in &m.decls {
            if let Some(n) = decl_name(d) {
                out.insert(n);
            }
        }
    }
    Some(out)
}

/// The built parse program, in a project holding only its own sources: the
/// examples and the corpus are written after the build, because every
/// `.cinch` beside the entry joins the project (and corpus copies named like
/// prelude modules would shadow the embedded family).
fn built_program(tag: &str) -> (PathBuf, PathBuf) {
    let dir = common::project(tag, &[
        ("cinch/ast.cinch", AST_SRC),
        ("cinch/report.cinch", REPORT_SRC),
        ("cinch/parse.cinch", PARSE_SRC),
    ]);
    let lit = format!("{:?}", dir.to_string_lossy());
    std::fs::write(dir.join("Main.cinch"), RUN.replace("__DIR__", &lit)).expect("write run");
    let exe = common::build_executable(&dir, "Main.cinch", "parse")
        .unwrap_or_else(|e| panic!("building the parse program failed: {e}"));
    std::fs::write(dir.join("fib.cinch"), FIB).expect("write fib");
    std::fs::write(dir.join("classes.cinch"), CLASSES).expect("write classes");
    (dir, exe)
}

/// One run of the program over one corpus module (or none), in its own
/// process: its exit code, its stderr (the `cinch-alloc` line among it) and
/// the report it wrote.
fn run_one(dir: &std::path::Path, exe: &std::path::Path, module: Option<(&str, &str, &str)>) -> (Option<i32>, String, String) {
    run_with_workers(dir, exe, module, None)
}

fn run_with_workers(
    dir: &std::path::Path,
    exe: &std::path::Path,
    module: Option<(&str, &str, &str)>,
    workers: Option<&str>,
) -> (Option<i32>, String, String) {
    let mut manifest = String::new();
    if let Some((name, generated, src)) = module {
        let file = dir.join("corpus").join(format!("{generated}.cinch"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, src).unwrap_or_else(|e| panic!("write {}: {e}", file.display()));
        manifest.push_str(name);
        manifest.push('\t');
        manifest.push_str(&file.to_string_lossy());
        manifest.push('\n');
    }
    std::fs::write(dir.join("corpus.txt"), manifest).expect("write manifest");
    let _ = std::fs::remove_file(dir.join("report.txt"));
    let mut command = std::process::Command::new(exe);
    if let Some(count) = workers {
        command.env("CINCH_THREADS", count).env("CINCH_LEAK_CHECK", "1");
    }
    let out = command.current_dir(dir)
        .env("CINCH_ALLOC_STATS", "1")
        .output()
        .expect("run the parse program");
    let report = std::fs::read_to_string(dir.join("report.txt")).unwrap_or_default();
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), report)
}

#[test]
fn parallel_module_token_ranges_preserve_layout_and_order() {
    let (dir, exe) = built_program("parse-ranges");
    // An odd number of modules exercises the uneven parallel split. Braces
    // inside records and strings must not move or truncate a module boundary.
    let ranges = common::cinch_corpus::source("bootstrap_parse", "module_token_ranges");
    let (code, stderr, report) = run_one(&dir, &exe, Some(("RANGES", "ranges", ranges)));
    assert_eq!(code, Some(0), "{stderr}\n{report}");
    let (mods, _) = parse_report(&report);
    let parsed = &mods["RANGES"];
    assert_eq!(parsed.unmodeled, 0, "{report}");
    assert!(parsed.fixities.contains(&("infixl".into(), 5, "|+|".into())));
    let names: Vec<_> = report.lines().filter_map(|s| s.strip_prefix("D RANGES ")).collect();
    let positions = ["first", "second", "main"].map(|name| {
        names.iter().position(|&n| n == name).unwrap_or_else(|| panic!("missing {name}: {report}"))
    });
    assert!(positions[0] < positions[1] && positions[1] < positions[2], "{report}");

    let sections = common::cinch_corpus::source("bootstrap_parse", "source_section_order");
    let (code, stderr, report) = run_one(&dir, &exe, Some(("SECTIONS", "sections", sections)));
    assert_eq!(code, Some(0), "{stderr}\n{report}");
    let declarations: Vec<_> = report.lines()
        .filter_map(|s| s.strip_prefix("D SECTIONS "))
        .collect();
    assert_eq!(declarations, ["start", "start", "outer", "outer", "nested", "nested", "finish", "finish"], "{report}");

    let recovery = common::cinch_corpus::source("bootstrap_parse", "nested_recovery");
    let (code, stderr, report) = run_one(&dir, &exe, Some(("REC", "recovery", recovery)));
    assert_eq!(code, Some(0), "{stderr}\n{report}");
    assert_eq!(parse_report(&report).0["REC"].unmodeled, 2, "{report}");
    assert!(report.lines().any(|s| s == "C REC kept"), "{report}");
    assert!(report.lines().any(|s| s == "D REC following"), "{report}");

    // Exercise both the export loop and the last declaration in a long
    // implicit layout block. Exhausted fuel can silently yield an incomplete AST.
    let names: Vec<_> = (0..1024).map(|i| format!("value{i}")).collect();
    let mut source = format!("export {}\n", names.join(", "));
    for name in &names {
        source.push_str(&format!("{name}: Int\n{name} = 1\n"));
    }
    let (code, stderr, report) = run_one(&dir, &exe, Some(("LONG", "long", &source)));
    assert_eq!(code, Some(0), "{stderr}\n{report}");
    assert_eq!(parse_report(&report).0["LONG"].unmodeled, 0);
    let declarations: BTreeSet<_> = report.lines().filter_map(|s| s.strip_prefix("D LONG ")).collect();
    assert_eq!(declarations, names.iter().map(String::as_str).collect());
    let template = common::cinch_corpus::source("bootstrap_parse", "parallel_groups");
    let large: String = (0..1200)
        .map(|i| common::cinch_corpus::fill(template, &[("index", &i.to_string())]))
        .collect();
    // Exceed the raw-source partition threshold. Every group must see
    // the same prelude and keep its equations in source order.
    let plain: String = (0..2560)
        .map(|i| common::cinch_corpus::fill(template, &[("index", &i.to_string())]))
        .collect();
    let module_template = common::cinch_corpus::source("bootstrap_parse", "module_groups");
    // A single named module with many indented members. Hints must
    // stay with their subjects and case alternatives with their equations.
    let member = common::cinch_corpus::source("bootstrap_parse", "layout_member");
    let body: String = (0..1200)
        .map(|i| common::cinch_corpus::fill(member, &[("index", &i.to_string())]))
        .collect();
    let members = body.trim_end().replace('\n', "\n  ");
    let layout = common::cinch_corpus::fill(module_template, &[("index", "0"), ("members", &members)]);
    assert!(layout.len() >= 131_072);
    // Separate the two hints by more than a full worker range.
    let duplicate = common::cinch_corpus::fill(
        common::cinch_corpus::source("bootstrap_parse", "layout_duplicate_hint"),
        &[("groups", large.trim_end())],
    );
    let members = duplicate.trim_end().replace('\n', "\n  ");
    let hints = common::cinch_corpus::fill(module_template, &[("index", "0"), ("members", &members)]);
    assert!(hints.len() >= 65_536);
    let modules: String = (0..40)
        .map(|m| {
            let body: String = (m * 64..(m + 1) * 64)
                .map(|i| common::cinch_corpus::fill(template, &[("index", &i.to_string())]))
                .collect();
            let members = body.trim_end().replace('\n', "\n  ");
            common::cinch_corpus::fill(module_template, &[("index", &m.to_string()), ("members", &members)])
        })
        .collect();
    // The final equation belongs to a function named query. It must
    // not become a relational declaration defining x in a later task.
    let query = common::cinch_corpus::fill(
        common::cinch_corpus::source("bootstrap_parse", "query_after_groups"),
        &[("groups", &plain)],
    );
    assert!(plain.len() >= 131_072 && modules.len() >= 131_072);
    let markers = common::cinch_corpus::source("bootstrap_parse", "module_markers");
    let islands = common::cinch_corpus::source("bootstrap_parse", "section_islands");
    let windows = common::cinch_corpus::source("bootstrap_parse", "section_windows");
    let operators = common::cinch_corpus::source("bootstrap_parse", "section_operators");
    for (tag, input) in [
        ("PLAIN", plain.as_str()), ("MODULES", modules.as_str()), ("QUERY", query.as_str()),
        ("LAYOUT", layout.as_str()), ("HINTS", hints.as_str()), ("GROUPS", large.as_str()),
        ("BUNDLE", sections), ("REC", recovery), ("MARKERS", markers),
        ("ISLANDS", islands), ("OPERATORS", operators), ("WINDOWS", windows),
    ] {
        let mut reports = BTreeSet::new();
        for workers in ["1", "2", "4"] {
            let (code, stderr, report) = run_with_workers(
                &dir, &exe, Some((tag, "worker-comparison", input)), Some(workers),
            );
            assert_eq!(code, Some(0), "{tag}, {workers} workers: {stderr}");
            assert!(
                stderr.split_whitespace().any(|word| word == "leaked=0"),
                "{tag}, {workers} workers: {stderr}"
            );
            if tag == "HINTS" {
                assert!(report.lines().any(|s| s == "H HINTS hinted one function carries one inline hint"));
            }
            if tag == "LAYOUT" {
                assert_eq!(parse_report(&report).0[tag].unmodeled, 0);
                let ctors = report.lines().filter_map(|s| s.strip_prefix("C LAYOUT "));
                assert!(ctors.eq((0..1200).map(|i| format!("Wrap{i}"))));
                let values = report.lines().filter_map(|s| s.strip_prefix("D LAYOUT value"));
                assert!(values.eq((0..2400).map(|i| (i / 2).to_string())));
            }
            if matches!(tag, "GROUPS" | "PLAIN" | "MODULES" | "QUERY") {
                assert_eq!(parse_report(&report).0[tag].unmodeled, 0);
                let prefix = format!("D {tag} ");
                let names: Vec<_> = report.lines().filter_map(|s| s.strip_prefix(&prefix)).collect();
                let values = if tag == "QUERY" {
                    assert_eq!(names.first(), Some(&"query"));
                    assert_eq!(names.last(), Some(&"query"));
                    &names[1..names.len() - 1]
                } else {
                    names.as_slice()
                };
                assert_eq!(values.len(), if tag == "GROUPS" { 2400 } else { 5120 });
                for (i, pair) in values.chunks_exact(2).enumerate() {
                    let name = format!("function{i}");
                    assert_eq!(pair, [name.as_str(), name.as_str()]);
                }
            }
            if tag == "WINDOWS" {
                // The two comment openers straddle 16-byte windows starting
                // at the newline after a header. The quote in the first
                // comment must not hide the later Unicode operator.
                assert_eq!(parse_report(&report).0[tag].unmodeled, 0, "{report}");
                let names: Vec<_> = report.lines()
                    .filter_map(|s| s.strip_prefix("D WINDOWS "))
                    .collect();
                assert_eq!(names, ["dash-name", "next-name", "text", "window", "tail"], "{report}");
                assert!(report.lines().any(|s| s == "B WINDOWS window <= left"), "{report}");
            }
            if tag == "OPERATORS" {
                // Each importer parses successfully without the later module,
                // but gets a different tree. Check both direct and reexported
                // fixity, plus an unaffected file between the two retries.
                assert_eq!(parse_report(&report).0[tag].unmodeled, 0, "{report}");
                let chains: Vec<_> = report.lines()
                    .filter_map(|s| s.strip_prefix("B OPERATORS "))
                    .collect();
                assert_eq!(chains, [
                    "direct + right", "ordinary + left", "indirect + right",
                ], "{report}");
            }
            if tag == "ISLANDS" {
                // The first real bang follows a complete 16-byte scan window
                // starting at the preceding newline. Keep the padding in the
                // fixture. Eighteen sections exceed the worker task budget,
                // exercising source-size partitioning and ordered reassembly.
                assert_eq!(parse_report(&report).0[tag].unmodeled, 0, "{report}");
                let names: Vec<_> = report.lines()
                    .filter_map(|s| s.strip_prefix("D ISLANDS "))
                    .collect();
                assert_eq!(names, [
                    "before", "quoted", "line", "nested", "plain", "fenced",
                    "ticks", "letter", "after", "pad0", "pad1", "pad2", "pad3",
                    "pad4", "pad5", "pad6", "pad7", "pad8", "tail",
                ], "{report}");
            }
            if tag == "MARKERS" {
                // A quoted marker contributes nothing. Only the second module
                // requests witnesses, and only the third has an unchecked
                // invariant. Neither may affect the surrounding declarations.
                assert_eq!(parse_report(&report).0[tag].unmodeled, 1, "{report}");
                let names: Vec<_> = report.lines()
                    .filter_map(|s| s.strip_prefix("D MARKERS "))
                    .collect();
                assert_eq!(names, [
                    "keep-first", "capture", "effect/throw", "data/trace", "data/option",
                    "data/list", "packTraceRetryable", "packTraceRetryable",
                    "visitTraceRetryable", "visitTraceRetryable", "keep-last",
                ], "{report}");
            }
            reports.insert(report);
        }
        assert_eq!(reports.len(), 1, "{tag} changed with worker count");
    }
    // Both files fail lexing. The earlier unterminated string must win
    // over the later block comment, regardless of which worker returns first.
    let errors = common::cinch_corpus::source("bootstrap_parse", "section_errors");
    let mut reports = BTreeSet::new();
    for workers in ["1", "2", "4"] {
        let (code, stderr, report) = run_with_workers(
            &dir, &exe, Some(("ERROR", "worker-errors", errors)), Some(workers),
        );
        assert_eq!(code, Some(5), "{workers} workers: {stderr}\n{report}");
        assert!(stderr.split_whitespace().any(|word| word == "leaked=0"), "{stderr}");
        assert!(report.contains("ERROR failed ERROR:11:17:"), "{report}");
        reports.insert(report);
    }
    assert_eq!(reports.len(), 1, "first lexical error changed with worker count");
    common::cleanup(&dir);
}

#[test]
fn the_parser_reads_the_examples_and_agrees_on_the_corpus() {
    let corpus = corpus();
    let (dir, exe) = built_program("parse");

    // 1. the examples, alone: zero unmodeled nodes and the hand-listed facts.
    let (code, stderr, report) = run_one(&dir, &exe, None);
    assert_eq!(code, Some(0), "the examples run must exit 0\nstderr: {stderr}\nreport:\n{report}");
    let (mods, _) = parse_report(&report);
    let fib = mods.get("FIB").expect("FIB section");
    let classes = mods.get("CLASSES").expect("CLASSES section");
    assert_eq!(fib.unmodeled, 0, "fib.cinch must parse with zero unmodeled nodes\n{report}");
    assert_eq!(classes.unmodeled, 0, "classes.cinch must parse with zero unmodeled nodes\n{report}");
    for name in ["fib", "main"] {
        assert!(fib.decls.contains(name), "fib.cinch declaration `{name}` missing");
    }
    for name in ["Box", "|+|", "Wrap", "Box_Wrap", "twice", "main"] {
        assert!(classes.decls.contains(name), "classes.cinch declaration `{name}` missing");
    }
    assert!(classes.ctors.contains("W"), "classes.cinch constructor `W` missing");
    assert!(
        classes.fixities.contains(&("infixl".to_string(), 5, "|+|".to_string())),
        "classes.cinch fixity `infixl 5 |+|` missing: {:?}",
        classes.fixities
    );

    // 2. every corpus module in its own process: blocked ones stop at the
    // heap cap, every other one parses, and its unmodeled count is measured.
    let prelude = cinch::driver::parse_prelude(&[]).expect("the embedded prelude parses");
    let mut measured: Vec<(String, usize)> = Vec::new();
    let mut problems: Vec<String> = Vec::new();
    for (name, generated, src) in &corpus {
        let (code, stderr, report) = run_one(&dir, &exe, Some((name, generated, src)));
        let alloc = stderr.lines().find(|l| l.starts_with("cinch-alloc:")).unwrap_or("").to_string();
        let (mods, _) = parse_report(&report);
        let Some(m) = mods.get(name.as_str()) else {
            problems.push(format!("{name}: no report line (exit {code:?}, {alloc})\n{stderr}"));
            continue;
        };
        if m.failed {
            problems.push(format!("{name}: failed to parse (exit {code:?})"));
            continue;
        }
        measured.push((name.clone(), m.unmodeled));
        // 3. agreement with the compiler's own parser as a subset relation:
        // a name the compiler finds and the ladder misses must be accounted
        // for by an unmodeled node, or it is a silent drop.
        if let Some(want) = compiler_names(&prelude.base, &prelude.exported_fixities, src, name) {
            let missing: Vec<&String> = want.difference(&m.decls).collect();
            if missing.len() > m.unmodeled {
                problems.push(format!(
                    "{name}: {} declaration names the compiler finds are absent from Cinch.Parse with only {} unmodeled nodes to account for them: {missing:?}",
                    missing.len(),
                    m.unmodeled
                ));
            }
        }
    }
    common::cleanup(&dir);

    let expected: BTreeMap<&str, usize> = EXPECTED_UNMODELED.iter().copied().collect();
    let got: BTreeMap<&str, usize> = measured.iter().map(|(n, c)| (n.as_str(), *c)).collect();
    assert_eq!(got.len(), measured.len(), "duplicate parser corpus label");
    if expected != got {
        let table: String = measured
            .iter()
            .map(|(n, c)| format!("    ({n:?}, {c}),\n"))
            .collect();
        problems.push(format!(
            "the measured unmodeled counts differ from EXPECTED_UNMODELED; the measured table:\nconst EXPECTED_UNMODELED: &[(&str, usize)] = &[\n{table}];"
        ));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn record_syntax_keeps_labels_order_patterns_and_nested_values() {
    let dir = common::project("record_syntax", &[
        ("cinch/ast.cinch", AST_SRC),
        ("cinch/report.cinch", REPORT_SRC),
        ("cinch/parse.cinch", PARSE_SRC),
        ("Main.cinch", include_str!("../../compiler/programs/Run.RecordSyntax.cinch")),
    ]);
    let exe = common::build_executable(&dir, "Main.cinch", "record-syntax").expect("build record parser");
    let source = common::cinch_corpus::source("bootstrap_parse", "record_syntax_keeps_labels_order_patterns_and_nested_values");
    let prelude = cinch::driver::parse_prelude(&[]).unwrap();
    let native = cinch::driver::parse_source(source, "records", &prelude.base, &prelude.exported_fixities)
        .expect("the Native parser accepts these record forms");
    let equations: BTreeMap<_, _> = native.modules[0].decls.iter().filter_map(|decl| {
        if let cinch::ast::Decl::Equation { eq, .. } = decl { Some((eq.name.text.as_str(), eq)) } else { None }
    }).collect();
    let cinch::ast::Term::Record { fields, .. } = &equations["make"].body else { panic!("Native make is not a record") };
    assert_eq!(
        fields
            .iter()
            .filter_map(|f| match f {
                cinch::ast::RecordFieldInit::Field { path, .. } => match path.as_slice() {
                    [cinch::ast::OpticSeg::Field(name)] => Some(name.text.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect::<Vec<_>>(),
        ["value", "name", "zed"]
    );
    let cinch::ast::Pat::Record { fields, .. } = &equations["read"].pats[0] else { panic!("Native read lost its record pattern") };
    assert_eq!(
        fields
            .iter()
            .filter_map(|f| match f {
                cinch::ast::PatRecordField::Field(name, _) => Some(name.text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        ["value", "zed"]
    );
    let cinch::ast::Term::Record { fields, .. } = &equations["duplicates"].body else { panic!("Native duplicates is not a record") };
    assert_eq!(
        fields
            .iter()
            .filter_map(|f| match f {
                cinch::ast::RecordFieldInit::Field { path, .. } => match path.as_slice() {
                    [cinch::ast::OpticSeg::Field(name)] => Some(name.text.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect::<Vec<_>>(),
        ["value", "value"]
    );
    std::fs::write(dir.join("source.cinch"), source).unwrap();
    let output = std::process::Command::new(&exe).current_dir(&dir).output().unwrap();
    let report = common::read_output(&dir, "record-syntax-report.txt");
    assert_eq!(output.status.code(), Some(0), "{}\n{report}", String::from_utf8_lossy(&output.stderr));
    for expected in [
        "make[]=record(Box:value=42;name=string(kept);zed=7;)",
        "nested[]=apply(use:record(Box:value=record(other/Pair:second=2;first=1;);zed=0;name=string(nested);))",
        "read[record(Box:value=x;zed=n;);]=x",
        "project[box;]=project(box:value)",
        "direct[box;]=project(box:value)",
        "qualified[]=project(other/value:field)",
        "applied[]=project(apply(make:42):value)",
        "empty[]=record(Box:)",
        "trailing[]=record(Box:value=42;)",
        "duplicates[]=record(Box:value=1;value=2;)",
    ] {
        assert!(report.lines().any(|line| line == expected), "missing {expected}\n{report}");
    }
    // A malformed field must remain a parser failure or an explicit
    // unmodeled node; it must not become an empty/shortened record.
    for body in ["Box { value = 42", "Box { value 42 }", "Box { value = }", "Box { value = 42 name = 7 }", "Box { _ = 42 }", "Box { value = 42; name = 7 }", "(Box {}). _"] {
        let malformed = format!("make = {body}\n");
        assert!(cinch::driver::parse_source(&malformed, "malformed-record", &prelude.base, &prelude.exported_fixities).is_err(), "Native accepts negative parser control: {body}");
        std::fs::write(dir.join("source.cinch"), malformed).unwrap();
        let output = std::process::Command::new(&exe).current_dir(&dir).output().unwrap();
        assert_eq!(output.status.code(), Some(4), "malformed record accepted: {body}\n{}", String::from_utf8_lossy(&output.stderr));
    }
    std::fs::write(dir.join("source.cinch"), "read (Box {}) = 0\n").unwrap();
    let output = std::process::Command::new(&exe).current_dir(&dir).output().unwrap();
    assert_eq!(output.status.code(), Some(4), "empty record pattern silently accepted");
    common::cleanup(&dir);
}
