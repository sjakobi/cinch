use std::env;
use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::process::Command;

// Both backends use the lexer's canonical token spellings. The scanner
// itself compares packed integers and may change its dispatch strategy.
fn emit_keywords(out: &std::path::Path) -> String {
    const SOURCE: &str = "../../packages/stdlib/text/lex.cinch";
    println!("cargo:rerun-if-changed={SOURCE}");
    let source = std::fs::read_to_string(SOURCE).expect("read Cinch keyword table");
    let mut rust =
        String::from("#[inline(always)] fn is_keyword(s: &[u8]) -> bool { match s.len() {\n");
    let mut metal = String::from("inline bool is_keyword_bytes(device const uchar* src, uint start, uint len) { switch (len) {\n");
    let mut buckets = std::collections::BTreeMap::<usize, Vec<&str>>::new();
    let mut seen = std::collections::BTreeSet::new();
    for line in source.lines().map(str::trim) {
        let Some(binding) = line.strip_prefix("kw-") else { continue };
        if binding.ends_with(": Token") { continue; }
        let (name, literal) = binding.split_once(" = TWord \"")
            .unwrap_or_else(|| panic!("unexpected keyword binding: {line}"));
        let word = literal.strip_suffix('"').expect("unterminated keyword");
        assert!(name.eq_ignore_ascii_case(word), "keyword token spelling: {name}");
        assert!(word.bytes().all(|b| b.is_ascii_alphabetic()) && seen.insert(name));
        buckets.entry(word.len()).or_default().push(word);
    }
    let scanner = source.split_once("keyword-token-at b i len =").expect("keyword scanner").1
        .split_once("\n\n").expect("end of keyword scanner").0;
    let used: std::collections::BTreeSet<_> = scanner.split_whitespace()
        .filter_map(|s| s.strip_prefix("kw-")).collect();
    assert_eq!(seen, used, "keyword table and lexer disagree");
    for (length, words) in buckets {
        let mut patterns = Vec::new();
        let mut tests = Vec::new();
        for word in words {
            patterns.push(format!("b{word:?}"));
            let bytes: Vec<_> = word
                .chars()
                .enumerate()
                .map(|(i, ch)| format!("src[start + {i}] == '{ch}'"))
                .collect();
            tests.push(format!("({})", bytes.join(" && ")));
        }
        rust.push_str(&format!(
            "{length} => matches!(s, {}),\n",
            patterns.join(" | ")
        ));
        metal.push_str(&format!("case {length}: return {};\n", tests.join(" || ")));
    }
    assert!(!seen.is_empty());
    rust.push_str("_ => false, } }\n");
    metal.push_str("default: return false; } }\n");
    std::fs::write(out.join("keywords.rs"), rust).expect("write keyword matcher");
    metal
}

// Generate both consumers from the full parser's literal U8 definitions.
// The fallback runtime Metal compiler must see exactly the offline source.
fn emit_token_tags(out: &std::path::Path) -> PathBuf {
    const SOURCE: &str = "../../compiler/cinch/parse/token-soa.cinch";
    println!("cargo:rerun-if-changed={SOURCE}");
    let source = std::fs::read_to_string(SOURCE).expect("read Cinch token tags");
    let mut rust = String::new();
    let mut metal = String::new();
    let mut seen = std::collections::BTreeSet::new();
    for line in source.lines() {
        let Some(def) = line.trim().strip_prefix("tok-tag-") else {
            continue;
        };
        let Some((name, value)) = def.split_once('=') else {
            continue;
        };
        let name = name.trim().replace('-', "_").to_ascii_uppercase();
        let value: u8 = value.trim().parse().expect("expected literal U8 token tag");
        assert!(seen.insert(value), "duplicate token tag {value}");
        rust.push_str(&format!("pub const TOK_{name}: u8 = {value};\n"));
        metal.push_str(&format!("constant uchar TOK_{name} = {value};\n"));
    }
    assert!(
        seen.iter().copied().eq(0..20),
        "expected dense token tags 0..19"
    );
    const BOUNDARY: &str = "../../compiler/cinch/parse/boundary.cinch";
    println!("cargo:rerun-if-changed={BOUNDARY}");
    let flags = std::fs::read_to_string(BOUNDARY).expect("read shared token flags");
    let mut mask = 0u8;
    for (cinch, name) in [
        ("fl-line-start", "LINE_START"),
        ("fl-col0", "COL0"),
        ("tok-flag-open", "OPEN_DELIM"),
        ("tok-flag-close", "CLOSE_DELIM"),
    ] {
        let bit: u8 = flags
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(lhs, _)| lhs.trim() == cinch)
            .unwrap_or_else(|| panic!("missing token flag {cinch}"))
            .1
            .trim()
            .parse()
            .expect("expected literal U8 token flag");
        assert!(
            bit.is_power_of_two() && mask & bit == 0,
            "invalid flag {cinch}"
        );
        mask |= bit;
        rust.push_str(&format!("pub const FLAG_{name}: u8 = {bit};\n"));
        metal.push_str(&format!("constant uchar FLAG_{name} = {bit};\n"));
    }
    std::fs::write(out.join("token_tags.rs"), rust).expect("write Rust token tags");
    let shader = include_str!("shaders/stage4_frontend.metal");
    let path = out.join("stage4_frontend.metal");
    std::fs::write(
        &path,
        shader
            .replace("// TOKEN_TAGS_FROM_CINCH", &metal)
            .replace("// KEYWORDS_FROM_CINCH", &emit_keywords(out)),
    )
    .expect("write Metal frontend");
    path
}

fn main() {
    println!("cargo:rerun-if-changed=shaders/stage4_frontend.metal");
    println!("cargo:rerun-if-changed=shaders/dict_resolve.metal");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let _frontend = emit_token_tags(&out_dir);
    let metallib_path = out_dir.join("stage4_frontend.metallib");
    let dict_metallib_path = out_dir.join("dict_resolve.metallib");

    #[cfg(target_os = "macos")]
    {
        for (src_rel, air_name, out_path) in [
            (
                _frontend.to_str().expect("Metal source path"),
                "stage4_frontend.air",
                &metallib_path,
            ),
            (
                "shaders/dict_resolve.metal",
                "dict_resolve.air",
                &dict_metallib_path,
            ),
        ] {
            let air_path = out_dir.join(air_name);
            let compiled = Command::new("xcrun")
                .args(["-sdk", "macosx", "metal", "-O3", "-c", src_rel, "-o"])
                .arg(&air_path)
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
                && Command::new("xcrun")
                    .args(["-sdk", "macosx", "metallib"])
                    .arg(&air_path)
                    .arg("-o")
                    .arg(out_path)
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);

            if !compiled {
                // Runtime `Metal.framework` compiles embedded MSL source directly.
                std::fs::write(out_path, &[]).expect("write fallback empty metallib");
            }
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        std::fs::write(&metallib_path, &[]).expect("write stub metallib");
        std::fs::write(&dict_metallib_path, &[]).expect("write stub dict metallib");
    }
}
