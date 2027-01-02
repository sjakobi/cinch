//! Tokenizer for the draft 0.3 surface syntax.
//!
//! Lexical rules follow `design/surface-syntax-v2-proposal.md`:
//! comment recognition wins over symbol identifiers, tight punctuation (`-`,
//! `/`, `:`, `.`) separates qualification/typing/projection from operators and
//! optics, reserved punctuation is matched longest first, tabs are rejected in
//! indentation, identifiers are ASCII, string and character contents are
//! Unicode scalar values.

use crate::{Error, Result};
use std::fmt;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// A source position: a dense index into the process-wide span table.
///
/// A position is two numbers, the line and the column, and every token,
/// syntax node and error only ever needs *which* position it came from: no
/// pass of the compiler reads a position except to render a diagnostic.
/// Carrying the pair inside every node therefore paid eight bytes of
/// provenance per node for data that is written once by the lexer and read
/// by the error renderer. The table holds one entry per distinct `(line,
/// column)` pair, so a node carries four bytes and every copy of a position
/// shares one table entry. Structural artefacts (interface rows, body
/// fingerprints, emitted IR) are built from nodes and their names, never
/// from this table, so a source position cannot reach a fingerprint.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Span(u32);

/// The dense side table: `entries` is indexed by [`Span`] id, and `lines`
/// interns `(line, column)` so equal positions are equal ids.
///
/// Interned columns, grouped by line: one entry per token start, so a
/// line's vector is short and a linear scan beats a second hash. The lines
/// are a map, not a vector, because the frontend analyses files behind
/// synthetic line bands (`BAND_WIDTH` apart), so line numbers are sparse.
/// Interning is what keeps [`Span`] equality meaningful: two positions
/// compare equal exactly when their line and column do.
#[derive(Default)]
struct SpanTable {
    entries: Vec<(u32, u32)>,
    lines: HashMap<u32, Vec<(u32, u32)>>,
}

static SPANS: LazyLock<Mutex<SpanTable>> = LazyLock::new(|| Mutex::new(SpanTable::default()));

fn span_table() -> &'static Mutex<SpanTable> {
    &SPANS
}

impl Span {
    /// The position at `line`, `col`, interned into the dense table.
    pub fn new(line: u32, col: u32) -> Span {
        let mut table = span_table().lock().unwrap_or_else(|e| e.into_inner());
        // Disjoint fields: the line's column list and the dense entries are
        // borrowed separately, so one lookup can extend both.
        let SpanTable { entries, lines } = &mut *table;
        let columns = lines.entry(line).or_default();
        if let Some(&(_, id)) = columns.iter().find(|(c, _)| *c == col) {
            return Span(id);
        }
        let id = entries.len() as u32;
        assert_ne!(id, u32::MAX, "the span table cannot grow past its id space");
        entries.push((line, col));
        columns.push((col, id));
        Span(id)
    }

    /// The `(line, column)` this position names.
    ///
    /// A table entry never changes once written, so each thread memoizes the
    /// last one it resolved: the layout and analysis passes read the same
    /// token's position several times in a row, and a repeated read costs
    /// one thread-local load instead of the table lock.
    fn position(self) -> (u32, u32) {
        LAST.with(|last| {
            let (id, line, col) = last.get();
            if id == self.0 {
                return (line, col);
            }
            let table = span_table().lock().unwrap_or_else(|e| e.into_inner());
            let position = table.entries[self.0 as usize];
            drop(table);
            last.set((self.0, position.0, position.1));
            position
        })
    }

    /// The line this position names.
    pub fn line(self) -> u32 {
        self.position().0
    }

    /// The column this position names.
    pub fn col(self) -> u32 {
        self.position().1
    }
}

thread_local! {
    /// The last resolved span, as `(id, line, column)`; `u32::MAX` is empty.
    static LAST: std::cell::Cell<(u32, u32, u32)> =
        const { std::cell::Cell::new((u32::MAX, 0, 0)) };
}

impl fmt::Debug for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The table id is an implementation detail: a debug rendering names
        // the position, exactly as the derived form did before the table.
        write!(f, "Span {{ line: {}, col: {} }}", self.line(), self.col())
    }
}

/// Expansion provenance for generated syntax (modules specification
/// section 8: source maps retain expansion provenance for diagnostics):
/// which expansion produced a node, its invocation site, and the enclosing
/// expansion when generation happens inside generated code.
#[derive(Clone, Debug)]
pub struct ExpSite {
    /// The macro or generator that produced the syntax.
    pub name: String,
    /// The invocation site in the caller's source.
    pub call: Span,
    /// The file the template came from, for the rendered form.
    pub origin: String,
    /// The template's own span, in `origin`'s coordinates.
    pub template: Span,
    /// The expansion this one happened inside, if any.
    pub parent: Option<Span>,
    /// Provenance derivation index into `ProvenanceArena`, if derived by a `meta` rule.
    pub derivation: Option<u32>,
}

thread_local! {
    static EXPANSIONS: std::cell::RefCell<Vec<ExpSite>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The marker `col` of a generated span; `line` indexes the expansion
/// arena (one-based). Real spans never carry this column.
const EXP_COL: u32 = u32::MAX;

/// Record one expansion and return a span that renders its provenance.
/// Generated syntax carries such spans so diagnostics trace back through
/// expansions to the template and the call site.
pub fn record_expansion(site: ExpSite) -> Span {
    EXPANSIONS.with(|e| {
        let mut e = e.borrow_mut();
        e.push(site);
        Span::new(e.len() as u32, EXP_COL)
    })
}

/// Is `span` a generated span carrying expansion provenance?
pub fn is_generated(span: Span) -> bool {
    span.col() == EXP_COL
}

/// The provenance recorded in a generated span.
pub fn expansion_of(span: Span) -> Option<ExpSite> {
    if span.col() != EXP_COL {
        return None;
    }
    EXPANSIONS.with(|e| e.borrow().get(span.line().saturating_sub(1) as usize).cloned())
}

/// How many expansions this thread has recorded. A generated span names
/// its expansion by position in this arena, so state holding one is only
/// meaningful beside the same arena.
pub fn expansion_count() -> usize {
    EXPANSIONS.with(|e| e.borrow().len())
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match expansion_of(*self) {
            Some(site) => {
                write!(f, "{}:{}:{} (in expansion of {} called at {}:{})", site.origin, site.template.line(), site.template.col(), site.name, site.call.line(), site.call.col())?;
                let mut parent = site.parent;
                while let Some(p) = parent {
                    match expansion_of(p) {
                        Some(outer) => {
                            write!(f, ", expanded from `{}` at {}:{}", outer.name, outer.call.line(), outer.call.col())?;
                            parent = outer.parent;
                        }
                        None => break,
                    }
                }
                Ok(())
            }
            None => write!(f, "{}:{}", self.line(), self.col()),
        }
    }
}

#[derive(crate::StackClone, Debug, PartialEq)]
pub enum Tok {
    // Names.
    VarId(String),
    ConId(String),
    /// Symbol identifier that is not reserved punctuation.
    Op(String),

    // Literals.
    /// Integer literal: the decimal digit string with a leading `-` for a
    /// signed literal or folded prefix negation (same form as `Pat::Int`);
    /// no other leading zeros.
    Int(String),
    FloatLit(String),
    StrLit(String),
    CharLit(String),
    /// `'name`: the tick lexeme's symbol form (surface grammar local
    /// amendments section 12). In expression or pattern position it is a
    /// `Symbol` literal; in a staging or macro name position it is the value
    /// `Name` of the spelling. The name is the identifier spelling after
    /// the tick (`lex_word`'s shape, dashes included).
    SymLit(String),
    /// `''T`: the tick lexeme's type-name form, the type `Name` of a
    /// staging or macro name position (section 12).
    TypeNameLit(String),

    // Reserved words.
    Module,
    Where,
    Data,
    Codata,
    Effect,
    Signature,
    Instance,
    Import,
    As,
    TypeKw,
    Opaque,
    Forall,
    Sigma,
    In,
    Let,
    Letrec,
    If,
    Then,
    Else,
    Case,
    Of,
    Do,
    Handle,
    With,
    Try,
    Catch,
    /// `prim` (primitive operations and inline target IR specification):
    /// a primitive operation with inline target-IR bodies.
    Prim,
    /// `law`: a signature law declaration.
    Law,
    Foreign,
    Export,
    Ccall,
    Component,
    Proof,
    Spec,
    Corec,
    Infix,
    Infixl,
    Infixr,
    Erased,
    Own,
    Return,
    Resume,
    /// `meta`: relational metaprogramming declarations (`meta table`, `meta
    /// lattice`, `meta attr`, `meta rule`, `meta lint`, `meta test`, `meta fn`).
    Meta,
    /// `fact`: top-level relational fact publication.
    Fact,

    // Reserved punctuation.
    /// Tight `:` (`x: T`, `Circle: Nat -> Shape`, `(0: U128)`). Whitespace
    /// on the left produces `Tok::Op(":")` (list cons).
    Colon,
    /// Tight `/` (`data/list/map`, `semigroup/(<>)`). Spaced or numeric `/`
    /// produces `Tok::Op("/")` (division).
    QualSlash,
    /// Tight `.` on the left (`p.x`, `user.address.city`, `.users.[0].name`).
    ProjDot,
    /// Leading `.` not tight on the left (`.name`, `.Some`, `.[]`, `.[k]`,
    /// or trailing/incomplete `.`).
    OpticDot,
    Arrow,
    LArrow,
    /// `<-?`, flat short-circuiting bind inside `do`.
    LArrowOpt,
    Darrow,
    /// `[|` typed quote open.
    LQuote,
    /// `|]` typed quote close.
    RQuote,
    MultZero,
    MultOne,
    MultAff,
    MultMany,
    Bang,
    At,
    Dot,
    /// Bare `..`, range-literal / open-row / record-spread separator.
    DotDot,
    Equals,
    Pipe,
    Dollar,
    Backslash,
    /// Bare `~`, reserved for memo bindings. Symbol runs like `~>` remain
    /// ordinary operators.
    Tilde,

    /// One `#[name]`, `#[name(args)]`, or `#[name = literal]` outer attribute.
    Attr { name: String, args: Option<String> },
    /// One `#![name]`, `#![name(args)]`, or `#![name = literal]` inner module attribute.
    InnerAttr { name: String, args: Option<String> },

    /// The verbatim inner text of a `prim` body's inline target-IR
    /// fragment (primitive operations and inline target IR
    /// specification section 2): the lexer captures the balanced `{
    /// ... }` region as raw text so fragment grammars (LLVM IR, native
    /// assembly) never pass through the surface tokenizer. The token
    /// sits between its real `LBrace` and `RBrace` tokens so the layout
    /// pass still sees balanced braces.
    Fragment(String),
    /// Verbatim text segments and `${ ... }` hole slices of a raw syntax island
    /// (`tag!{ ... }`, `tag!#{ ... }#`, or `` tag`...` ``), bracketed by real
    /// `LBrace` and `RBrace` tokens so indentation layout shields the island.
    Island(crate::island::IslandLexeme),

    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Semicolon,
    Underscore,

    Eof,
}

#[derive(crate::StackClone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
    /// True for `{`, `;`, `}` inserted by the layout pass.
    pub virtual_: bool,
}

impl Token {
    pub fn is(&self, t: &Tok) -> bool {
        &self.tok == t
    }
}

/// Symbol identifier characters, excluding reserved `$`, `\` and `.`.
fn is_symbol_char(c: char) -> bool {
    matches!(c, '!' | '#' | '%' | '&' | '*' | '+' | '/' | '<' | '=' | '>' | '?' | '@' | '^' | '|' | '~' | ':' | '-')
}

/// Identifier characters (`lex_word`'s set): ASCII alphanumeric, `_`, `'`,
/// and the sigils `!` and `?`. A sigil never starts a word (the dispatch
/// tests a letter or `_` first), so `!` and `?` in symbol position are
/// still operator runs (`!=`, `?`, `(!)`).
///
/// `is_ident_char` is also the "this character continues an identifier"
/// test the minus contract uses: a word ending in a sigil ends the word
/// like any other (`x!-3` subtracts, `x! -3` signs a literal).
fn is_ident_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '\'' || c == '!' || c == '?'
}

/// The identifier characters a dash may glue onto inside a word. Digits do
/// not continue an identifier across a dash (surface grammar local
/// amendments section 8), so `x-1` is subtraction while `x-y` is one name.
/// A sigil is a continuation character, so it glues like a letter.
fn is_dash_glue_char(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '\'' || c == '!' || c == '?'
}

/// Is a `!` with `next` after it the macro invocation's bang rather than
/// part of the name? `name!(...)`, `name![...]` and `name!{...}` are macro
/// calls (surface syntax `macro_call`), so a `!` tight before a token tree
/// opener ends the word.
fn is_macro_bang(c: char, next: Option<char>) -> bool {
    c == '!' && matches!(next, Some('(') | Some('[') | Some('{') | Some('#'))
}

/// Characters that end an expression and so keep a following `-` in
/// operator position: `f ()-1` and `x.y-1` subtract, while `f -42` and
/// `(-42)` sign a literal (surface grammar local amendments section 8).
fn is_expr_end_char(c: char) -> bool {
    matches!(c, ')' | ']' | '}' | '"' | '\'')
}

fn keyword(w: &str) -> Option<Tok> {
    use Tok::*;
    Some(match w {
        "module" => Module,
        "where" => Where,
        "data" => Data,
        "codata" => Codata,
        "effect" => Effect,
        "signature" => Signature,
        "instance" => Instance,
        "import" => Import,
        "as" => As,
        "type" => TypeKw,
        "opaque" => Opaque,
        "forall" => Forall,
        "Sigma" => Sigma,
        "in" => In,
        "let" => Let,
        "letrec" => Letrec,
        "if" => If,
        "then" => Then,
        "else" => Else,
        "case" => Case,
        "of" => Of,
        "do" => Do,
        "handle" => Handle,
        "with" => With,
        "try" => Try,
        "catch" => Catch,
        "prim" => Prim,
        "law" => Law,
        "foreign" => Foreign,
        "export" => Export,
        "ccall" => Ccall,
        "component" => Component,
        "proof" => Proof,
        "spec" => Spec,
        "corec" => Corec,
        "infix" => Infix,
        "infixl" => Infixl,
        "infixr" => Infixr,
        "erased" => Erased,
        "own" => Own,
        "return" => Return,
        "resume" => Resume,
        "meta" => Meta,
        "fact" => Fact,
        _ => return None,
    })
}

/// `dec = dec * mul + add` on a canonical decimal digit string.
fn dec_mul_add(dec: &mut String, mul: u32, add: u32) {
    let mut carry = add;
    let bytes = dec.as_bytes();
    let mut out = vec![0u8; bytes.len()];
    for i in (0..bytes.len()).rev() {
        let x = (bytes[i] - b'0') as u32 * mul + carry;
        out[i] = b'0' + (x % 10) as u8;
        carry = x / 10;
    }
    let mut s = String::new();
    while carry > 0 {
        s.push(char::from_digit(carry % 10, 10).unwrap());
        carry /= 10;
    }
    let s: String = s.chars().rev().collect();
    dec.clear();
    dec.push_str(&s);
    dec.push_str(std::str::from_utf8(&out).unwrap());
}

/// Canonical decimal digit string: no leading zeros (`"0"` for zero).
fn canon_dec(s: &str) -> String {
    let t = s.trim_start_matches('0');
    if t.is_empty() {
        "0".to_string()
    } else {
        t.to_string()
    }
}

/// Check whether `chars[pos..]` starts a Ruby squiggly heredoc opener
/// (`<<~DELIM` or `<<~'DELIM'`). Returns `Some((delim, raw, consumed_chars))`
/// when a well-formed opener is present, or `None` when `<<~` should be
/// treated as an ordinary operator (or when a malformed `'DELIM` needs a
/// diagnostic in the main lexer).
fn parse_heredoc_opener_at(chars: &[char], pos: usize) -> Option<(String, bool, usize)> {
    if chars.get(pos) != Some(&'<')
        || chars.get(pos + 1) != Some(&'<')
        || chars.get(pos + 2) != Some(&'~')
    {
        return None;
    }
    let mut k = pos + 3;
    let raw = if chars.get(k) == Some(&'\'') {
        k += 1;
        true
    } else {
        false
    };
    let Some(&first) = chars.get(k) else {
        return None;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    let start = k;
    while let Some(&c) = chars.get(k) {
        if c.is_ascii_alphanumeric() || c == '_' {
            k += 1;
        } else {
            break;
        }
    }
    let delim: String = chars[start..k].iter().collect();
    if raw {
        if chars.get(k) != Some(&'\'') {
            return None;
        }
        k += 1;
    }
    Some((delim, raw, k - pos))
}

/// Ruby `<<~`-style dedent: find the minimum number of leading `' '` / `'\t'`
/// characters across all non-blank lines, strip up to that many leading
/// whitespace characters from every line, and join with `'\n'`. When
/// `trailing_newline` is true and `lines` is non-empty, appends a final `'\n'`.
fn dedent_lines(lines: &[String], trailing_newline: bool) -> String {
    if lines.is_empty() {
        return String::new();
    }
    let min_indent = lines
        .iter()
        .filter(|l| l.chars().any(|c| c != ' ' && c != '\t'))
        .map(|l| l.chars().take_while(|c| *c == ' ' || *c == '\t').count())
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    for (idx, line) in lines.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let mut to_skip = min_indent;
        for c in line.chars() {
            if to_skip > 0 && (c == ' ' || c == '\t') {
                to_skip -= 1;
            } else {
                out.push(c);
            }
        }
    }
    if trailing_newline {
        out.push('\n');
    }
    out
}

/// Decode Cinch string escape sequences (`\\`, `\"`, `\'`, `\n`, `\r`, `\t`,
/// `\u{HEX}`) from a raw string slice.
fn unescape_string(raw: &str, span: Span) -> Result<String> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(esc) = chars.next() else {
            return Err(Error::at(span, "unterminated escape sequence"));
        };
        let decoded = match esc {
            '\\' => '\\',
            '"' => '"',
            '\'' => '\'',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                if chars.next() != Some('{') {
                    return Err(Error::at(span, "expected `{` after \\u escape"));
                }
                let mut hex = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(h) if h.is_ascii_hexdigit() => hex.push(h),
                        _ => return Err(Error::at(span, "malformed \\u escape")),
                    }
                }
                let v = u32::from_str_radix(&hex, 16)
                    .map_err(|_| Error::at(span, "malformed \\u escape"))?;
                match char::from_u32(v) {
                    Some(ch) => ch,
                    None => return Err(Error::at(span, "\\u escape is not a Unicode scalar value")),
                }
            }
            _ => return Err(Error::at(span, "unknown escape sequence")),
        };
        out.push(decoded);
    }
    Ok(out)
}

/// Normalize optional Unicode math/logic aliases to their canonical pure-ASCII
/// tokens outside of string literals, character literals, and comments.
/// Pure-ASCII files take an O(n) zero-allocation fast path.
fn normalize_unicode_math(src: &str) -> std::borrow::Cow<'_, str> {
    if src.is_ascii() {
        return std::borrow::Cow::Borrowed(src);
    }
    let chars: Vec<char> = src.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let mut block_depth: usize = 0;
    let mut in_line_comment = false;
    let mut in_string = false;
    let mut in_triple_string = false;
    let mut in_char = false;
    let mut pending_heredocs: std::collections::VecDeque<String> = std::collections::VecDeque::new();
    while i < n {
        let c = chars[i];
        if in_line_comment {
            out.push(c);
            i += 1;
            if c == '\n' {
                in_line_comment = false;
                if !pending_heredocs.is_empty() {
                    consume_heredoc_bodies_verbatim(&chars, &mut i, &mut out, &mut pending_heredocs);
                }
            }
            continue;
        }
        if block_depth > 0 {
            if c == '{' && i + 1 < n && chars[i + 1] == '-' {
                block_depth += 1;
                out.push('{');
                out.push('-');
                i += 2;
                continue;
            }
            if c == '-' && i + 1 < n && chars[i + 1] == '}' {
                block_depth -= 1;
                out.push('-');
                out.push('}');
                i += 2;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if in_triple_string {
            if c == '\\' && i + 1 < n {
                out.push(c);
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' && i + 2 < n && chars[i + 1] == '"' && chars[i + 2] == '"' {
                out.push('"');
                out.push('"');
                out.push('"');
                in_triple_string = false;
                i += 3;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if in_string {
            out.push(c);
            if c == '\\' && i + 1 < n {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if in_char {
            out.push(c);
            if c == '\\' && i + 1 < n {
                out.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '\'' {
                in_char = false;
            }
            i += 1;
            continue;
        }
        if c == '\n' && !pending_heredocs.is_empty() {
            out.push(c);
            i += 1;
            consume_heredoc_bodies_verbatim(&chars, &mut i, &mut out, &mut pending_heredocs);
            continue;
        }
        if c == '-' && i + 1 < n && chars[i + 1] == '-' {
            in_line_comment = true;
            out.push('-');
            out.push('-');
            i += 2;
            continue;
        }
        if c == '{' && i + 1 < n && chars[i + 1] == '-' {
            block_depth = 1;
            out.push('{');
            out.push('-');
            i += 2;
            continue;
        }
        if c == '<' {
            if let Some((delim, _, len)) = parse_heredoc_opener_at(&chars, i) {
                for &ch in &chars[i..i + len] {
                    out.push(ch);
                }
                pending_heredocs.push_back(delim);
                i += len;
                continue;
            }
        }
        if c == '"' && i + 2 < n && chars[i + 1] == '"' && chars[i + 2] == '"' {
            in_triple_string = true;
            out.push('"');
            out.push('"');
            out.push('"');
            i += 3;
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push(c);
            i += 1;
            continue;
        }
        if c == '\'' {
            in_char = true;
            out.push(c);
            i += 1;
            continue;
        }
        match c {
            '∀' => out.push_str("forall "),
            '∃' => out.push_str("exists "),
            '→' => out.push_str("->"),
            '⇒' => out.push_str("==>"),
            '↔' => out.push_str("<->"),
            '≤' => out.push_str("<="),
            '≥' => out.push_str(">="),
            '≠' => out.push_str("/="),
            '∧' => out.push_str("&&"),
            '∨' => out.push_str("||"),
            '¬' => out.push_str("Not "),
            '←' => out.push_str("<-"),
            '∣' => out.push_str("%|"),
            '×' => out.push('*'),
            _ => out.push(c),
        }
        i += 1;
    }
    std::borrow::Cow::Owned(out)
}

/// Copy queued heredoc bodies verbatim into `out` so Unicode math characters
/// inside heredoc bodies are never rewritten by `normalize_unicode_math`.
fn consume_heredoc_bodies_verbatim(
    chars: &[char],
    i: &mut usize,
    out: &mut String,
    pending: &mut std::collections::VecDeque<String>,
) {
    let n = chars.len();
    while let Some(delim) = pending.pop_front() {
        while *i < n {
            let line_start = *i;
            while *i < n && chars[*i] != '\n' && chars[*i] != '\r' {
                out.push(chars[*i]);
                *i += 1;
            }
            let line_end = *i;
            if *i < n && chars[*i] == '\r' {
                out.push('\r');
                *i += 1;
                if *i < n && chars[*i] == '\n' {
                    out.push('\n');
                    *i += 1;
                }
            } else if *i < n && chars[*i] == '\n' {
                out.push('\n');
                *i += 1;
            }
            let mut k = line_start;
            while k < line_end && (chars[k] == ' ' || chars[k] == '\t') {
                k += 1;
            }
            let rest: String = chars[k..line_end].iter().collect();
            if rest == delim {
                break;
            }
        }
    }
}

pub fn lex(src: &str) -> Result<Vec<Token>> {
    let normalized = normalize_unicode_math(src);
    Lexer::new(&normalized).run()
}

pub(crate) fn lex_at(src: &str, start_line: u32, start_col: u32) -> Result<Vec<Token>> {
    let normalized = normalize_unicode_math(src);
    let mut lx = Lexer::new(&normalized);
    lx.line = start_line;
    lx.col = start_col;
    lx.leading = false;
    lx.run()
}

#[derive(Clone, Debug)]
struct PrimLexState {
    prim_col: u32,
    seen_colon: bool,
    in_body: bool,
    paren_depth: usize,
    bracket_depth: usize,
}

struct Lexer {
    cs: Vec<char>,
    i: usize,
    line: u32,
    col: u32,
    /// True while only spaces have been seen on the current line.
    leading: bool,
    /// The innermost `prim` declaration being scanned: tracks `:` and body
    /// entry (indented line or explicit `{`) without `where`. Inline fragments
    /// capture raw only inside a prim body block.
    prim: Option<PrimLexState>,
    /// The last scanned word (`llvm`, `unsafe`, ...), so a `family { fragment }`
    /// body opener or `unsafe prim` column anchor can be recognized.
    last_word: Option<String>,
    last_word_line: u32,
    last_word_col: u32,
    /// True iff the immediately preceding emitted token was `VarId` or `ConId`
    /// (prevents `1/n` or `(a + b)/c` from lexing `/` as `QualSlash`).
    last_was_ident: bool,
    /// True immediately after emitting `Tok::QualSlash`, so trailing keyword
    /// path segments like `cinch/type` or `crypto/tls/spec` lex as `VarId`.
    after_qual_slash: bool,
    /// When one or more Ruby squiggly heredocs (`<<~DELIM`) were opened on the
    /// current line, holds the scanner position `(i, line, col, leading)` right
    /// after the last heredoc's closing delimiter line so `skip_blank` jumps
    /// over the already-consumed body lines at the end of the opening line.
    heredoc_resume: Option<(usize, u32, u32, bool)>,
}

impl Lexer {
    fn new(src: &str) -> Self {
        Lexer {
            cs: src.chars().collect(),
            i: 0,
            line: 1,
            col: 1,
            leading: true,
            prim: None,
            last_word: None,
            last_word_line: 0,
            last_word_col: 0,
            last_was_ident: false,
            after_qual_slash: false,
            heredoc_resume: None,
        }
    }

    fn prev_char(&self) -> Option<char> {
        self.cs.get(self.i.wrapping_sub(1)).copied()
    }

    fn prev_tight(&self) -> bool {
        self.prev_char()
            .map(|c| is_ident_char(c) || is_expr_end_char(c))
            .unwrap_or(false)
    }

    fn looks_like_paren_op(&self, lparen_offset: usize) -> bool {
        if self.peek_at(lparen_offset) != Some('(') {
            return false;
        }
        let mut k = lparen_offset + 1;
        let mut len = 0usize;
        while let Some(c) = self.peek_at(k) {
            if c == ')' {
                return len > 0;
            }
            if is_symbol_char(c) || c == '$' {
                len += 1;
                k += 1;
            } else {
                return false;
            }
        }
        false
    }

    /// True if `self.peek_at(slash_offset)` is `'/'` followed tightly by a
    /// path segment start (`a-z`, `A-Z`, `_`, or `(op)`).
    fn is_qual_slash_rhs_at(&self, slash_offset: usize) -> bool {
        match self.peek_at(slash_offset + 1) {
            Some(c) if c.is_ascii_alphabetic() || c == '_' => true,
            Some('(') => self.looks_like_paren_op(slash_offset + 1),
            _ => false,
        }
    }

    fn span(&self) -> Span {
        Span::new(self.line, self.col)
    }

    fn peek(&self) -> Option<char> {
        self.cs.get(self.i).copied()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.cs.get(self.i + n).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.cs.get(self.i).copied()?;
        self.i += 1;
        match c {
            '\n' => {
                self.line += 1;
                self.col = 1;
                self.leading = true;
            }
            '\r' => {
                if self.peek() != Some('\n') {
                    self.line += 1;
                    self.col = 1;
                    self.leading = true;
                }
            }
            _ => {
                self.col += 1;
                if !c.is_whitespace() {
                    self.leading = false;
                }
            }
        }
        Some(c)
    }

    #[crate::grows_stack]
    fn run(mut self) -> Result<Vec<Token>> {
        let mut out = Vec::new();
        loop {
            let before_blank = self.i;
            self.skip_blank()?;
            let tight_to_prev = self.i == before_blank;
            let span = self.span();
            let at_line_start = self.leading;
            let Some(c) = self.peek() else {
                out.push(Token { tok: Tok::Eof, span, virtual_: false });
                return Ok(out);
            };
            if tight_to_prev && self.last_was_ident {
                if c == '!' && crate::island::is_island_bang_at(&self.cs, self.i) {
                    self.bump(); // consume `!`
                    let (open, isl, close) = crate::island::scan_raw_island(
                        &self.cs,
                        &mut self.i,
                        &mut self.line,
                        &mut self.col,
                        &mut self.leading,
                    )?;
                    out.push(Token { tok: Tok::Bang, span, virtual_: false });
                    out.push(Token { tok: Tok::LBrace, span: open, virtual_: false });
                    out.push(Token { tok: Tok::Island(isl), span: open, virtual_: false });
                    out.push(Token { tok: Tok::RBrace, span: close, virtual_: false });
                    self.last_word = None;
                    self.last_was_ident = false;
                    self.after_qual_slash = false;
                    continue;
                }
                if c == '`' {
                    let (open, isl, close) = crate::island::scan_raw_island(
                        &self.cs,
                        &mut self.i,
                        &mut self.line,
                        &mut self.col,
                        &mut self.leading,
                    )?;
                    out.push(Token { tok: Tok::Bang, span, virtual_: false });
                    out.push(Token { tok: Tok::LBrace, span: open, virtual_: false });
                    out.push(Token { tok: Tok::Island(isl), span: open, virtual_: false });
                    out.push(Token { tok: Tok::RBrace, span: close, virtual_: false });
                    self.last_word = None;
                    self.last_was_ident = false;
                    self.after_qual_slash = false;
                    continue;
                }
            }
            // A `prim` body's inline fragment: a registered target-IR
            // family name's `{` opens a raw capture (primitive
            // operations and inline target IR specification section 2;
            // the attribute chapter's `#[...]` raw arguments show the
            // pattern for foreign token content).
            if c == '{' && self.at_prim_fragment() {
                let (open, text, close) = self.lex_fragment(span)?;
                out.push(Token { tok: Tok::LBrace, span: open, virtual_: false });
                out.push(Token { tok: Tok::Fragment(text), span: open, virtual_: false });
                out.push(Token { tok: Tok::RBrace, span: close, virtual_: false });
                self.last_word = None;
                continue;
            }
            // `$(` is the splice opener, but the layout pass must see `(`
            // as its own delimiter (it shields layout and balances `)`):
            // emit `Dollar` + `LParen` sharing one span, and the parser
            // reconstitutes a splice from an adjacent pair (surface
            // grammar: `$(` is reserved punctuation, so the pair is only
            // one token when written together).
            if c == '$' && self.peek_at(1) == Some('(') {
                self.bump();
                self.bump();
                self.note(&Tok::Dollar, span, at_line_start);
                out.push(Token { tok: Tok::Dollar, span, virtual_: false });
                out.push(Token { tok: Tok::LParen, span, virtual_: false });
                continue;
            }
            let tok = self.scan_token(c, span)?;
            if tok == Tok::Letrec {
                // `letrec` is the `let` keyword with a recursion marker
                // (`$(` precedent: two tokens sharing one span). The pair
                // keeps `let`'s layout block opening at the first binding.
                self.note(&tok, span, at_line_start);
                out.push(Token { tok: Tok::Letrec, span, virtual_: false });
                out.push(Token { tok: Tok::Let, span, virtual_: false });
                continue;
            }
            self.note(&tok, span, at_line_start);
            out.push(Token { tok, span, virtual_: false });
        }
    }

    /// Track the `prim` declaration context (for raw fragment capture),
    /// the last word (for `family { fragment }` and `unsafe prim`), and
    /// `last_was_ident` / `after_qual_slash` for `/` qualification.
    fn note(&mut self, tok: &Tok, span: Span, at_line_start: bool) {
        let prev_is_ir_family = matches!(
            self.last_word.as_deref(),
            Some("llvm" | "wasm" | "asm" | "clr" | "jvm")
        );
        let unsafe_col = if self.last_word.as_deref() == Some("unsafe")
            && self.last_word_line == span.line()
        {
            Some(self.last_word_col)
        } else {
            None
        };
        match tok {
            Tok::VarId(w) | Tok::ConId(w) => {
                self.last_word = Some(w.clone());
                self.last_word_line = span.line();
                self.last_word_col = span.col();
                self.last_was_ident = true;
            }
            _ => {
                self.last_word = None;
                self.last_was_ident = false;
            }
        }
        self.after_qual_slash = matches!(tok, Tok::QualSlash);

        if matches!(tok, Tok::Prim) {
            let prim_col = unsafe_col.unwrap_or_else(|| span.col());
            self.prim = Some(PrimLexState {
                prim_col,
                seen_colon: false,
                in_body: false,
                paren_depth: 0,
                bracket_depth: 0,
            });
            return;
        }
        if let Some(st) = &mut self.prim {
            // The body block ends at the next token on the `prim`
            // keyword's own (or an outer) indentation level.
            if at_line_start && span.col() <= st.prim_col {
                self.prim = None;
                return;
            }
            match tok {
                Tok::LParen => st.paren_depth += 1,
                Tok::RParen => st.paren_depth = st.paren_depth.saturating_sub(1),
                Tok::LBracket => st.bracket_depth += 1,
                Tok::RBracket => st.bracket_depth = st.bracket_depth.saturating_sub(1),
                _ => {}
            }
            if !st.seen_colon {
                if matches!(tok, Tok::Colon) && st.paren_depth == 0 && st.bracket_depth == 0 {
                    st.seen_colon = true;
                }
            } else if !st.in_body {
                if (at_line_start && span.col() > st.prim_col)
                    || (matches!(tok, Tok::LBrace)
                        && !prev_is_ir_family
                        && st.paren_depth == 0
                        && st.bracket_depth == 0)
                {
                    st.in_body = true;
                }
            }
        }
    }

    /// A `prim` body's fragment opens here: a registered target-IR
    /// family name followed by `{` inside the body block.
    fn at_prim_fragment(&self) -> bool {
        let Some(st) = &self.prim else { return false };
        st.in_body
            && matches!(
                self.last_word.as_deref(),
                Some("llvm" | "wasm" | "asm" | "clr" | "jvm")
            )
    }

    /// Capture a `prim` body's fragment verbatim: the balanced `{
    /// ... }` region after the family name, nesting counted and
    /// `"..."` string literals skipped (a brace inside a string does
    /// not count). Returns the open brace's span, the inner text and
    /// the close brace's span.
    fn lex_fragment(&mut self, open: Span) -> Result<(Span, String, Span)> {
        self.bump(); // the opening brace
        let text_start = self.i;
        let mut depth = 1usize;
        let mut in_str = false;
        loop {
            match self.peek() {
                None => return Err(Error::at(open, "unterminated `prim` body fragment")),
                Some('"') if in_str => {
                    in_str = false;
                    self.bump();
                }
                Some('\\') if in_str => {
                    self.bump();
                    self.bump();
                }
                Some('"') => {
                    in_str = true;
                    self.bump();
                }
                Some('{') if !in_str => {
                    depth += 1;
                    self.bump();
                }
                Some('}') if !in_str => {
                    let close = self.span();
                    self.bump();
                    depth -= 1;
                    if depth == 0 {
                        let text: String = self.cs[text_start..self.i - 1].iter().collect();
                        return Ok((open, text, close));
                    }
                }
                Some(_) => {
                    self.bump();
                }
            }
        }
    }

    fn skip_blank(&mut self) -> Result<()> {
        loop {
            match self.peek() {
                Some(' ') => {
                    self.bump();
                }
                Some('\t') if self.leading => {
                    return Err(Error::at(self.span(), "tabs are rejected in indentation"));
                }
                Some('\t') => {
                    self.bump();
                }
                Some('\n') | Some('\r') => {
                    if let Some((hi, hline, hcol, hleading)) = self.heredoc_resume.take() {
                        self.i = hi;
                        self.line = hline;
                        self.col = hcol;
                        self.leading = hleading;
                    } else {
                        self.bump();
                    }
                }
                Some('-') if self.peek_at(1) == Some('-') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' || c == '\r' {
                            break;
                        }
                        self.bump();
                    }
                }
                Some('{') if self.peek_at(1) == Some('-') => {
                    self.bump();
                    self.bump();
                    let mut depth = 1usize;
                    loop {
                        match (self.peek(), self.peek_at(1)) {
                            (Some('-'), Some('}')) => {
                                self.bump();
                                self.bump();
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            (Some('{'), Some('-')) => {
                                self.bump();
                                self.bump();
                                depth += 1;
                            }
                            (Some(_), _) => {
                                self.bump();
                            }
                            (None, _) => {
                                return Err(Error::at(self.span(), "unterminated block comment"));
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    #[crate::grows_stack]
    fn scan_token(&mut self, c: char, span: Span) -> Result<Tok> {
        match c {
            '.' if self.peek_at(1) == Some('.') => {
                self.bump();
                self.bump();
                Ok(Tok::DotDot)
            }
            '.' => {
                let tight_left = self.prev_tight();
                let next = self.peek_at(1);
                let is_proj_splice = next == Some('$') && self.peek_at(2) == Some('(');
                self.bump();
                if !tight_left {
                    Ok(Tok::OpticDot)
                } else if is_proj_splice
                    || next
                        .map(|n| n.is_ascii_alphabetic() || n == '_' || n == '[')
                        .unwrap_or(false)
                {
                    Ok(Tok::ProjDot)
                } else {
                    Ok(Tok::Dot)
                }
            }
            ':' if !self.peek_at(1).map(is_symbol_char).unwrap_or(false) => {
                let tight_left = self.prev_tight();
                self.bump();
                if tight_left {
                    Ok(Tok::Colon)
                } else {
                    Ok(Tok::Op(":".into()))
                }
            }
            '/' if self.last_was_ident
                && self.prev_char().map(is_ident_char).unwrap_or(false)
                && self.is_qual_slash_rhs_at(0) =>
            {
                self.bump();
                Ok(Tok::QualSlash)
            }
            '(' | ')' | ']' | '{' | '}' | ',' | ';' => {
                self.bump();
                Ok(match c {
                    '(' => Tok::LParen,
                    ')' => Tok::RParen,
                    ']' => Tok::RBracket,
                    '{' => Tok::LBrace,
                    '}' => Tok::RBrace,
                    ',' => Tok::Comma,
                    ';' => Tok::Semicolon,
                    _ => unreachable!(),
                })
            }
            '[' => {
                if self.peek_at(1) == Some('|') {
                    self.bump();
                    self.bump();
                    Ok(Tok::LQuote)
                } else {
                    self.bump();
                    Ok(Tok::LBracket)
                }
            }
            '|' => {
                if self.peek_at(1) == Some(']') {
                    self.bump();
                    self.bump();
                    Ok(Tok::RQuote)
                } else {
                    Ok(self.lex_symbol())
                }
            }
            '#' if self.peek_at(1) == Some('[') => self.lex_attr(span, false),
            '#' if self.peek_at(1) == Some('!') && self.peek_at(2) == Some('[') => {
                self.lex_attr(span, true)
            }
            '%' => match self.lex_multiplicity() {
                Some(t) => Ok(t),
                None => Ok(self.lex_symbol()),
            },
            '$' => {
                self.bump();
                Ok(Tok::Dollar)
            }
            '\\' => {
                self.bump();
                Ok(Tok::Backslash)
            }
            '<' if self.peek_at(1) == Some('<') && self.peek_at(2) == Some('~') => {
                self.lex_heredoc_or_symbol(span)
            }
            '-' => self.lex_minus(),
            '"' => self.lex_string(),
            '\'' => self.lex_tick(span),
            c if c.is_ascii_digit() => self.lex_number(span),
            c if c.is_ascii_alphabetic() || c == '_' => Ok(self.lex_word()),
            c if is_symbol_char(c) => Ok(self.lex_symbol()),
            _ => Err(Error::at(span, format!("unexpected character {c:?}"))),
        }
    }

    /// `%0`, `%1`, `%aff`, `%many` are reserved multiplicities; any other
    /// symbol run starting with `%` is an ordinary operator.
    fn lex_multiplicity(&mut self) -> Option<Tok> {
        fn boundary(c: Option<char>) -> bool {
            !c.map(|c| c.is_ascii_alphanumeric() || c == '_' || c == '\'')
                .unwrap_or(false)
        }
        match self.peek_at(1) {
            Some('0') if boundary(self.peek_at(2)) => {
                self.bump();
                self.bump();
                Some(Tok::MultZero)
            }
            Some('1') if boundary(self.peek_at(2)) => {
                self.bump();
                self.bump();
                Some(Tok::MultOne)
            }
            Some('a')
                if self.peek_at(2) == Some('f')
                    && self.peek_at(3) == Some('f')
                    && boundary(self.peek_at(4)) =>
            {
                for _ in 0..4 {
                    self.bump();
                }
                Some(Tok::MultAff)
            }
            Some('m')
                if self.peek_at(2) == Some('a')
                    && self.peek_at(3) == Some('n')
                    && self.peek_at(4) == Some('y')
                    && boundary(self.peek_at(5)) =>
            {
                for _ in 0..5 {
                    self.bump();
                }
                Some(Tok::MultMany)
            }
            _ => None,
        }
    }

    /// `#[name]`, `#[name(args)]`, `#[name = literal]`, or `#[name expr]`
    /// (and `#![...]`): one outer or inner attribute token. The name may carry
    /// `.` or `/` module qualifiers; the argument text is captured raw for
    /// per-family or typed-attribute validation.
    fn lex_attr(&mut self, span: Span, is_inner: bool) -> Result<Tok> {
        self.bump(); // `#`
        if is_inner {
            self.bump(); // `!`
        }
        self.bump(); // `[`
        let mut name = String::new();
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric()
                || c == '_'
                || c == '\''
                || c == '.'
                || c == '-'
                || c == '/'
            {
                name.push(c);
                self.bump();
            } else {
                break;
            }
        }
        if name.is_empty()
            || name.starts_with('.')
            || name.ends_with('.')
            || name.starts_with('-')
            || name.ends_with('-')
            || name.starts_with('/')
            || name.ends_with('/')
        {
            return Err(Error::at(span, "an attribute needs a name"));
        }
        let mut args = None;
        match self.peek() {
            Some('(') => {
                self.bump();
                let mut text = String::new();
                let mut depth = 1usize;
                loop {
                    match self.peek() {
                        Some('"') => self.capture_attribute_string(&mut text, span)?,
                        Some('(') => {
                            depth += 1;
                            text.push('(');
                            self.bump();
                        }
                        Some(')') => {
                            depth -= 1;
                            self.bump();
                            if depth == 0 {
                                break;
                            }
                            text.push(')');
                        }
                        Some(c) => {
                            text.push(c);
                            self.bump();
                        }
                        None => return Err(Error::at(span, "unterminated attribute arguments")),
                    }
                }
                args = Some(text);
            }
            Some('=') => {
                self.bump();
                let mut text = "=".to_string();
                // A close bracket in a string belongs to the literal.
                while let Some(c) = self.peek() {
                    match c {
                        ']' => break,
                        '"' => self.capture_attribute_string(&mut text, span)?,
                        _ => {
                            text.push(c);
                            self.bump();
                        }
                    }
                }
                args = Some(text.trim().to_string());
            }
            Some(' ' | '\t') => {
                // Space-applied expression argument: `#[name Expr]` / `#![name Expr]`.
                // Skip leading spaces/tabs; reject `=`, `]`, or EOF after whitespace
                // (preserving `#[weight = 2000]` as `"unterminated attribute"`).
                while matches!(self.peek(), Some(' ' | '\t')) {
                    self.bump();
                }
                match self.peek() {
                    Some('=' | ']') | None => {
                        return Err(Error::at(span, "unterminated attribute"));
                    }
                    _ => {}
                }
                let mut text = String::new();
                let mut delims: Vec<char> = Vec::new();
                loop {
                    match self.peek() {
                        Some('"') => self.capture_attribute_string(&mut text, span)?,
                        Some('(') => {
                            delims.push(')');
                            text.push('(');
                            self.bump();
                        }
                        Some('[') => {
                            delims.push(']');
                            text.push('[');
                            self.bump();
                        }
                        Some('{') => {
                            delims.push('}');
                            text.push('{');
                            self.bump();
                        }
                        Some(close @ (')' | '}')) => {
                            if delims.pop() != Some(close) {
                                return Err(Error::at(span, "unterminated attribute"));
                            }
                            text.push(close);
                            self.bump();
                        }
                        Some(']') => {
                            if delims.is_empty() {
                                break;
                            }
                            if delims.pop() != Some(']') {
                                return Err(Error::at(span, "unterminated attribute"));
                            }
                            text.push(']');
                            self.bump();
                        }
                        Some(c) => {
                            text.push(c);
                            self.bump();
                        }
                        None => return Err(Error::at(span, "unterminated attribute")),
                    }
                }
                let trimmed = text.trim_end_matches(|c: char| matches!(c, ' ' | '\t' | '\r' | '\n'));
                if trimmed.is_empty() {
                    return Err(Error::at(span, "unterminated attribute"));
                }
                args = Some(trimmed.to_string());
            }
            _ => {}
        }
        if self.peek() != Some(']') {
            return Err(Error::at(span, "unterminated attribute"));
        }
        self.bump();
        if is_inner {
            Ok(Tok::InnerAttr { name, args })
        } else {
            Ok(Tok::Attr { name, args })
        }
    }

    /// Capture one raw string from its opening quote through its closing quote.
    /// Delimiters inside this token belong to the string, including escaped quotes.
    /// Compare the token boundary rules in https://doc.rust-lang.org/reference/tokens.html#string-literals.
    fn capture_attribute_string(&mut self, text: &mut String, span: Span) -> Result<()> {
        self.bump();
        text.push('"');
        while let Some(c) = self.bump() {
            text.push(c);
            match c {
                '"' => return Ok(()),
                '\\' => {
                    if let Some(escaped) = self.bump() {
                        text.push(escaped);
                    }
                }
                _ => {}
            }
        }
        Err(Error::at(span, "unterminated attribute arguments"))
    }

    /// `-` tight only to what follows (space before, digits after) is the
    /// sign of a negative literal: `f -42`, `x = -3`, `(-42)` are atoms
    /// with no `negate` needed. Any other `-` is the operator, and
    /// identifier glue is decided inside `lex_word`
    /// (surface grammar local amendments section 8).
    #[crate::grows_stack]
    fn lex_minus(&mut self) -> Result<Tok> {
        let span = self.span();
        if self.at_sign_minus() {
            self.bump();
            return Ok(match self.lex_number(span)? {
                Tok::Int(v) => Tok::Int(format!("-{v}")),
                Tok::FloatLit(v) => Tok::FloatLit(format!("-{v}")),
                other => other,
            });
        }
        Ok(self.lex_symbol())
    }

    /// Is the `-` at the cursor the sign of a negative literal? It must be
    /// tight to following digits and tight to nothing that could end an
    /// expression before it.
    fn at_sign_minus(&self) -> bool {
        if !self.peek_at(1).map(|c| c.is_ascii_digit()).unwrap_or(false) {
            return false;
        }
        match self.cs.get(self.i.wrapping_sub(1)) {
            None => true,
            Some(c) if is_ident_char(*c) || is_expr_end_char(*c) => false,
            Some(_) => true,
        }
    }

    #[crate::grows_stack]
    fn lex_symbol(&mut self) -> Tok {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            // `$` continues an operator run (`<$>` is the Functor
            // operator, design/base-library.md) but never starts one: a
            // leading `$` is reserved application, and `$(` opens a
            // splice.
            if is_symbol_char(c)
                || (c == '$' && !s.is_empty() && self.peek_at(1) != Some('('))
            {
                // A negative-literal sign never joins a symbol run:
                // `=-3` is `=` applied to the atom `-3`.
                if c == '-' && self.at_sign_minus() {
                    break;
                }
                s.push(c);
                self.bump();
            } else {
                break;
            }
        }
        match s.as_str() {
            "->" => Tok::Arrow,
            "<-" => Tok::LArrow,
            "<-?" => Tok::LArrowOpt,
            "=>" => Tok::Darrow,
            "!" => Tok::Bang,
            "@" => Tok::At,
            "=" => Tok::Equals,
            "|" => Tok::Pipe,
            "~" => Tok::Tilde,
            _ => Tok::Op(s),
        }
    }

    fn lex_word(&mut self) -> Tok {
        let w = self.scan_ident();
        let followed_by_qual_slash =
            self.peek() == Some('/') && self.is_qual_slash_rhs_at(0);
        // A keyword written tight inside parentheses, `(in)` or `(meta)`, is
        // a name, as an operator in parentheses is: it declares or exports
        // a member that use sites reach qualified (`decl/in`).
        let start = self.i - w.chars().count();
        let escaped = start > 0 && self.cs[start - 1] == '(' && self.peek() == Some(')');
        if !self.after_qual_slash && !followed_by_qual_slash && !escaped {
            if let Some(kw) = keyword(&w) {
                return kw;
            }
        }
        let first = w.chars().next().unwrap();
        if first.is_ascii_uppercase() {
            Tok::ConId(w)
        } else {
            Tok::VarId(w)
        }
    }

    /// Advance a detached cursor `(i, line, col, leading)` by one character,
    /// mirroring `Lexer::bump`.
    fn advance_cursor(&self, cur: &mut (usize, u32, u32, bool)) -> Option<char> {
        let c = self.cs.get(cur.0).copied()?;
        cur.0 += 1;
        match c {
            '\n' => {
                cur.1 += 1;
                cur.2 = 1;
                cur.3 = true;
            }
            '\r' => {
                if self.cs.get(cur.0).copied() != Some('\n') {
                    cur.1 += 1;
                    cur.2 = 1;
                    cur.3 = true;
                }
            }
            _ => {
                cur.2 += 1;
                if !c.is_whitespace() {
                    cur.3 = false;
                }
            }
        }
        Some(c)
    }

    /// Ruby squiggly heredoc (`<<~DELIM` or raw `<<~'DELIM'`). Falls back to
    /// `lex_symbol` when `<<~` is not immediately followed by a valid delimiter.
    fn lex_heredoc_or_symbol(&mut self, span: Span) -> Result<Tok> {
        // Check for malformed `<<~'DELIM` (unclosed single quote on delimiter).
        if self.peek_at(3) == Some('\'')
            && self
                .peek_at(4)
                .map(|c| c.is_ascii_alphabetic() || c == '_')
                .unwrap_or(false)
        {
            let mut k = 4usize;
            while let Some(c) = self.peek_at(k) {
                if c.is_ascii_alphanumeric() || c == '_' {
                    k += 1;
                } else {
                    break;
                }
            }
            if self.peek_at(k) != Some('\'') {
                return Err(Error::at(span, "unterminated heredoc delimiter"));
            }
        }
        let Some((delim, raw, consumed)) = parse_heredoc_opener_at(&self.cs, self.i) else {
            return Ok(self.lex_symbol());
        };
        for _ in 0..consumed {
            self.bump();
        }
        // Locate the start of this heredoc's body: immediately after the
        // previous heredoc's closing line if one was already opened on this
        // line, or immediately after the newline ending the current line.
        let mut cur = match self.heredoc_resume {
            Some(pos) => pos,
            None => {
                let mut pos = (self.i, self.line, self.col, self.leading);
                let mut found_nl = false;
                while let Some(c) = self.advance_cursor(&mut pos) {
                    if c == '\n' {
                        found_nl = true;
                        break;
                    }
                    if c == '\r' {
                        if self.cs.get(pos.0).copied() == Some('\n') {
                            self.advance_cursor(&mut pos);
                        }
                        found_nl = true;
                        break;
                    }
                }
                if !found_nl {
                    return Err(Error::at(span, "unterminated heredoc literal"));
                }
                pos
            }
        };
        let mut lines: Vec<String> = Vec::new();
        loop {
            if cur.0 >= self.cs.len() {
                return Err(Error::at(span, "unterminated heredoc literal"));
            }
            let mut line = String::new();
            while let Some(c) = self.advance_cursor(&mut cur) {
                if c == '\n' {
                    break;
                }
                if c == '\r' {
                    if self.cs.get(cur.0).copied() == Some('\n') {
                        self.advance_cursor(&mut cur);
                    }
                    break;
                }
                line.push(c);
            }
            let trimmed_leading = line.trim_start_matches(|c| c == ' ' || c == '\t');
            if trimmed_leading == delim {
                self.heredoc_resume = Some((cur.0, cur.1, cur.2, true));
                let dedented = dedent_lines(&lines, true);
                let value = if raw {
                    dedented
                } else {
                    unescape_string(&dedented, span)?
                };
                return Ok(Tok::StrLit(value));
            }
            lines.push(line);
        }
    }

    fn scan_radix_int(
        &mut self,
        span: Span,
        radix: u32,
        name: &str,
        is_digit: fn(char) -> bool,
    ) -> Result<Tok> {
        self.bump(); // '0'
        self.bump(); // 'x'/'b'/'o'
        let mut digits = String::new();
        let mut prev_underscore = false;
        while let Some(c) = self.peek() {
            if is_digit(c) {
                digits.push(c);
                prev_underscore = false;
                self.bump();
            } else if c == '_' {
                if digits.is_empty() || prev_underscore {
                    return Err(Error::at(span, format!("invalid underscore in {name} literal")));
                }
                prev_underscore = true;
                self.bump();
            } else {
                break;
            }
        }
        if prev_underscore {
            return Err(Error::at(span, format!("invalid underscore in {name} literal")));
        }
        if digits.is_empty() {
            return Err(Error::at(span, format!("malformed {name} literal")));
        }
        if self.peek().map(|c| c.is_ascii_alphanumeric()).unwrap_or(false) {
            return Err(Error::at(span, format!("malformed {name} literal")));
        }
        let mut dec = String::from("0");
        for c in digits.chars() {
            let d = c.to_digit(radix).unwrap();
            dec_mul_add(&mut dec, radix, d);
        }
        Ok(Tok::Int(canon_dec(&dec)))
    }

    fn scan_dec_part(&mut self, span: Span, out: &mut String, name: &str) -> Result<()> {
        let mut any = false;
        let mut prev_underscore = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                out.push(c);
                any = true;
                prev_underscore = false;
                self.bump();
            } else if c == '_' {
                if !any || prev_underscore {
                    return Err(Error::at(span, format!("invalid underscore in {name} literal")));
                }
                prev_underscore = true;
                self.bump();
            } else {
                break;
            }
        }
        if prev_underscore {
            return Err(Error::at(span, format!("invalid underscore in {name} literal")));
        }
        Ok(())
    }

    fn lex_number(&mut self, span: Span) -> Result<Tok> {
        if self.peek() == Some('0') {
            match self.peek_at(1) {
                Some('x') | Some('X') => {
                    return self.scan_radix_int(span, 16, "hexadecimal", |c| c.is_ascii_hexdigit());
                }
                Some('b') | Some('B') => {
                    return self.scan_radix_int(span, 2, "binary", |c| c == '0' || c == '1');
                }
                Some('o') | Some('O') => {
                    return self.scan_radix_int(span, 8, "octal", |c| ('0'..='7').contains(&c));
                }
                _ => {}
            }
        }
        let mut raw = String::new();
        self.scan_dec_part(span, &mut raw, "numeric")?;
        // Reject `1._5` (underscore directly after decimal point before digits).
        if self.peek() == Some('.')
            && self.peek_at(1) == Some('_')
            && self.peek_at(2).map(|c| c.is_ascii_digit()).unwrap_or(false)
        {
            return Err(Error::at(span, "invalid underscore in float literal"));
        }
        // A float has `.` followed by a digit (`. ` otherwise starts
        // qualification or projection) OR an exponent `e`/`E` followed by an
        // optional sign and at least one digit (`1e-4`, `1e50`).
        let has_frac = self.peek() == Some('.')
            && self.peek_at(1).map(|c| c.is_ascii_digit()).unwrap_or(false);
        let has_exp = if !has_frac {
            // Reject `1e_5`, `1e+_5`, `1e-_5`.
            if matches!(self.peek(), Some('e') | Some('E')) {
                let bad_exp_us = match self.peek_at(1) {
                    Some('_') => self.peek_at(2).map(|c| c.is_ascii_digit()).unwrap_or(false),
                    Some('+') | Some('-') => {
                        self.peek_at(2) == Some('_')
                            && self.peek_at(3).map(|c| c.is_ascii_digit()).unwrap_or(false)
                    }
                    _ => false,
                };
                if bad_exp_us {
                    return Err(Error::at(span, "invalid underscore in float literal"));
                }
            }
            matches!(self.peek(), Some('e') | Some('E'))
                && match self.peek_at(1) {
                    Some(c) if c.is_ascii_digit() => true,
                    Some('+') | Some('-') => {
                        self.peek_at(2).map(|c| c.is_ascii_digit()).unwrap_or(false)
                    }
                    _ => false,
                }
        } else {
            false
        };
        if has_frac || has_exp {
            if has_frac {
                raw.push(self.bump().unwrap());
                self.scan_dec_part(span, &mut raw, "float")?;
            }
            if matches!(self.peek(), Some('e') | Some('E')) {
                let bad_exp_us = match self.peek_at(1) {
                    Some('_') => self.peek_at(2).map(|c| c.is_ascii_digit()).unwrap_or(false),
                    Some('+') | Some('-') => {
                        self.peek_at(2) == Some('_')
                            && self.peek_at(3).map(|c| c.is_ascii_digit()).unwrap_or(false)
                    }
                    _ => false,
                };
                if bad_exp_us {
                    return Err(Error::at(span, "invalid underscore in float literal"));
                }
                let valid_exp = match self.peek_at(1) {
                    Some(c) if c.is_ascii_digit() => true,
                    Some('+') | Some('-') => {
                        self.peek_at(2).map(|c| c.is_ascii_digit()).unwrap_or(false)
                    }
                    _ => false,
                };
                if valid_exp {
                    raw.push(self.bump().unwrap());
                    if matches!(self.peek(), Some('+') | Some('-')) {
                        raw.push(self.bump().unwrap());
                    }
                    self.scan_dec_part(span, &mut raw, "float")?;
                }
            }
            return Ok(Tok::FloatLit(raw));
        }
        Ok(Tok::Int(canon_dec(&raw)))
    }

    fn lex_string(&mut self) -> Result<Tok> {
        let span = self.span();
        self.bump(); // opening quote
        if self.peek() == Some('"') && self.peek_at(1) == Some('"') {
            self.bump();
            self.bump();
            let mut raw = String::new();
            loop {
                match self.peek() {
                    None => {
                        return Err(Error::at(span, "unterminated triple-quoted string literal"));
                    }
                    Some('"') if self.peek_at(1) == Some('"') && self.peek_at(2) == Some('"') => {
                        self.bump();
                        self.bump();
                        self.bump();
                        break;
                    }
                    Some('\\') => {
                        raw.push(self.bump().unwrap());
                        if let Some(next) = self.bump() {
                            if next == '\r' && self.peek() == Some('\n') {
                                self.bump();
                                raw.push('\n');
                            } else if next == '\r' {
                                raw.push('\n');
                            } else {
                                raw.push(next);
                            }
                        }
                    }
                    Some('\r') => {
                        self.bump();
                        if self.peek() == Some('\n') {
                            self.bump();
                        }
                        raw.push('\n');
                    }
                    Some(c) => {
                        self.bump();
                        raw.push(c);
                    }
                }
            }
            let dedented = if raw.contains('\n') {
                let mut lines: Vec<String> = raw.split('\n').map(|s| s.to_string()).collect();
                if lines
                    .first()
                    .is_some_and(|l| l.chars().all(|c| c == ' ' || c == '\t'))
                {
                    lines.remove(0);
                }
                if lines
                    .last()
                    .is_some_and(|l| l.chars().all(|c| c == ' ' || c == '\t'))
                {
                    lines.pop();
                }
                dedent_lines(&lines, false)
            } else {
                raw
            };
            let decoded = unescape_string(&dedented, span)?;
            return Ok(Tok::StrLit(decoded));
        }
        let mut s = String::new();
        loop {
            match self.peek() {
                None | Some('\n') | Some('\r') => {
                    return Err(Error::at(span, "unterminated string literal"));
                }
                Some('"') => {
                    self.bump();
                    return Ok(Tok::StrLit(s));
                }
                Some('\\') => {
                    self.bump();
                    let c = self.lex_escape(span)?;
                    s.push(c);
                }
                Some(c) => {
                    self.bump();
                    s.push(c);
                }
            }
        }
    }

    /// The tick lexeme (surface grammar local amendments section 12):
    /// one spelling in three contexts. Char literal precedence is
    /// lexical and deterministic: tick, one character, tick means
    /// `Char`; `'name` is the symbol form (a `Symbol` literal in expression
    /// or pattern position, a value `Name` in a staging or macro name
    /// position); `''T` is the type `Name` form.
    fn lex_tick(&mut self, span: Span) -> Result<Tok> {
        // `'c'` (one character, or one escape, between ticks) is a
        // `Char` literal and wins. The probe backtracks into the name
        // forms when the closing tick is not there (`'a` followed by
        // anything else is a symbol).
        let save = (self.i, self.line, self.col, self.leading);
        self.bump(); // opening tick
        let c = match self.peek() {
            None | Some('\n') | Some('\r') => None,
            Some('\\') => {
                self.bump();
                // A backslash can only open a character literal's
                // escape, so a malformed escape is a character-literal
                // error, never a name.
                let c = self.lex_escape(span)?;
                if self.peek() == Some('\'') {
                    self.bump();
                    return Ok(Tok::CharLit(c.to_string()));
                }
                return Err(Error::at(span, "unterminated character literal"));
            }
            Some(c) => {
                self.bump();
                Some(c)
            }
        };
        if let Some(c) = c {
            if self.peek() == Some('\'') {
                self.bump();
                return Ok(Tok::CharLit(c.to_string()));
            }
        }
        // Not a character literal: restore and scan the name forms.
        self.i = save.0;
        self.line = save.1;
        self.col = save.2;
        self.leading = save.3;
        self.bump(); // opening tick
        let ticked = self.peek() == Some('\'');
        if ticked {
            self.bump();
        }
        if !self
            .peek()
            .map(|c| c.is_ascii_alphabetic() || c == '_')
            .unwrap_or(false)
        {
            return Err(Error::at(
                span,
                "a tick literal needs an identifier name: `'name` is a symbol (or `''T` a type name) and `'c'` a character",
            ));
        }
        let mut name = self.scan_ident();
        while self.peek() == Some('/')
            && self
                .peek_at(1)
                .map(|c| c.is_ascii_alphabetic() || c == '_')
                .unwrap_or(false)
        {
            self.bump();
            name.push('/');
            name.push_str(&self.scan_ident());
        }
        Ok(if ticked {
            Tok::TypeNameLit(name)
        } else {
            Tok::SymLit(name)
        })
    }

    /// The identifier spelling at the cursor (`lex_word`'s shape: ident
    /// characters with dash glue, including the sigils `!` and `?`), without
    /// the keyword lookup. The first character is taken by the caller, so a
    /// sigil can only continue a word, never start one.
    fn scan_ident(&mut self) -> String {
        let mut w = String::new();
        loop {
            match self.peek() {
                Some(c) if is_ident_char(c) => {
                    if !w.is_empty()
                        && is_macro_bang(c, self.peek_at(1))
                        && (self.peek_at(1) != Some('#')
                            || crate::island::is_island_bang_at(&self.cs, self.i))
                    {
                        break;
                    }
                    w.push(c);
                    self.bump();
                }
                Some('-')
                    if self
                        .peek_at(1)
                        .map(is_dash_glue_char)
                        .unwrap_or(false) =>
                {
                    w.push('-');
                    self.bump();
                }
                _ => break,
            }
        }
        w
    }

    fn lex_escape(&mut self, span: Span) -> Result<char> {
        let Some(c) = self.bump() else {
            return Err(Error::at(span, "unterminated escape sequence"));
        };
        Ok(match c {
            '\\' => '\\',
            '"' => '"',
            '\'' => '\'',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                if self.bump() != Some('{') {
                    return Err(Error::at(span, "expected `{` after \\u escape"));
                }
                let mut hex = String::new();
                loop {
                    match self.bump() {
                        Some('}') => break,
                        Some(h) if h.is_ascii_hexdigit() => hex.push(h),
                        _ => return Err(Error::at(span, "malformed \\u escape")),
                    }
                }
                let v = u32::from_str_radix(&hex, 16)
                    .map_err(|_| Error::at(span, "malformed \\u escape"))?;
                match char::from_u32(v) {
                    Some(c) => c,
                    None => return Err(Error::at(span, "\\u escape is not a Unicode scalar value")),
                }
            }
            _ => return Err(Error::at(span, "unknown escape sequence")),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Tok> {
        lex(src).unwrap().into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn assignment_attribute_preserves_quoted_delimiters() {
        assert_eq!(
            kinds(r#"#[tag="a\"b]c\\d" ] next"#),
            vec![
                Tok::Attr {
                    name: "tag".into(),
                    args: Some(r#"="a\"b]c\\d""#.into()),
                },
                Tok::VarId("next".into()),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn assignment_attribute_requires_an_unquoted_closing_bracket() {
        for src in [crate::cinch_corpus::source("src_lexer", "assignment_attribute_requires_an_unquoted_closing_bracket"), r#"#[tag="foo]""#, "#[timeout=100"] {
            let error = lex(src).unwrap_err();
            assert!(error.to_string().contains("unterminated attribute"), "{error}");
        }
    }

    #[test]
    fn slash_qualified_and_space_applied_attributes() {
        assert_eq!(
            kinds(r#"#[heap/no-alloc] #[heap-promote Deny] #![heap/heap-promote heap/Warn] #[route Get "/users"] #[foo (Bar 1)] #[foo Opts { x = 1 }] #[xs [1, 2]]"#),
            vec![
                Tok::Attr { name: "heap/no-alloc".into(), args: None },
                Tok::Attr { name: "heap-promote".into(), args: Some("Deny".into()) },
                Tok::InnerAttr { name: "heap/heap-promote".into(), args: Some("heap/Warn".into()) },
                Tok::Attr { name: "route".into(), args: Some(r#"Get "/users""#.into()) },
                Tok::Attr { name: "foo".into(), args: Some("(Bar 1)".into()) },
                Tok::Attr { name: "foo".into(), args: Some("Opts { x = 1 }".into()) },
                Tok::Attr { name: "xs".into(), args: Some("[1, 2]".into()) },
                Tok::Eof,
            ]
        );
        for bad in ["#[/foo]", "#[foo/]", "#[ name]"] {
            let error = lex(bad).unwrap_err();
            assert!(error.to_string().contains("an attribute needs a name"), "{bad}: {error}");
        }
        for bad in ["#[weight = 2000]", "#[foo ]", "#[foo (1]", "#[foo {1)]"] {
            let error = lex(bad).unwrap_err();
            assert!(error.to_string().contains("unterminated attribute"), "{bad}: {error}");
        }
    }

    #[test]
    fn identifiers_and_keywords() {
        assert_eq!(
            kinds("module foo meta fact where"),
            vec![
                Tok::Module,
                Tok::VarId("foo".into()),
                Tok::Meta,
                Tok::Fact,
                Tok::Where,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn sigils_continue_identifiers_but_never_start_one() {
        // `!` and `?` continue an identifier after its first character,
        // in any position and in any run (amendment section 8).
        assert_eq!(
            kinds("print! empty? read!? a!b x! y? Empty? _?_"),
            vec![
                Tok::VarId("print!".into()),
                Tok::VarId("empty?".into()),
                Tok::VarId("read!?".into()),
                Tok::VarId("a!b".into()),
                Tok::VarId("x!".into()),
                Tok::VarId("y?".into()),
                Tok::ConId("Empty?".into()),
                Tok::VarId("_?_".into()),
                Tok::Eof
            ]
        );
        // A sigil at the start of a token is still an operator run.
        assert_eq!(
            kinds("!x ?y != z"),
            vec![
                Tok::Bang,
                Tok::VarId("x".into()),
                Tok::Op("?".into()),
                Tok::VarId("y".into()),
                Tok::Op("!=".into()),
                Tok::VarId("z".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn sigil_identifiers_keep_the_operator_contract() {
        // `x!=y` is the name `x!` then `=` (the documented consequence:
        // an operator beginning with a sigil needs a space before it).
        assert_eq!(
            kinds("x!=y x != y"),
            vec![
                Tok::VarId("x!".into()),
                Tok::Equals,
                Tok::VarId("y".into()),
                Tok::VarId("x".into()),
                Tok::Op("!=".into()),
                Tok::VarId("y".into()),
                Tok::Eof
            ]
        );
        // `(!)` is a parenthesised operator, not a name.
        assert_eq!(
            kinds("(!) ? :"),
            vec![
                Tok::LParen,
                Tok::Bang,
                Tok::RParen,
                Tok::Op("?".into()),
                Tok::Op(":".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn sigil_identifiers_are_not_keywords() {
        // The keyword lookup compares whole spellings, so a sigil after
        // a keyword spelling leaves an ordinary identifier.
        assert_eq!(
            kinds("if? if"),
            vec![Tok::VarId("if?".into()), Tok::If, Tok::Eof]
        );
    }

    #[test]
    fn bang_before_a_token_tree_is_a_macro_invocation() {
        // `name!(...)`, `name![...]`, `name!{...}` are macro calls, so a
        // `!` tight before an opener ends the word; a `!` anywhere else
        // belongs to it.
        assert_eq!(
            kinds("f!(x) g![y] h!{z} f! x"),
            vec![
                Tok::VarId("f".into()),
                Tok::Bang,
                Tok::LParen,
                Tok::VarId("x".into()),
                Tok::RParen,
                Tok::VarId("g".into()),
                Tok::Bang,
                Tok::LBracket,
                Tok::VarId("y".into()),
                Tok::RBracket,
                Tok::VarId("h".into()),
                Tok::Bang,
                Tok::LBrace,
                Tok::Island(crate::island::IslandLexeme {
                    parts: vec![("z".into(), Span::new(1, 16))],
                    holes: vec![],
                }),
                Tok::RBrace,
                Tok::VarId("f!".into()),
                Tok::VarId("x".into()),
                Tok::Eof
            ]
        );
        // A name that ends in `!` invokes as a macro by spelling one
        // more bang: `f!!(x)`.
        assert_eq!(
            kinds("f!!(x)"),
            vec![
                Tok::VarId("f!".into()),
                Tok::Bang,
                Tok::LParen,
                Tok::VarId("x".into()),
                Tok::RParen,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn sigil_words_glue_dashes_and_end_the_minus_context() {
        // A sigil is a continuation character, so it glues across a dash
        // like a letter; a word ending in a sigil ends the word for the
        // minus contract, exactly like a letter would.
        assert_eq!(
            kinds("x!-y x!-1 x! -3"),
            vec![
                Tok::VarId("x!-y".into()),
                Tok::VarId("x!".into()),
                Tok::Op("-".into()),
                Tok::Int("1".into()),
                Tok::VarId("x!".into()),
                Tok::Int("-3".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn dashes_glue_identifiers_on_both_sides() {
        // A `-` tight on both sides between identifier characters is
        // glue; digits do not continue an identifier across a dash, so
        // `x-1` and `1-2` are subtraction (section 8).
        assert_eq!(
            kinds("int-digits-into x-y x-1 1-2 x_1-y X-y"),
            vec![
                Tok::VarId("int-digits-into".into()),
                Tok::VarId("x-y".into()),
                Tok::VarId("x".into()),
                Tok::Op("-".into()),
                Tok::Int("1".into()),
                Tok::Int("1".into()),
                Tok::Op("-".into()),
                Tok::Int("2".into()),
                Tok::VarId("x_1-y".into()),
                Tok::ConId("X-y".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn minus_signs_versus_operators() {
        // A `-` tight only to following digits signs a literal; anything
        // else is the binary minus (`f -42` applies, `f - 42` subtracts).
        assert_eq!(
            kinds("f -42 x = -3 (-42) x - 1 x-1 f ()-1"),
            vec![
                Tok::VarId("f".into()),
                Tok::Int("-42".into()),
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Int("-3".into()),
                Tok::LParen,
                Tok::Int("-42".into()),
                Tok::RParen,
                Tok::VarId("x".into()),
                Tok::Op("-".into()),
                Tok::Int("1".into()),
                Tok::VarId("x".into()),
                Tok::Op("-".into()),
                Tok::Int("1".into()),
                Tok::VarId("f".into()),
                Tok::LParen,
                Tok::RParen,
                Tok::Op("-".into()),
                Tok::Int("1".into()),
                Tok::Eof
            ]
        );
        // A signed literal never joins a symbol run.
        assert_eq!(
            kinds("=-3"),
            vec![Tok::Equals, Tok::Int("-3".into()), Tok::Eof]
        );
    }

    #[test]
    fn reserved_punctuation_longest_first() {
        assert_eq!(
            kinds(crate::cinch_corpus::source("src_lexer", "reserved_punctuation_longest_first")),
            vec![
                Tok::VarId("a".into()),
                Tok::Op("::".into()),
                Tok::VarId("b".into()),
                Tok::Arrow,
                Tok::VarId("c".into()),
                Tok::LArrow,
                Tok::VarId("d".into()),
                Tok::LArrowOpt,
                Tok::VarId("e".into()),
                Tok::Darrow,
                Tok::VarId("f".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn operators_versus_reserved() {
        // `==` is an operator; `=` is reserved. `|]` closes a quote.
        assert_eq!(
            kinds("x == y |] | || ! !="),
            vec![
                Tok::VarId("x".into()),
                Tok::Op("==".into()),
                Tok::VarId("y".into()),
                Tok::RQuote,
                Tok::Pipe,
                Tok::Op("||".into()),
                Tok::Bang,
                Tok::Op("!=".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn bare_tilde_is_reserved_but_runs_are_operators() {
        // `~` is reserved punctuation for memo bindings (spec: lazy
        // computation and reclamation); symbol runs keep their operator
        // identity, like `=` versus `==`.
        assert_eq!(
            kinds("~ ~x ~> <~> ~~~"),
            vec![
                Tok::Tilde,
                Tok::Tilde,
                Tok::VarId("x".into()),
                Tok::Op("~>".into()),
                Tok::Op("<~>".into()),
                Tok::Op("~~~".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn comments_win_over_symbol_identifiers() {
        assert_eq!(kinds("a -- comment\n{- nest {- in -} out -} b"), vec![
            Tok::VarId("a".into()),
            Tok::VarId("b".into()),
            Tok::Eof
        ]);
    }

    #[test]
    fn numbers() {
        assert_eq!(
            kinds("10 0x1F 1_000 0b1010_0101 0B11 0o755 0O1_7"),
            vec![
                Tok::Int("10".into()),
                Tok::Int("31".into()),
                Tok::Int("1000".into()),
                Tok::Int("165".into()),
                Tok::Int("3".into()),
                Tok::Int("493".into()),
                Tok::Int("15".into()),
                Tok::Eof
            ]
        );
        assert_eq!(
            kinds("-0xFF -0b1010 -0o77 -1_000"),
            vec![
                Tok::Int("-255".into()),
                Tok::Int("-10".into()),
                Tok::Int("-63".into()),
                Tok::Int("-1000".into()),
                Tok::Eof
            ]
        );
        assert_eq!(
            kinds("0x00 0b0 0o0 007 18446744073709551616 0b1_00000000_00000000_00000000_00000000_00000000_00000000_00000000_00000000"),
            vec![
                Tok::Int("0".into()),
                Tok::Int("0".into()),
                Tok::Int("0".into()),
                Tok::Int("7".into()),
                Tok::Int("18446744073709551616".into()),
                Tok::Int("18446744073709551616".into()),
                Tok::Eof
            ]
        );
        assert_eq!(
            kinds("1.5 1_000.25_5e+1_0 -3_0.5_0"),
            vec![
                Tok::FloatLit("1.5".into()),
                Tok::FloatLit("1000.255e+10".into()),
                Tok::FloatLit("-30.50".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn malformed_numbers_and_underscores_rejected() {
        for bad in [
            "0x",
            "0b",
            "0o",
            "0x_1",
            "0b_1",
            "0o_7",
            "0x1__f",
            "0b1__0",
            "0o7__7",
            "0x1_",
            "0b1_",
            "0o7_",
            "0b102",
            "0o78",
            "0x1g",
            "1__000",
            "100_",
            "1_.5",
            "1._5",
            "1_e2",
            "1e_2",
            "1e+_2",
            "1e-_2",
            "1.5_",
            "1.5__0",
            "1e10_",
            "1e1__0",
        ] {
            assert!(lex(bad).is_err(), "expected lexical error for `{bad}`");
        }
    }

    #[test]
    fn strings_and_chars() {
        assert_eq!(kinds(r#""a\n\u{41}""#), vec![Tok::StrLit("a\nA".into()), Tok::Eof]);
        assert_eq!(kinds("'x'"), vec![Tok::CharLit("x".into()), Tok::Eof]);
    }

    #[test]
    fn triple_quoted_multiline_strings() {
        assert_eq!(kinds(r#""""hello""""#), vec![Tok::StrLit("hello".into()), Tok::Eof]);
        assert_eq!(kinds(r#""""""""#), vec![Tok::StrLit("".into()), Tok::Eof]);
        assert_eq!(
            kinds("\"\"\"\n  hello\n    world\n  \"\"\""),
            vec![Tok::StrLit("hello\n  world".into()), Tok::Eof]
        );
        assert_eq!(
            kinds("\"\"\"\n    hello\n\n    world\n  \"\"\""),
            vec![Tok::StrLit("hello\n\nworld".into()), Tok::Eof]
        );
        assert_eq!(
            kinds("\"\"\"\n  \\thello\n  world\n  \"\"\""),
            vec![Tok::StrLit("\thello\nworld".into()), Tok::Eof]
        );
        assert_eq!(
            kinds("\"\"\"\n  say \"hi\" and \\\"\\\"\\\"\n  \"\"\""),
            vec![Tok::StrLit("say \"hi\" and \"\"\"".into()), Tok::Eof]
        );
        assert_eq!(
            kinds("\"\"\"\n  a → b\n  \"\"\""),
            vec![Tok::StrLit("a → b".into()), Tok::Eof]
        );
        assert!(lex("\"\"\"unterminated").is_err());
    }

    #[test]
    fn ruby_squiggly_heredocs() {
        let src = "x = <<~EOF\n  hello\n    world\n  EOF\ny = 2\n";
        let toks = lex(src).unwrap();
        assert_eq!(
            toks.iter().map(|t| &t.tok).collect::<Vec<_>>(),
            vec![
                &Tok::VarId("x".into()),
                &Tok::Equals,
                &Tok::StrLit("hello\n  world\n".into()),
                &Tok::VarId("y".into()),
                &Tok::Equals,
                &Tok::Int("2".into()),
                &Tok::Eof,
            ]
        );
        assert_eq!(toks[3].span.line(), 5);
        assert_eq!(toks[3].span.col(), 1);

        // Raw squiggly heredoc preserves backslashes verbatim.
        let raw = "x = <<~'RAW'\n  line\\n\\t\\\\\n  RAW\n";
        assert_eq!(
            kinds(raw),
            vec![
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::StrLit("line\\n\\t\\\\\n".into()),
                Tok::Eof,
            ]
        );

        // Escaped squiggly heredoc decodes escapes after dedent.
        let esc = "x = <<~ESC\n  \\thello\n  \\u{41}\n  ESC\n";
        assert_eq!(
            kinds(esc),
            vec![
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::StrLit("\thello\nA\n".into()),
                Tok::Eof,
            ]
        );

        // Empty heredoc produces "".
        assert_eq!(
            kinds("<<~EOF\n  EOF\n"),
            vec![Tok::StrLit("".into()), Tok::Eof]
        );

        // Expression continuing on opening line + multiple heredocs on one line.
        let multi = "p = (<<~A, <<~B) -- two heredocs\n  first\n  A\n    second\n    B\nz = 1\n";
        let mtoks = lex(multi).unwrap();
        assert_eq!(
            mtoks.iter().map(|t| &t.tok).collect::<Vec<_>>(),
            vec![
                &Tok::VarId("p".into()),
                &Tok::Equals,
                &Tok::LParen,
                &Tok::StrLit("first\n".into()),
                &Tok::Comma,
                &Tok::StrLit("second\n".into()),
                &Tok::RParen,
                &Tok::VarId("z".into()),
                &Tok::Equals,
                &Tok::Int("1".into()),
                &Tok::Eof,
            ]
        );
        assert_eq!(mtoks[7].span.line(), 6);

        // Unicode math inside heredoc body is not rewritten.
        assert_eq!(
            kinds("<<~DOC\n  a → b\n  DOC\n"),
            vec![Tok::StrLit("a → b\n".into()), Tok::Eof]
        );

        // Spaced `<<~` remains an ordinary operator.
        assert_eq!(
            kinds("a <<~ b"),
            vec![
                Tok::VarId("a".into()),
                Tok::Op("<<~".into()),
                Tok::VarId("b".into()),
                Tok::Eof,
            ]
        );

        // Unterminated heredocs and delimiters are rejected.
        assert!(lex("<<~EOF").is_err());
        assert!(lex("<<~EOF\n  hello\n").is_err());
        assert!(lex("<<~'EOF\n  hello\n  EOF\n").is_err());
    }

    #[test]
    fn multiplicities_are_reserved() {
        assert_eq!(
            kinds("%0 %1 %aff %many %affix"),
            vec![
                Tok::MultZero,
                Tok::MultOne,
                Tok::MultAff,
                Tok::MultMany,
                Tok::Op("%".into()),
                Tok::VarId("affix".into()),
                Tok::Eof
            ]
        );
    }

    #[test]
    fn tabs_in_indentation_rejected() {
        assert!(lex("foo\n\tbar = 1").is_err());
        assert!(lex("x\t= 1").is_ok());
    }

    #[test]
    fn tight_colon_versus_cons_operator() {
        assert_eq!(
            kinds(crate::cinch_corpus::source("src_lexer", "tight_colon_versus_cons_operator")),
            vec![
                Tok::VarId("x".into()),
                Tok::Colon,
                Tok::ConId("Int".into()),
                Tok::LParen,
                Tok::Op(":".into()),
                Tok::RParen,
                Tok::Colon,
                Tok::VarId("a".into()),
                Tok::VarId("x".into()),
                Tok::Op(":".into()),
                Tok::VarId("xs".into()),
                Tok::LParen,
                Tok::Op(":".into()),
                Tok::RParen,
                Tok::Int("0".into()),
                Tok::Colon,
                Tok::ConId("U128".into()),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn tight_slash_paths_keyword_segments_and_division() {
        assert_eq!(
            kinds("data/list/map meta/tables local/Foo cinch/type crypto/tls/spec data/list/(+)"),
            vec![
                Tok::VarId("data".into()),
                Tok::QualSlash,
                Tok::VarId("list".into()),
                Tok::QualSlash,
                Tok::VarId("map".into()),
                Tok::VarId("meta".into()),
                Tok::QualSlash,
                Tok::VarId("tables".into()),
                Tok::VarId("local".into()),
                Tok::QualSlash,
                Tok::ConId("Foo".into()),
                Tok::VarId("cinch".into()),
                Tok::QualSlash,
                Tok::VarId("type".into()),
                Tok::VarId("crypto".into()),
                Tok::QualSlash,
                Tok::VarId("tls".into()),
                Tok::QualSlash,
                Tok::VarId("spec".into()),
                Tok::VarId("data".into()),
                Tok::QualSlash,
                Tok::VarId("list".into()),
                Tok::QualSlash,
                Tok::LParen,
                Tok::Op("+".into()),
                Tok::RParen,
                Tok::Eof,
            ]
        );
        // Division expressions stay `Op("/")`.
        assert_eq!(
            kinds("a / b 1/2 n/(k + 1) (a + b)/c a // b a /= b"),
            vec![
                Tok::VarId("a".into()),
                Tok::Op("/".into()),
                Tok::VarId("b".into()),
                Tok::Int("1".into()),
                Tok::Op("/".into()),
                Tok::Int("2".into()),
                Tok::VarId("n".into()),
                Tok::Op("/".into()),
                Tok::LParen,
                Tok::VarId("k".into()),
                Tok::Op("+".into()),
                Tok::Int("1".into()),
                Tok::RParen,
                Tok::LParen,
                Tok::VarId("a".into()),
                Tok::Op("+".into()),
                Tok::VarId("b".into()),
                Tok::RParen,
                Tok::Op("/".into()),
                Tok::VarId("c".into()),
                Tok::VarId("a".into()),
                Tok::Op("//".into()),
                Tok::VarId("b".into()),
                Tok::VarId("a".into()),
                Tok::Op("/=".into()),
                Tok::VarId("b".into()),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn dots_projection_optic_dotdot_and_forall() {
        assert_eq!(
            kinds("forall a. p.x .name .users.[0].name .Some .[] . .. 1..10"),
            vec![
                Tok::Forall,
                Tok::VarId("a".into()),
                Tok::Dot,
                Tok::VarId("p".into()),
                Tok::ProjDot,
                Tok::VarId("x".into()),
                Tok::OpticDot,
                Tok::VarId("name".into()),
                Tok::OpticDot,
                Tok::VarId("users".into()),
                Tok::ProjDot,
                Tok::LBracket,
                Tok::Int("0".into()),
                Tok::RBracket,
                Tok::ProjDot,
                Tok::VarId("name".into()),
                Tok::OpticDot,
                Tok::ConId("Some".into()),
                Tok::OpticDot,
                Tok::LBracket,
                Tok::RBracket,
                Tok::OpticDot,
                Tok::DotDot,
                Tok::Int("1".into()),
                Tok::DotDot,
                Tok::Int("10".into()),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn inner_attributes_and_qualified_symbols() {
        assert_eq!(
            kinds("#![deny-warnings] #![profile \"jpl\"] 'db/users/load-email ''db/User"),
            vec![
                Tok::InnerAttr { name: "deny-warnings".into(), args: None },
                Tok::InnerAttr { name: "profile".into(), args: Some("\"jpl\"".into()) },
                Tok::SymLit("db/users/load-email".into()),
                Tok::TypeNameLit("db/User".into()),
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn prim_fragment_capture_without_where() {
        let toks = kinds("prim add: I64 -> I64 -> I64\n  llvm { %r = add i64 %0, %1 }\nnext = 1");
        assert!(toks.iter().any(|t| matches!(t, Tok::Fragment(s) if s.contains("add i64"))));
        let braced = kinds("unsafe prim sub: I64 -> I64 { llvm { %r = sub i64 %0, %1 } }");
        assert!(braced.iter().any(|t| matches!(t, Tok::Fragment(s) if s.contains("sub i64"))));
    }

    #[test]
    fn retired_draft_02_keywords_are_plain_identifiers() {
        let retired = "record implicit using rewrite target justify match replace require upgrade contract to generate quoteDecls stage macro";
        let toks = kinds(retired);
        for tok in &toks[..toks.len() - 1] {
            assert!(
                matches!(tok, Tok::VarId(_)),
                "expected retired keyword to lex as VarId, got {tok:?}"
            );
        }
    }

    #[test]
    fn splice_and_quote() {
        // `$(` lexes as `Dollar` + `LParen` sharing one span (the parser
        // reconstitutes the splice from an adjacent pair); `$ (` stays
        // ordinary reserved application.
        let toks = crate::lexer::lex("[| $ ( ) $( x").unwrap();
        let kinds: Vec<Tok> = toks.iter().map(|t| t.tok.clone()).collect();
        assert_eq!(kinds, vec![
            Tok::LQuote,
            Tok::Dollar,
            Tok::LParen,
            Tok::RParen,
            Tok::Dollar,
            Tok::LParen,
            Tok::VarId("x".into()),
            Tok::Eof
        ]);
        // The `$(` pair shares a span; the spaced `$ (` pair does not.
        assert_eq!(toks[4].span, toks[5].span);
        assert_ne!(toks[1].span, toks[2].span);
    }

    #[test]
    fn projection_splice_emits_proj_dot() {
        assert_eq!(
            kinds("[| a.$(f.name) == b.$(f.name) |]"),
            vec![
                Tok::LQuote,
                Tok::VarId("a".into()),
                Tok::ProjDot,
                Tok::Dollar,
                Tok::LParen,
                Tok::VarId("f".into()),
                Tok::ProjDot,
                Tok::VarId("name".into()),
                Tok::RParen,
                Tok::Op("==".into()),
                Tok::VarId("b".into()),
                Tok::ProjDot,
                Tok::Dollar,
                Tok::LParen,
                Tok::VarId("f".into()),
                Tok::ProjDot,
                Tok::VarId("name".into()),
                Tok::RParen,
                Tok::RQuote,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn a_position_interns_resolves_and_renders_as_before() {
        let a = Span::new(7, 3);
        let b = Span::new(7, 3);
        // Equality is the position's, not the table slot's: the parser
        // compares token spans, and interning is what keeps that meaningful.
        assert_eq!(a, b);
        assert_eq!((a.line(), a.col()), (7, 3));
        assert_ne!(a, Span::new(7, 4));
        // The table id never reaches a rendering: the debug and display
        // forms name the position, so no artefact built from them moves.
        assert_eq!(format!("{a:?}"), "Span { line: 7, col: 3 }");
        assert_eq!(format!("{a}"), "7:3");
    }
}
