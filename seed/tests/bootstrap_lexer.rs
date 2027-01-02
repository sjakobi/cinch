//! The lexing-coverage prerequisite (compiler/README.md): `Text.Lex`
//! must lex what the compiler's own sources contain. This test lexes a
//! corpus of real `.cinch` sources through the runnable driver program
//! `compiler/programs/Run.Lex.cinch`, plus two synthetic self-hosting
//! sources (attributes and tick names), and asserts two things:
//!
//!   (a) every source lexes without a `LexedFail`, observed through the
//!       program (which writes one `<name>.lex` per listed source and
//!       returns the number that failed as its exit code), and
//!   (b) for every source the bootstrap compiler's own lexer and layout
//!       pass can read, the token kinds and their order agree token for
//!       token with that compiler, canonically rendered
//!       (`kind:spelling@line:col[!v]`, the contract
//!       `seed/tests/parsers.rs` states for the shared corpus).
//!
//! One run of the program per source. A run per source keeps each process
//! small and makes the runtime's `Exhausted` exit (73: the live heap past
//! `CINCH_HEAP_LIMIT`, or the stack overflowing) name the source that was
//! too big instead of failing the sweep.
//!
//! The bounded corpus covers primitive declarations, layout, attributes,
//! tick names and multibyte lookahead under each supported line ending.
//! The full sweep also checks the standard library and both example trees.
//! Run both with `cargo test --test bootstrap_lexer`.
//!
//! The program is a real artifact, built through `cinch::driver` and run
//! with its project directory as the working directory (it reads and writes
//! relative paths), never a program inlined in this file.

mod common;

use std::path::Path;

/// The runnable lexing-coverage program: it lexes the sources `corpus.txt`
/// names (or, without one, every `.cinch` file in its working directory)
/// and writes each one's rendered token stream.
const RUN: &str = include_str!("../../compiler/programs/Run.Lex.cinch");

// Exercise the checkout's scanner and layout together before the next
// Stage 3 provider refresh. Both still use the base library's token types.
fn lexer_project(tag: &str, main: &str) -> std::path::PathBuf {
    let text = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib/text");
    let main = main.replace("import text/lex ", "import current/scan ");
    let scanner = std::fs::read_to_string(text.join("lex.cinch"))
        .expect("read the checkout's lexer")
        .replace("import text/lex/layout ", "import current/lay ");
    let layout = std::fs::read_to_string(text.join("lex/layout.cinch")).expect("read layout");
    common::project(tag, &[
        ("Main.cinch", &main),
        ("current/scan.cinch", &scanner),
        ("current/lay.cinch", &layout),
    ])
}

#[test]
fn sliced_tokens_and_errors_keep_their_bundle_coordinates() {
    let main = common::cinch_corpus::source("bootstrap_lexer", "source_slice");
    let dir = lexer_project("lexer-slice", main);
    let result = common::run_executable(&dir, "Main.cinch");
    common::cleanup(&dir);
    assert_eq!(result, Ok(0));
}

/// A synthetic source exercising every attribute form whose raw inner
/// text the compiler's own `Attr` token reconstructs exactly.
fn attrs_src() -> &'static str { common::cinch_corpus::source("bootstrap_lexer", "attrs") }

/// Quoted delimiters cannot terminate the outer attribute or swallow the declaration.
fn quoted_attrs_src() -> &'static str {
    common::cinch_corpus::source("bootstrap_lexer", "quoted_attrs")
}

/// A synthetic source exercising the tick lexeme's name forms beside the
/// `Char` literal form.
fn ticks_src() -> &'static str { common::cinch_corpus::source("bootstrap_lexer", "ticks") }

/// A synthetic source exercising the sigil identifier rule (amendment
/// section 8): `!` and `?` continue a name in any position and in any run,
/// never start one, end the minus context like a letter, and a `!` tight
/// before a token tree stays the macro invocation's bang.
fn sigils_src() -> &'static str { common::cinch_corpus::source("bootstrap_lexer", "sigils") }

/// Escape a spelling's `\` and newline characters as `\\` and `\n`,
/// matching `Text.Lex.render-token` (one token per rendered line).
fn escape_spelling(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '\\' => vec!['\\', '\\'],
            '\n' => vec!['\\', 'n'],
            other => vec![other],
        })
        .collect()
}

/// The compiler's `Attr` spelling reconstructed as the raw inner text
/// `Text.Lex`'s `TAttr` carries. The compiler stores a paren group's
/// content WITHOUT its outer parens, and the `=` form's text with the
/// `=` included and already trimmed (`seed/src/lexer.rs`'s
/// `lex_attr`), so the `=` case is the name followed by that text
/// verbatim and every other case is the name with a parenthesized group.
fn attr_spelling(name: &str, args: &Option<String>) -> String {
    match args {
        None => name.to_string(),
        Some(a) if a.starts_with('=') => format!("{name}{a}"),
        Some(a) => format!("{name}({a})"),
    }
}

/// The canonical `kind:spelling@line:col[!v]` rendering, matching
/// `Text.Lex.render-token` exactly (that is the drift contract).
fn canon(tok: &cinch::lexer::Token) -> String {
    use cinch::lexer::Tok;
    let (kind, spelling): (&str, String) = match &tok.tok {
        Tok::VarId(s) => ("var", s.clone()),
        Tok::ConId(s) => ("con", s.clone()),
        Tok::Op(s) => ("op", s.clone()),
        Tok::Int(s) => ("int", s.clone()),
        Tok::FloatLit(s) => ("float", s.clone()),
        Tok::StrLit(s) => ("str", s.clone()),
        Tok::CharLit(s) => ("char", s.clone()),
        Tok::SymLit(s) => ("sym", s.clone()),
        Tok::TypeNameLit(s) => ("typename", s.clone()),
        Tok::Attr { name, args } => ("attr", attr_spelling(name, args)),
        Tok::InnerAttr { name, args } => ("inner-attr", attr_spelling(name, args)),
        Tok::Fragment(s) => ("frag", s.clone()),
        // A raw syntax island: its verbatim parts, with each `${...}` hole elided.
        Tok::Island(island) => ("island", island.parts.iter().map(|(part, _)| part.as_str()).collect::<Vec<_>>().join("${}")),
        Tok::Module => ("kw", "module".into()),
        Tok::Where => ("kw", "where".into()),
        Tok::Data => ("kw", "data".into()),
        Tok::Codata => ("kw", "codata".into()),
        Tok::Effect => ("kw", "effect".into()),
        Tok::Signature => ("kw", "signature".into()),
        Tok::Instance => ("kw", "instance".into()),
        Tok::Import => ("kw", "import".into()),
        Tok::As => ("kw", "as".into()),
        Tok::TypeKw => ("kw", "type".into()),
        Tok::Opaque => ("kw", "opaque".into()),
        Tok::Forall => ("kw", "forall".into()),
        Tok::Sigma => ("kw", "Sigma".into()),
        Tok::In => ("kw", "in".into()),
        Tok::Let => ("kw", "let".into()),
        Tok::Letrec => ("kw", "letrec".into()),
        Tok::If => ("kw", "if".into()),
        Tok::Then => ("kw", "then".into()),
        Tok::Else => ("kw", "else".into()),
        Tok::Case => ("kw", "case".into()),
        Tok::Of => ("kw", "of".into()),
        Tok::Try => ("kw", "try".into()),
        Tok::Catch => ("kw", "catch".into()),
        Tok::Do => ("kw", "do".into()),
        Tok::Handle => ("kw", "handle".into()),
        Tok::With => ("kw", "with".into()),
        Tok::Prim => ("kw", "prim".into()),
        Tok::Law => ("kw", "law".into()),
        Tok::Foreign => ("kw", "foreign".into()),
        Tok::Export => ("kw", "export".into()),
        Tok::Ccall => ("kw", "ccall".into()),
        Tok::Component => ("kw", "component".into()),
        Tok::Proof => ("kw", "proof".into()),
        Tok::Spec => ("kw", "spec".into()),
        Tok::Corec => ("kw", "corec".into()),
        Tok::Infix => ("kw", "infix".into()),
        Tok::Infixl => ("kw", "infixl".into()),
        Tok::Infixr => ("kw", "infixr".into()),
        Tok::Erased => ("kw", "erased".into()),
        Tok::Own => ("kw", "own".into()),
        Tok::Return => ("kw", "return".into()),
        Tok::Resume => ("kw", "resume".into()),
        Tok::Meta => ("kw", "meta".into()),
        Tok::Fact => ("kw", "fact".into()),
        Tok::Colon => ("colon", ":".into()),
        Tok::QualSlash => ("qualslash", "/".into()),
        Tok::ProjDot => ("projdot", ".".into()),
        Tok::OpticDot => ("opticdot", ".".into()),
        Tok::Arrow => ("punct", "->".into()),
        Tok::LArrow => ("punct", "<-".into()),
        Tok::LArrowOpt => ("larrowopt", "<-?".into()),
        Tok::Darrow => ("punct", "=>".into()),
        Tok::LQuote => ("punct", "[|".into()),
        Tok::RQuote => ("punct", "|]".into()),
        Tok::MultZero => ("punct", "%0".into()),
        Tok::MultOne => ("punct", "%1".into()),
        Tok::MultAff => ("punct", "%aff".into()),
        Tok::MultMany => ("punct", "%many".into()),
        Tok::Bang => ("punct", "!".into()),
        Tok::At => ("punct", "@".into()),
        Tok::Dot => ("punct", ".".into()),
        Tok::DotDot => ("punct", "..".into()),
        Tok::Equals => ("punct", "=".into()),
        Tok::Pipe => ("punct", "|".into()),
        Tok::Dollar => ("punct", "$".into()),
        Tok::Backslash => ("punct", "\\".into()),
        Tok::Tilde => ("punct", "~".into()),
        Tok::LParen => ("punct", "(".into()),
        Tok::RParen => ("punct", ")".into()),
        Tok::LBracket => ("punct", "[".into()),
        Tok::RBracket => ("punct", "]".into()),
        Tok::LBrace => ("punct", "{".into()),
        Tok::RBrace => ("punct", "}".into()),
        Tok::Comma => ("punct", ",".into()),
        Tok::Semicolon => ("punct", ";".into()),
        Tok::Underscore => ("punct", "_".into()),
        Tok::Eof => ("eof", String::new()),
    };
    let mut out = format!("{kind}:{}@{}:{}", escape_spelling(&spelling), tok.span.line(), tok.span.col());
    if tok.virtual_ {
        out.push_str("!v");
    }
    out
}

/// The compiler's own token stream for a source, canonically rendered and
/// newline joined, or `None` when the compiler itself cannot read it.
fn expected_stream(src: &str) -> Option<String> {
    let toks = cinch::lexer::lex(src).ok()?;
    let toks = cinch::layout::layout(toks).ok()?;
    Some(toks.iter().map(canon).collect::<Vec<_>>().join("\n"))
}

/// One repo source, labeled by its path relative to the compiler crate.
fn real(root: &Path, rel: &str) -> (String, String) {
    let path = root.join(rel);
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    (rel.to_string(), src)
}

/// Every `.cinch` source under `dir` (recursively), labeled by its path.
fn collect(dir: &Path, out: &mut Vec<(String, String)>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for e in entries {
        let p = e.expect("dir entry").path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().map(|x| x == "cinch").unwrap_or(false) {
            let src = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("read {}: {e}", p.display()));
            out.push((p.display().to_string(), src));
        }
    }
}

/// The bounded corpus: small real sources, and the two synthetic ones.
/// The `prim` fixtures carry the attribute, `prim` body and tick lexemes
/// whose tokens this rung adds; the prelude modules are the smallest real
/// modules that exercise layout (nesting, `where`, `case`, comments).
fn bounded_corpus(root: &Path) -> Vec<(String, String)> {
    let mut corpus = Vec::new();
    for rel in [
        "tests/fixtures/prim/bodies.cinch",
        "tests/fixtures/prim/laws.cinch",
        "../packages/stdlib/relation/eq.cinch",
        "../packages/stdlib/data/compose.cinch",
        "../packages/stdlib/data/ordering.cinch",
        // Parenthesized handlers exercise the matched-paren lookahead.
        "../packages/stdlib/effect/throw.cinch",
    ] {
        corpus.push(real(root, rel));
    }
    corpus.push(("synthetic-attrs.cinch".into(), attrs_src().to_string()));
    corpus.push(("synthetic-ticks.cinch".into(), ticks_src().to_string()));
    corpus.push(("synthetic-sigils.cinch".into(), sigils_src().to_string()));
    for name in ["word_runs", "short_spellings"] {
        corpus.push((format!("synthetic-{name}.cinch"),
            common::cinch_corpus::source("bootstrap_lexer", name).to_owned()));
    }
    let scalars = common::cinch_corpus::source("bootstrap_lexer", "scalar_lookahead");
    for (name, ending) in [("lf", "\n"), ("crlf", "\r\n"), ("cr", "\r")] {
        corpus.push((format!("scalars-{name}.cinch"), scalars.replace('\n', ending)));
    }
    corpus
}

/// The whole corpus: every prelude module, both example trees, the `prim`
/// fixtures, and the synthetics.
fn whole_corpus(root: &Path) -> Vec<(String, String)> {
    let mut corpus = Vec::new();
    collect(&root.join("../packages/stdlib"), &mut corpus);
    collect(&root.join("../examples/compiler"), &mut corpus);
    collect(&root.join("../examples/source"), &mut corpus);
    collect(&root.join("tests/fixtures/prim"), &mut corpus);
    corpus.push(("synthetic-attrs.cinch".into(), attrs_src().to_string()));
    corpus.push(("synthetic-ticks.cinch".into(), ticks_src().to_string()));
    corpus.push(("synthetic-sigils.cinch".into(), sigils_src().to_string()));
    for name in ["word_runs", "short_spellings"] {
        corpus.push((format!("synthetic-{name}.cinch"),
            common::cinch_corpus::source("bootstrap_lexer", name).to_owned()));
    }
    corpus.sort_by(|a, b| a.0.cmp(&b.0));
    corpus
}

/// Build the project once and run the built program per source. The exit
/// code is the number of sources the program failed to lex.
fn run_program(exe: &Path, dir: &Path, label: &str) -> i32 {
    let out = std::process::Command::new(exe)
        .current_dir(dir)
        .env("CINCH_LEAK_CHECK", "1")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("run {}: {e}", exe.display()));
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    match out.status.code() {
        Some(73) => panic!(
            "{label}: Run.Lex took the runtime's Exhausted exit (73): its live heap passed \
             CINCH_HEAP_LIMIT or its stack overflowed (the stderr line names which), so this \
             source needs more than one run is given. stderr:\n{stderr}"
        ),
        Some(74) => panic!("{label}: lexer leak check failed: {stderr}"),
        Some(code) => code,
        None => panic!("{label}: Run.Lex was signalled ({}), not a lexing failure:\n{stderr}", out.status),
    }
}

/// Drive the program over `corpus`, one run per source, and compare every
/// rendered stream with the compiler's own lexer and layout pass, answering
/// how many sources the two agreed on. `min_compared` is the floor this test
/// insists on, so a corpus that silently shrank fails rather than passes.
fn lex_and_compare(tag: &str, corpus: &[(String, String)], min_compared: usize) -> usize {
    // Install each corpus source as data after building the lexer.
    let dir = lexer_project(tag, RUN);
    std::fs::create_dir_all(dir.join("corpus")).unwrap();
    let exe = common::build_executable(&dir, "Main.cinch", "program")
        .unwrap_or_else(|e| panic!("build Run.Lex: {e}"));

    let mut compared = 0usize;
    for (i, (label, src)) in corpus.iter().enumerate() {
        let name = format!("corpus/c{i:04}.cinch");
        std::fs::write(dir.join(&name), src).unwrap();
        std::fs::write(dir.join("corpus.txt"), format!("{name}\n")).unwrap();

        let code = run_program(&exe, &dir, label);
        assert_eq!(code, 0, "{label}: Text.Lex refused this source (exit = the number that failed)");

        let lexed = std::fs::read_to_string(dir.join(format!("{name}.lex")))
            .unwrap_or_else(|e| panic!("{label}: no .lex output: {e}"));
        assert!(
            !lexed.starts_with("FAIL "),
            "{label}: Text.Lex refused a source this corpus requires it to lex: {}",
            lexed.trim()
        );
        if let Some(exp) = expected_stream(src) {
            let got = lexed.strip_suffix('\n').unwrap_or(&lexed);
            assert_eq!(got, exp, "{label}: the token stream drifts from the compiler's");
            compared += 1;
        }
    }
    assert!(
        compared >= min_compared,
        "expected at least {min_compared} sources to agree with the compiler, compared only {compared}"
    );
    common::cleanup(&dir);
    compared
}

/// (a) every source in the bounded corpus lexes without a `LexedFail` and
/// (b) each source the compiler can read agrees token for token.
#[test]
fn lexer_reads_the_corpus_and_agrees_with_the_compiler() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let corpus = bounded_corpus(root);
    assert!(corpus.len() >= 7, "the bounded corpus must hold at least 7 sources, found {}", corpus.len());
    let compared = lex_and_compare("lexer", &corpus, corpus.len());
    assert!(compared >= corpus.len(), "compared only {compared}");
}

#[test]
fn quoted_attribute_delimiters_agree_with_the_seed() {
    let source = [("quoted-attributes.cinch".to_string(), quoted_attrs_src().to_string())];
    assert_eq!(lex_and_compare("lexer-quoted-attrs", &source, 1), 1);
}

#[test]
fn unterminated_assignment_attributes_return_a_lexical_error() {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let dir = common::project("lexer-attribute-eof", &[("Main.cinch", RUN)]);
    let exe = common::build_executable(&dir, "Main.cinch", "program")
        .unwrap_or_else(|e| panic!("build Run.Lex: {e}"));
    let cases = [
        ("open-string.cinch", common::cinch_corpus::source("bootstrap_lexer", "unterminated_assignment_attributes_return_a_lexical_error")),
        ("closed-string.cinch", common::cinch_corpus::source("bootstrap_lexer", "unterminated_assignment_attributes_return_a_lexical_error_2")),
        ("unquoted.cinch", common::cinch_corpus::source("bootstrap_lexer", "unterminated_assignment_attributes_return_a_lexical_error_3")),
    ];
    let mut listing = String::new();
    for (name, source) in cases {
        assert!(cinch::lexer::lex(source).is_err(), "{name}: seed accepted malformed input");
        std::fs::write(dir.join(name), source).unwrap();
        listing.push_str(name);
        listing.push('\n');
    }
    std::fs::write(dir.join("corpus.txt"), listing).unwrap();

    let mut child = Command::new(exe)
        .current_dir(&dir)
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("Text.Lex stalled at the end of an attribute");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    // Run.Lex reports whether it wrote the output. The file carries the lexical verdict.
    assert!(status.success(), "Run.Lex could not write its diagnostic files: {status}");
    for (name, _) in cases {
        let diag = std::fs::read_to_string(dir.join(format!("{name}.lex"))).unwrap();
        assert_eq!(diag.trim(), "FAIL refused: malformed attribute annotation");
    }
    common::cleanup(&dir);
}

/// The whole-prelude sweep the ladder's contract asks for: every prelude
/// module (55 and up), both example trees, the `prim` fixtures
/// and the synthetics, one bounded program run per source.
#[test]
fn the_whole_prelude_lexes_and_agrees_with_the_compiler() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let corpus = whole_corpus(root);
    assert!(corpus.len() >= 55, "the prelude's modules must be in the corpus, found {}", corpus.len());
    let compared = lex_and_compare("lexer-whole", &corpus, corpus.len());
    assert!(compared >= corpus.len(), "compared only {compared}");
}

/// The self-hosting forms are tokens that carry their text, not refusals:
/// the rendered streams for the synthetic attribute and tick sources name
/// the new kinds and their payloads, checked token for token against the
/// compiler's own reading of the same sources.
#[test]
fn the_self_hosting_forms_lex_to_carrying_tokens() {
    let dir = common::project("lexer-forms", &[("Main.cinch", RUN)]);
    std::fs::write(dir.join("attrs.cinch"), attrs_src()).unwrap();
    std::fs::write(dir.join("ticks.cinch"), ticks_src()).unwrap();
    std::fs::write(dir.join("corpus.txt"), "attrs.cinch\nticks.cinch\nMain.cinch\n").unwrap();
    let exe = common::build_executable(&dir, "Main.cinch", "program")
        .unwrap_or_else(|e| panic!("build Run.Lex: {e}"));
    let code = run_program(&exe, &dir, "the self-hosting forms");
    assert_eq!(code, 0, "the self-hosting forms must all lex");

    let attrs = std::fs::read_to_string(dir.join("attrs.cinch.lex")).unwrap();
    let ticks = std::fs::read_to_string(dir.join("ticks.cinch.lex")).unwrap();

    for want in ["attr:inline@", "attr:weight(3)@", "attr:repr(C)@", "attr:flag=true@", "attr:trim=on@"] {
        assert!(attrs.contains(want), "attrs.cinch must render `{want}`:\n{attrs}");
    }
    for want in ["char:a@", "sym:name@", common::cinch_corpus::source("bootstrap_lexer", "the_self_hosting_forms_lex_to_carrying_tokens"), "sym:b@"] {
        assert!(ticks.contains(want), "ticks.cinch must render `{want}`:\n{ticks}");
    }

    // The carried text is the compiler's own (`Attr`'s inner text, the tick
    // names), not merely present: both streams agree token for token.
    for (name, src) in [("attrs.cinch", attrs_src()), ("ticks.cinch", ticks_src())] {
        if let Some(exp) = expected_stream(src) {
            let got = std::fs::read_to_string(dir.join(format!("{name}.lex"))).unwrap();
            assert_eq!(got.strip_suffix('\n').unwrap_or(&got), exp, "{name}: drifts from the compiler's");
        }
    }

    common::cleanup(&dir);
}
