//! HTTP cookies and the cookie jar against the reference SDK's (`tooling/cookie_vectors.go`): Set-Cookie
//! lines parse to identical fields or the identical error, strict and lenient Cookie header parsing agree,
//! constructed cookies serialize and validate identically, and scripted jar scenarios (hosts, ports, paths,
//! schemes, expiry over time, replacement order, public suffixes, IP addresses, internationalized hosts)
//! send the same cookies in the same order. Punycode, which canonicalizes internationalized hosts, is checked
//! against Python's bootstring codec.
mod common;

use serde_json::Value;

/// A Cinch string literal.
fn lit(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\r' => out.push_str("\\r"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A list of Cinch string literals.
fn list(v: &Value) -> String {
    format!("[{}]", v.as_array().unwrap().iter().map(|s| lit(s.as_str().unwrap())).collect::<Vec<_>>().join(", "))
}

/// A Cinch Int literal (negative values as a subtraction).
fn int(s: &str) -> String {
    match s.strip_prefix('-') {
        Some(n) => format!("(0 - {n})"),
        None => s.to_string(),
    }
}

/// The SameSite constructor for the reference's numbering.
fn same_site(s: &str) -> &'static str {
    match s {
        "1" => "SameSiteDefault",
        "2" => "SameSiteLax",
        "3" => "SameSiteStrict",
        "4" => "SameSiteNone",
        _ => "SameSiteUnset",
    }
}

/// A flag as a Cinch Bool.
fn flag(s: &str) -> &'static str {
    if s == "1" { "True" } else { "False" }
}

/// Every row of the fixture as a checked expression.
fn rows() -> Vec<String> {
    let f: Value = serde_json::from_str(include_str!("fixtures/cookie-vectors.json")).unwrap();
    let mut rows = Vec::new();
    for r in f["set"].as_array().unwrap() {
        rows.push(format!("set-row {} {}", lit(r["line"].as_str().unwrap()), lit(r["result"].as_str().unwrap())));
    }
    for r in f["cookie"].as_array().unwrap() {
        rows.push(format!("strict-row {} {}", lit(r["line"].as_str().unwrap()), lit(r["result"].as_str().unwrap())));
    }
    for r in f["read"].as_array().unwrap() {
        rows.push(format!("read-row {} {} {}", lit(r["line"].as_str().unwrap()), lit(r["filter"].as_str().unwrap()), lit(r["result"].as_str().unwrap())));
    }
    for r in f["string"].as_array().unwrap() {
        let x: Vec<&str> = r["fields"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        let expires = if x[5] == "-" { "None".to_string() } else { format!("(Some {})", int(x[5])) };
        let cookie = format!(
            "(Cookie {} {} {} {} {} {expires} \"\" {} {} {} {} {} \"\" Nil)",
            lit(x[0]), lit(x[1]), flag(x[2]), lit(x[3]), lit(x[4]), int(x[6]), flag(x[7]), flag(x[8]), same_site(x[9]), flag(x[10])
        );
        rows.push(format!("string-row {cookie} {} {}", lit(r["string"].as_str().unwrap()), lit(r["valid"].as_str().unwrap())));
    }
    for sc in f["jar"].as_array().unwrap() {
        let steps = sc["steps"].as_array().unwrap().iter().map(|st| {
            let head = format!("{} {} {} {} {}", lit(st["url"].as_str().unwrap()), st["time"], lit(st["scheme"].as_str().unwrap()), lit(st["host"].as_str().unwrap()), lit(st["path"].as_str().unwrap()));
            if st["op"] == "set" { format!("Put {head} {}", list(&st["lines"])) } else { format!("Ask {head} {}", lit(st["want"].as_str().unwrap())) }
        }).collect::<Vec<_>>().join(", ");
        let psl = if sc["psl"].as_bool().unwrap() { "True" } else { "False" };
        rows.push(format!("scenario {psl} False [{steps}]"));
        rows.push(format!("scenario {psl} True [{steps}]"));
    }
    rows
}

/// Every row matches the reference.
#[test]
fn cookies_and_jar_match_reference() {
    let rows = rows();
    assert!(rows.len() < 200, "the exit status names the failing row, so rows must stay under 200");
    let dir = common::project("cookie", &[
        ("data/cookie-jar.cinch", include_str!("../../packages/stdlib/data/cookie-jar.cinch")),
        ("text/cookie.cinch", include_str!("../../packages/stdlib/text/cookie.cinch")),
        ("text/punycode.cinch", include_str!("../../packages/stdlib/text/punycode.cinch")),
        ("text/url.cinch", include_str!("../../packages/stdlib/text/url.cinch")),
        ("text/url/codec.cinch", include_str!("../../packages/stdlib/text/url/codec.cinch")),
        ("text/url/error.cinch", include_str!("../../packages/stdlib/text/url/error.cinch")),
        ("text/url/ip.cinch", include_str!("../../packages/stdlib/text/url/ip.cinch")),
        ("text/url/model.cinch", include_str!("../../packages/stdlib/text/url/model.cinch")),
        ("text/url/parser.cinch", include_str!("../../packages/stdlib/text/url/parser.cinch")),
        ("text/url/query.cinch", include_str!("../../packages/stdlib/text/url/query.cinch")),
        ("text/url/resolve.cinch", include_str!("../../packages/stdlib/text/url/resolve.cinch")),
        ("text/url/scan.cinch", include_str!("../../packages/stdlib/text/url/scan.cinch")),
        ("text/url/userinfo.cinch", include_str!("../../packages/stdlib/text/url/userinfo.cinch")),
        ("Main.cinch", &common::cinch_corpus::fill(&common::cinch_corpus::source("lib_cookie", "cookies_and_jar_match_reference"), &[("_n_HELPERS", &(helpers_src()).to_string()), ("_p0", &(rows.join(",\n    ")).to_string())])),
    ]);
    assert_eq!(common::run(&dir, "Main.cinch"), 200, "the exit status is the first failing row; 200 means all passed");
    common::cleanup(&dir);
}

/// Punycode encodings, decodings, refusals and host conversions match Python's bootstring codec
/// (`tooling/punycode_vectors.py`).
#[test]
fn punycode_matches_reference() {
    let f: Value = serde_json::from_str(include_str!("fixtures/punycode-vectors.json")).unwrap();
    let pair = |r: &Value, i: usize| lit(r[i].as_str().unwrap());
    let mut rows = Vec::new();
    rows.extend(f["encode"].as_array().unwrap().iter().map(|r| format!("enc {} {}", pair(r, 0), pair(r, 1))));
    rows.extend(f["decode"].as_array().unwrap().iter().map(|r| match r[1].as_str() {
        Some(s) => format!("dec {} {}", pair(r, 0), lit(s)),
        None => format!("bad {}", pair(r, 0)),
    }));
    rows.extend(f["hosts"].as_array().unwrap().iter().map(|r| format!("host {} {}", pair(r, 0), pair(r, 1))));
    assert!(rows.len() < 200);
    let main = common::cinch_corpus::fill(&common::cinch_corpus::source("lib_cookie", "punycode_matches_reference"), &[("_p0", &(rows.join(",\n    ")).to_string())]);
    let dir = common::project("punycode", &[("text/punycode.cinch", include_str!("../../packages/stdlib/text/punycode.cinch")), ("Main.cinch", &main)]);
    assert_eq!(common::run(&dir, "Main.cinch"), 200, "the exit status is the first failing row; 200 means all passed");
    common::cleanup(&dir);
}

/// Every public and private declaration has canonical module-owned documentation.
#[test]
fn cookie_declarations_have_canonical_documentation() {
    common::assert_documented("Text.Cookie", include_str!("../../packages/stdlib/text/cookie.cinch"));
    common::assert_documented("Data.CookieJar", include_str!("../../packages/stdlib/data/cookie-jar.cinch"));
    common::assert_documented("Text.Punycode", include_str!("../../packages/stdlib/text/punycode.cinch"));
}

/// Checked consumer helpers.
fn helpers_src() -> &'static str {
    common::cinch_corpus::source("lib_cookie", "helpers")
}
