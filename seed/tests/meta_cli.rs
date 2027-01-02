//! Integration tests for the `cinch meta schema|query|inspect|explain|stats`
//! inspection commands (relational metaprogramming proposal section 13.1).
//!
//! Every case runs the built CLI against `tests/fixtures/meta-cli/routes.cinch`
//! and asserts on concrete output, including the error paths.

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::LazyLock;

/// A minimal base package: these fixtures declare `prelude: "none"`, so the
/// only thing the base has to supply is a parseable facade.
static BASE_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let dir = std::env::temp_dir().join(format!("cinch_meta_cli_base_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create base dir");
    std::fs::write(
        dir.join("package.toml"),
        common::cinch_corpus::source("meta_cli", "case"),
    )
    .unwrap();
    std::fs::write(dir.join("prelude.cinch"), prelude_src())
        .unwrap();
    unsafe {
        std::env::set_var("CINCH_BASE", &dir);
        std::env::set_var("CINCH_STDLIB", &dir);
    }
    dir
});

fn base_dir() -> &'static Path {
    BASE_DIR.as_path()
}

/// The fixture project, copied to a scratch directory so `cinch check`'s
/// `build/` output never lands in the source tree.
fn fixture_project() -> PathBuf {
    project_with("routes.cinch")
}

/// A scratch project whose single module is the named fixture file.
fn project_with(module_file: &str) -> PathBuf {
    static CTR: AtomicU64 = AtomicU64::new(0);
    let _ = base_dir();
    let n = CTR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cinch_meta_cli_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/meta-cli");
    std::fs::copy(src.join(module_file), dir.join(module_file)).expect("copy fixture");
    std::fs::write(
        dir.join("package.toml"),
        common::cinch_corpus::fill(&common::cinch_corpus::source("meta_cli", "project_with"), &[("module_file", &(module_file).to_string())]),
    )
    .unwrap();
    dir
}

/// The stage runner sets CINCH_TEST_COMPILER to an object-emission
/// wrapper. Its matched standalone executable handles CLI subcommands.
fn meta_command() -> std::process::Command {
    let compiler = std::env::var_os("CINCH_TEST_STANDALONE")
        .map(|dir| PathBuf::from(dir).join("cinch"))
        .unwrap_or_else(common::stage3_cli::stage3_compiler);
    let mut command = std::process::Command::new(compiler);
    command.arg("meta");
    command
}

/// Run `cinch meta <args>` in `dir`, returning `(status code, stdout, stderr)`.
fn meta(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = meta_command()
        .current_dir(dir)
        .env("CINCH_BASE", base_dir())
        .env("CINCH_STDLIB", base_dir())
        .args(args)
        .output()
        .expect("run cinch meta");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let (code, stdout, stderr) = meta(dir, args);
    assert_eq!(code, 0, "cinch meta {args:?} failed: {stderr}");
    stdout
}

#[test]
fn meta_schema_lists_user_table_fields_and_key() {
    let dir = fixture_project();
    let text = ok(&dir, &["schema", "routes.cinch"]);
    // The keyed table names every field, its types, and the `#[key(...)]` columns.
    let route: Vec<&str> = text
        .lines()
        .skip_while(|l| !l.starts_with("user/Main/Route "))
        .take(4)
        .collect();
    assert_eq!(route.len(), 4, "expected a header and three fields:\n{text}");
    assert!(route[0].contains("(Table, user-defined"), "{:?}", route[0]);
    assert!(route[1].contains("method [key]: String"), "{:?}", route[1]);
    assert!(route[2].contains("path [key]: String"), "{:?}", route[2]);
    assert!(route[3].contains("handler: Symbol"), "{:?}", route[3]);
    // A lattice reports its join, and a constrained table reports the check.
    assert!(text.contains(common::cinch_corpus::source("meta_cli", "meta_schema_lists_user_table_fields_and_key")), "lattice join missing:\n{text}");
    assert!(
        text.contains("check (handler != \"\"): handler must not be empty"),
        "check constraint missing:\n{text}"
    );

    // `--json` is the same information, machine readable.
    let json = ok(&dir, &["schema", "--json", "routes.cinch"]);
    let doc: serde_json::Value = serde_json::from_str(&json).expect("schema json");
    let route = doc["tables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "user/Main/Route")
        .expect("user/Main/Route in json schema");
    assert_eq!(route["key_columns"], serde_json::json!(["method", "path"]));
    assert_eq!(route["columns"][2]["name"], "handler");
    assert_eq!(route["columns"][2]["type"], "Symbol");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_query_returns_rows_in_every_format() {
    let dir = fixture_project();
    let query = "do { r <- Route; yield (r.method, r.path) }";

    let table = ok(&dir, &["query", query, "routes.cinch"]);
    assert!(table.contains("method"), "{table}");
    assert!(table.contains("path"), "{table}");
    for expected in ["GET", "/users", "POST", "/health", "DELETE"] {
        assert!(table.contains(expected), "missing {expected} in:\n{table}");
    }

    let json = ok(&dir, &["query", query, "--format", "json", "routes.cinch"]);
    let rows: serde_json::Value = serde_json::from_str(&json).expect("query json");
    let rows = rows.as_array().expect("array of rows");
    assert_eq!(rows.len(), 4, "{json}");
    assert!(rows.iter().any(|r| r["method"] == "GET" && r["path"] == "/users"));

    let csv = ok(&dir, &["query", query, "--format", "csv", "routes.cinch"]);
    let mut lines = csv.lines();
    assert_eq!(lines.next(), Some("method,path"));
    assert!(csv.contains("GET,/users"), "{csv}");
    assert_eq!(csv.lines().count(), 5, "{csv}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_query_reads_converged_recursive_rows_and_rejects_writes() {
    let dir = fixture_project();
    let text = ok(
        &dir,
        &[
            "query",
            "do { r <- Reach; guard (r.src == 1); yield (r.src, r.dst) }",
            "--format",
            "csv",
            "routes.cinch",
        ],
    );
    assert_eq!(text.lines().next(), Some("src,dst"), "{text}");
    assert!(text.contains("1,2") && text.contains("1,3") && text.contains("1,4"), "{text}");

    // A query that inserts is refused rather than silently mutating anything.
    let (code, _, stderr) = meta(
        &dir,
        &[
            "query",
            "do { r <- Route; insert (Route { method = r.method, path = r.path, handler = r.handler }) }",
            "routes.cinch",
        ],
    );
    assert_eq!(code, 1);
    assert!(stderr.contains("read-only"), "{stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_inspect_prints_canonical_order_and_honors_filter() {
    let dir = fixture_project();

    // Canonical order is the row's own column order, not insertion order.
    let reach = ok(&dir, &["inspect", "user/Main/Reach", "routes.cinch"]);
    assert!(reach.contains("(6 rows)"), "{reach}");
    let pairs: Vec<&str> = reach
        .lines()
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .map(|l| l.split_whitespace().next().unwrap_or(""))
        .collect();
    let mut sorted = pairs.clone();
    sorted.sort_unstable();
    assert_eq!(pairs, sorted, "rows are not in canonical order:\n{reach}");

    let filtered = ok(&dir, &["inspect", "Route", "--filter", "method=GET", "routes.cinch"]);
    assert!(filtered.contains("(2 rows)"), "{filtered}");
    assert!(!filtered.contains("POST"), "{filtered}");
    assert!(filtered.contains("/users") && filtered.contains("/health"), "{filtered}");

    // A lattice prints its joined value, which for `Max Nat` is the maximum.
    let hits = ok(&dir, &["inspect", "Hits", "routes.cinch"]);
    assert!(hits.contains("\"/users\""), "{hits}");
    assert!(hits.contains("9"), "the joined maximum is missing:\n{hits}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_explain_prints_a_derivation_tree_naming_rule_and_premises() {
    let dir = fixture_project();

    // One hop: the base rule over the edge table.
    let base = ok(&dir, &["explain", "Reach", "1,2", "routes.cinch"]);
    assert!(base.contains("user/Main/Reach 1, 2"), "{base}");
    assert!(base.contains("<- rule reach-base"), "{base}");
    assert!(base.contains("user/Main/Hop"), "{base}");
    // The base rule's own premise is a `fact`, so it prints no deeper level.
    assert_eq!(base.matches("<- rule").count(), 1, "{base}");

    // Three hops: the recursive rule must chain back through the two-hop row,
    // and each level must name the premise it actually used.
    let deep = ok(&dir, &["explain", "Reach", "1,4", "routes.cinch"]);
    assert!(deep.contains("<- rule reach-step"), "{deep}");
    assert!(deep.contains("user/Main/Reach"), "the recursive premise is missing:\n{deep}");
    assert!(deep.contains("user/Main/Hop"), "{deep}");
    assert!(deep.contains("reach-base"), "the chain does not reach a base fact:\n{deep}");
    let depth = deep.matches("<- rule").count();
    assert_eq!(depth, 3, "expected a three-level proof tree:\n{deep}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_stats_reports_per_stratum_counts_and_join_order() {
    let dir = fixture_project();
    let text = ok(&dir, &["stats", "routes.cinch"]);
    assert!(text.contains("Strata ("), "{text}");
    // The recursive reachability stratum reports its rules, iterations and rows.
    let reach = text
        .lines()
        .find(|l| l.contains("tables=user/Main/Reach"))
        .unwrap_or_else(|| panic!("no reachability stratum:\n{text}"));
    assert!(reach.contains("[recursive]"), "{reach}");
    assert!(reach.contains("rules=2"), "{reach}");
    assert!(reach.contains("iters=4"), "{reach}");
    assert!(text.contains("Main/reach-base: iters="), "{text}");
    assert!(text.contains("Main/reach-step: iters="), "{text}");
    assert!(text.contains("user/Main/Hop=3"), "row counts missing:\n{text}");

    // `--explain-plan` prints the access path and join order for one rule.
    let plan = ok(&dir, &["stats", "--explain-plan", "Main.reach-step", "routes.cinch"]);
    assert!(plan.contains("rule Main.reach-step"), "{plan}");
    assert!(plan.contains("user/Main/Reach"), "{plan}");
    assert!(plan.contains("user/Main/Hop"), "{plan}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_inspection_errors_are_clear_and_nonzero() {
    let dir = fixture_project();

    let (code, _, stderr) = meta(&dir, &["inspect", "NoSuchTable", "routes.cinch"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("unknown meta table or lattice `NoSuchTable`"), "{stderr}");

    let (code, _, stderr) = meta(&dir, &["query", "do { r <- ", "routes.cinch"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("cinch meta query:"), "{stderr}");

    let (code, _, stderr) = meta(&dir, &["inspect", "Route", "--filter", "nope=1", "routes.cinch"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("has no column `nope`"), "{stderr}");

    let (code, _, stderr) = meta(&dir, &["explain", "Reach", "9,9", "routes.cinch"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("no row matching"), "{stderr}");

    let (code, _, stderr) = meta(&dir, &["stats", "--explain-plan", "no-such-rule", "routes.cinch"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("unknown meta rule `no-such-rule`"), "{stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_explain_renders_a_2000_level_proof_tree_on_a_small_stack() {
    let dir = project_with("deep-chain.cinch");
    let file = dir.join("deep-chain.cinch");
    let out = meta_command()
        .arg("explain")
        .arg(&file)
        .args(["Chain", "2000,1999"])
        .output()
        .expect("run stage3 meta explain");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "stage3 meta explain failed:\nstdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    assert!(
        stdout.contains("user/Main/Chain 2000, 1999"),
        "wrong root row:\n{}",
        stdout.lines().next().unwrap_or("")
    );
    // The chain is proven level by level, not truncated at a fixed depth.
    assert_eq!(
        stdout.matches("<- rule chain-step").count(),
        2000,
        "expected 2000 levels"
    );
    // Level 0 is a `fact`, so the deepest level prints its premise row only.
    assert!(
        stdout.contains("user/Main/Chain {0, 0}"),
        "the chain does not reach its seed row"
    );
    // Indentation is clamped so a deep tree stays linear in size, not quadratic.
    let widest = stdout.lines().map(|l| l.len()).max().unwrap_or(0);
    assert!(
        widest < 400,
        "a 2000-level tree grew to {widest} columns per line"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// --------------------------------------------------------------- meta diff

/// A git repository holding one fixture project, committed at `base` and
/// then again at `head` with `head_source`.
///
/// The test builds the repository itself rather than reaching into this
/// checkout's history: the diff is over one file's converged tables, so the
/// repository only has to contain that file and its manifest.
fn git_project(base_source: &str, head_source: &str) -> PathBuf {
    static CTR: AtomicU64 = AtomicU64::new(0);
    let n = CTR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cinch_meta_diff_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create repo dir");
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .current_dir(&dir)
            .args(args)
            .output()
            .expect("run git");
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q", "."]);
    std::fs::write(
        dir.join("package.toml"),
        common::cinch_corpus::source("meta_cli", "git_project"),
    )
    .unwrap();
    let commit = |source: &str, message: &str| {
        std::fs::write(dir.join("routes.cinch"), source).expect("write fixture");
        git(&["add", "-A"]);
        git(&[
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "user.name=test",
            "commit",
            "-qm",
            message,
        ]);
    };
    commit(base_source, "base");
    commit(head_source, "head");
    dir
}

fn prelude_src() -> &'static str {
    common::cinch_corpus::source("meta_cli", "prelude")
}

fn diff_base_src() -> &'static str {
    common::cinch_corpus::source("meta_cli", "diff_base")
}

fn diff_head_src() -> &'static str {
    common::cinch_corpus::source("meta_cli", "diff_head")
}

#[test]
fn meta_diff_between_two_git_revisions_reports_added_rows() {
    let dir = git_project(diff_base_src(), diff_head_src());
    let text = ok(&dir, &["diff", "HEAD~1..HEAD", "routes.cinch"]);
    // The new route appears, and nothing else: the base row is unchanged,
    // and the line shifts the second fact caused are not semantic changes.
    assert_eq!(text.trim(), "+ user/Main/Route: \"/b\", 'beta", "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_diff_between_identical_revisions_reports_no_differences() {
    let dir = git_project(diff_base_src(), diff_head_src());
    let text = ok(&dir, &["diff", "HEAD..HEAD", "routes.cinch"]);
    assert_eq!(text.trim(), "no table differences", "{text}");
    // The three-word spelling names the same range.
    let spaced = ok(&dir, &["diff", "HEAD~1", "HEAD", "routes.cinch"]);
    assert_eq!(spaced.trim(), "+ user/Main/Route: \"/b\", 'beta", "{spaced}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn meta_diff_rejects_a_malformed_range() {
    let dir = git_project(diff_base_src(), diff_head_src());
    let (code, _, stderr) = meta(&dir, &["diff", "HEAD", "routes.cinch"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("is not a revision range"), "{stderr}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn relational_plans_distinguish_fused_filtered_and_dynamic_lookups() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cinch/cinch_datalog");
    let inspect = |name| ok(&dir, &["stats", "--explain-plan", name, "first_and_membership.cinch"]);
    let projected = inspect("projected");
    assert!(projected.contains("first matching row via index on"), "{projected}");
    assert!(projected.contains("entries.code"), "{projected}");
    let guarded = inspect("filtered");
    assert!(guarded.contains("generic call (first requires"), "{guarded}");
    assert!(guarded.contains("all matching rows via index on"), "{guarded}");
    let scan = inspect("scan");
    assert!(scan.contains("by requires a direct static table"), "{scan}");
    let member = inspect("contains");
    assert!(member.contains("whole-row equality via index on"), "{member}");
}
