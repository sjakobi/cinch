//! Raw syntax islands (`tag!{ ... ${expr} ... }`, `tag!#{ ... }#`, and `` tag`...` ``).
//!
//! Captures foreign DSL text (such as PostgreSQL queries, HTML, or regexes)
//! verbatim without routing non-Cinch punctuation through the host Cinch
//! tokenizer, while re-entering the real Cinch lexer, layout engine, and parser
//! for `${ expr }` interpolation holes with exact source spans.
//!
//! Lowering & Relational Meta Integration:
//! 1. Each parsed island lowers to `$syntax-island "__island_<id>" "<site_id>" "<tag>" [p0, ...] h0 h1 ...`.
//! 2. Step 1 (`populate_syntax_islands_table`) records every island in the
//!    built-in read-only `meta/syntax-islands` table.
//! 3. Step 2b `meta rule`s (e.g. `postgres/meta`) may inspect `meta/syntax-islands`,
//!    emit synthesized row types into `compiler/TypeDecl`, diagnostics into
//!    `compiler/Diagnostic`, and a typed site helper `__island_<id>` into
//!    `compiler/ValueDecl`.
//! 4. Step 3 (`Checker::infer_syntax_island_app`) dispatches to `__island_<id> h0 h1 ...`
//!    when present in the module, or falls back to `tag [p0, ...] [h0, ...]`
//!    for lightweight stateless island functions.

use crate::ast::{
    self, Alt, ConPath, Decl, DoStmt, LocalDecl, MetaDecl, Name, OpticSeg, QuoteBody,
    RecordFieldInit, TableQueryKind, Term, VarPath,
};
use crate::lexer::Span;
use crate::meta_eval::MetaEngine;
use crate::meta_tables::{meta_hash_64, MetaValue};
use crate::{Error, Result};
use std::collections::HashSet;

pub const ISLAND_FORM_NAME: &str = "$syntax-island";

/// Raw segments and unparsed hole slices produced by the lexer for one syntax island.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IslandLexeme {
    /// Verbatim text pieces surrounding `${ ... }` holes (`parts.len() == holes.len() + 1`).
    pub parts: Vec<(String, Span)>,
    /// Raw Cinch source text and starting `Span` (first char after `${`) for each hole.
    pub holes: Vec<(String, Span)>,
}

/// True when `cs[i]` is `'!'` immediately followed by `{` or `#...#{`.
pub fn is_island_bang_at(cs: &[char], i: usize) -> bool {
    if cs.get(i) != Some(&'!') {
        return false;
    }
    match cs.get(i + 1) {
        Some('{') => true,
        Some('#') => {
            let mut k = i + 2;
            while cs.get(k) == Some(&'#') {
                k += 1;
            }
            cs.get(k) == Some(&'{')
        }
        _ => false,
    }
}

fn step_char(
    cs: &[char],
    i: &mut usize,
    line: &mut u32,
    col: &mut u32,
    leading: &mut bool,
) -> Option<char> {
    let c = *cs.get(*i)?;
    *i += 1;
    match c {
        '\n' => {
            *line += 1;
            *col = 1;
            *leading = true;
        }
        '\r' => {
            if cs.get(*i) != Some(&'\n') {
                *line += 1;
                *col = 1;
                *leading = true;
            }
        }
        _ => {
            *col += 1;
            if !c.is_whitespace() {
                *leading = false;
            }
        }
    }
    Some(c)
}

/// Check if `cs[pos..]` starts a PostgreSQL dollar-quote delimiter (`$$` or `$tag$`),
/// returning the full delimiter slice length in chars (e.g. 2 for `$$`, 6 for `$body$`).
/// Note: `${` and `$1` never match because tags cannot contain `{` or start with a digit.
fn match_dollar_quote_tag(cs: &[char], pos: usize) -> Option<usize> {
    if cs.get(pos) != Some(&'$') {
        return None;
    }
    if cs.get(pos + 1) == Some(&'$') {
        return Some(2);
    }
    let first = *cs.get(pos + 1)?;
    if !(first.is_ascii_alphabetic() || first == '_' || (first as u32) >= 0x80) {
        return None;
    }
    let mut k = pos + 2;
    while let Some(&ch) = cs.get(k) {
        if ch == '$' {
            return Some(k - pos + 1);
        }
        if ch.is_ascii_alphanumeric() || ch == '_' || (ch as u32) >= 0x80 {
            k += 1;
        } else {
            return None;
        }
    }
    None
}

fn slice_matches(cs: &[char], pos: usize, pat: &[char]) -> bool {
    cs.get(pos..pos + pat.len()) == Some(pat)
}

/// Scan a Cinch expression inside `${ ... }` up to its matching `}`, tracking
/// Cinch strings, character literals (without confusing `'sym` tick literals),
/// `--` line comments, nested `{- ... -}` block comments, and `{ ... }` braces.
fn scan_cinch_hole(
    cs: &[char],
    i: &mut usize,
    line: &mut u32,
    col: &mut u32,
    leading: &mut bool,
    open_span: Span,
) -> Result<(String, Span)> {
    let expr_span = Span::new(*line, *col);
    let start = *i;
    let mut brace_depth = 1usize;
    while *i < cs.len() {
        let c = cs[*i];
        // Line comment `-- ... \n` (only when `--` is not part of a longer operator or followed by newline/space)
        if c == '-' && cs.get(*i + 1) == Some(&'-') {
            let mut k = *i + 2;
            while cs.get(k) == Some(&'-') {
                k += 1;
            }
            let is_comment = match cs.get(k) {
                None | Some('\n' | '\r' | ' ' | '\t') => true,
                Some(&ch) => !matches!(
                    ch,
                    '!' | '#' | '$' | '%' | '&' | '*' | '+' | '.' | '/' | '<' | '=' | '>' | '?'
                        | '@' | '\\' | '^' | '|' | '-' | '~' | ':'
                ),
            };
            if is_comment {
                while let Some(ch) = step_char(cs, i, line, col, leading) {
                    if ch == '\n' {
                        break;
                    }
                }
                continue;
            }
        }
        // Nested block comment `{- ... -}`
        if c == '{' && cs.get(*i + 1) == Some(&'-') {
            step_char(cs, i, line, col, leading);
            step_char(cs, i, line, col, leading);
            let mut cdepth = 1usize;
            while cdepth > 0 {
                let Some(ch) = step_char(cs, i, line, col, leading) else {
                    return Err(Error::at(open_span, "unterminated `{- ... -}` comment inside `${ ... }` hole"));
                };
                if ch == '{' && cs.get(*i) == Some(&'-') {
                    step_char(cs, i, line, col, leading);
                    cdepth += 1;
                } else if ch == '-' && cs.get(*i) == Some(&'}') {
                    step_char(cs, i, line, col, leading);
                    cdepth -= 1;
                }
            }
            continue;
        }
        // Cinch string literal `"..."`
        if c == '"' {
            step_char(cs, i, line, col, leading);
            loop {
                let Some(ch) = step_char(cs, i, line, col, leading) else {
                    return Err(Error::at(open_span, "unterminated string literal inside `${ ... }` hole"));
                };
                if ch == '\\' {
                    let _ = step_char(cs, i, line, col, leading);
                } else if ch == '"' {
                    break;
                }
            }
            continue;
        }
        // Cinch character literal `'c'` or `'\...'` vs `'symbol` tick literal.
        if c == '\'' {
            if cs.get(*i + 1) == Some(&'\\') {
                // Character escape `'\\...'`
                step_char(cs, i, line, col, leading);
                step_char(cs, i, line, col, leading);
                while let Some(ch) = step_char(cs, i, line, col, leading) {
                    if ch == '\'' {
                        break;
                    }
                }
                continue;
            } else if cs.get(*i + 1).is_some_and(|&ch| ch != '\'' && ch != '\n' && ch != '\r')
                && cs.get(*i + 2) == Some(&'\'')
            {
                // 1-char literal `'x'` (e.g. `'}'`)
                step_char(cs, i, line, col, leading);
                step_char(cs, i, line, col, leading);
                step_char(cs, i, line, col, leading);
                continue;
            } else {
                // Tick symbol `'foo`: consume only the leading tick.
                step_char(cs, i, line, col, leading);
                continue;
            }
        }
        if c == '{' {
            brace_depth += 1;
            step_char(cs, i, line, col, leading);
            continue;
        }
        if c == '}' {
            brace_depth -= 1;
            if brace_depth == 0 {
                let raw: String = cs[start..*i].iter().collect();
                step_char(cs, i, line, col, leading); // consume closing `}`
                if raw.trim().is_empty() {
                    return Err(Error::at(open_span, "empty `${}` interpolation hole in syntax island"));
                }
                return Ok((raw, expr_span));
            }
            step_char(cs, i, line, col, leading);
            continue;
        }
        step_char(cs, i, line, col, leading);
    }
    Err(Error::at(open_span, "unterminated `${ ... }` interpolation hole in syntax island"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IslandMode {
    Braced { hashes: usize },
    Backtick,
}

/// Scan an island body starting at `{`, `#...#{`, or `` ` `` (after `!` was
/// already consumed for `!{` / `!#{`, or right at `` ` `` for `` tag`...` ``).
pub fn scan_raw_island(
    cs: &[char],
    i: &mut usize,
    line: &mut u32,
    col: &mut u32,
    leading: &mut bool,
) -> Result<(Span, IslandLexeme, Span)> {
    let open_span = Span::new(*line, *col);
    let mode = match cs.get(*i) {
        Some('`') => {
            step_char(cs, i, line, col, leading);
            IslandMode::Backtick
        }
        Some('#') => {
            let mut hashes = 0usize;
            while cs.get(*i) == Some(&'#') {
                hashes += 1;
                step_char(cs, i, line, col, leading);
            }
            if cs.get(*i) != Some(&'{') {
                return Err(Error::at(open_span, "expected `{` after `!#` in raw syntax island"));
            }
            step_char(cs, i, line, col, leading);
            IslandMode::Braced { hashes }
        }
        Some('{') => {
            step_char(cs, i, line, col, leading);
            IslandMode::Braced { hashes: 0 }
        }
        _ => return Err(Error::at(open_span, "expected `{` or `` ` `` opening syntax island")),
    };

    let mut parts: Vec<(String, Span)> = Vec::new();
    let mut holes: Vec<(String, Span)> = Vec::new();
    let mut cur = String::new();
    let mut cur_span = Span::new(*line, *col);
    let mut brace_depth = 1usize;

    while *i < cs.len() {
        let c = cs[*i];

        // Check closing delimiter first.
        match mode {
            IslandMode::Backtick => {
                if c == '\\' && cs.get(*i + 1) == Some(&'`') {
                    step_char(cs, i, line, col, leading);
                    step_char(cs, i, line, col, leading);
                    cur.push('`');
                    continue;
                }
                if c == '`' {
                    let close_span = Span::new(*line, *col);
                    step_char(cs, i, line, col, leading);
                    parts.push((cur, cur_span));
                    return Ok((open_span, IslandLexeme { parts, holes }, close_span));
                }
            }
            IslandMode::Braced { hashes } => {
                if c == '}' {
                    let hashes_match = (0..hashes).all(|h| cs.get(*i + 1 + h) == Some(&'#'));
                    if hashes > 0 {
                        if hashes_match {
                            let close_span = Span::new(*line, *col);
                            for _ in 0..=hashes {
                                step_char(cs, i, line, col, leading);
                            }
                            parts.push((cur, cur_span));
                            return Ok((open_span, IslandLexeme { parts, holes }, close_span));
                        }
                    } else {
                        brace_depth -= 1;
                        if brace_depth == 0 {
                            let close_span = Span::new(*line, *col);
                            step_char(cs, i, line, col, leading);
                            parts.push((cur, cur_span));
                            return Ok((open_span, IslandLexeme { parts, holes }, close_span));
                        }
                        step_char(cs, i, line, col, leading);
                        cur.push('}');
                        continue;
                    }
                } else if c == '{' && hashes == 0 {
                    brace_depth += 1;
                    step_char(cs, i, line, col, leading);
                    cur.push('{');
                    continue;
                }
            }
        }

        // Escaped `\${` -> literal `${` in raw island text.
        if c == '\\' && cs.get(*i + 1) == Some(&'$') && cs.get(*i + 2) == Some(&'{') {
            step_char(cs, i, line, col, leading);
            step_char(cs, i, line, col, leading);
            step_char(cs, i, line, col, leading);
            cur.push_str("${");
            continue;
        }

        // `${ expr }` interpolation hole (outside quotes and comments).
        if c == '$' && cs.get(*i + 1) == Some(&'{') {
            let hole_open = Span::new(*line, *col);
            step_char(cs, i, line, col, leading); // `$`
            step_char(cs, i, line, col, leading); // `{`
            parts.push((std::mem::take(&mut cur), cur_span));
            let (hole_src, hole_span) =
                scan_cinch_hole(cs, i, line, col, leading, hole_open)?;
            holes.push((hole_src, hole_span));
            cur_span = Span::new(*line, *col);
            continue;
        }

        // In braced islands, skip SQL/DSL comments and string/identifier quotes so
        // unbalanced braces or `${` inside literals/comments never misfire.
        if matches!(mode, IslandMode::Braced { .. }) {
            // `-- ... \n` line comment
            if c == '-' && cs.get(*i + 1) == Some(&'-') {
                while let Some(ch) = step_char(cs, i, line, col, leading) {
                    cur.push(ch);
                    if ch == '\n' {
                        break;
                    }
                }
                continue;
            }
            // `/* ... */` nested block comment
            if c == '/' && cs.get(*i + 1) == Some(&'*') {
                cur.push(step_char(cs, i, line, col, leading).unwrap());
                cur.push(step_char(cs, i, line, col, leading).unwrap());
                let mut cdepth = 1usize;
                while cdepth > 0 {
                    let Some(ch) = step_char(cs, i, line, col, leading) else {
                        return Err(Error::at(open_span, "unterminated `/* ... */` comment in syntax island"));
                    };
                    cur.push(ch);
                    if ch == '/' && cs.get(*i) == Some(&'*') {
                        cur.push(step_char(cs, i, line, col, leading).unwrap());
                        cdepth += 1;
                    } else if ch == '*' && cs.get(*i) == Some(&'/') {
                        cur.push(step_char(cs, i, line, col, leading).unwrap());
                        cdepth -= 1;
                    }
                }
                continue;
            }
            // Single-quoted SQL string `'...'` (supports `''` and `E'...'` backslash escapes)
            if c == '\'' {
                let prev = if *i > 0 { Some(cs[*i - 1]) } else { None };
                let prev2 = if *i > 1 { Some(cs[*i - 2]) } else { None };
                let is_e_str = matches!(prev, Some('E' | 'e'))
                    && !prev2.is_some_and(|p| p.is_ascii_alphanumeric() || p == '_');
                cur.push(step_char(cs, i, line, col, leading).unwrap());
                loop {
                    let Some(ch) = step_char(cs, i, line, col, leading) else {
                        return Err(Error::at(open_span, "unterminated single-quoted literal in syntax island"));
                    };
                    cur.push(ch);
                    if is_e_str && ch == '\\' {
                        if let Some(esc) = step_char(cs, i, line, col, leading) {
                            cur.push(esc);
                        }
                    } else if ch == '\'' {
                        if cs.get(*i) == Some(&'\'') {
                            cur.push(step_char(cs, i, line, col, leading).unwrap());
                        } else {
                            break;
                        }
                    }
                }
                continue;
            }
            // Double-quoted identifier / literal `"..."` (`""` and `\"`)
            if c == '"' {
                cur.push(step_char(cs, i, line, col, leading).unwrap());
                loop {
                    let Some(ch) = step_char(cs, i, line, col, leading) else {
                        return Err(Error::at(open_span, "unterminated double-quoted literal in syntax island"));
                    };
                    cur.push(ch);
                    if ch == '\\' {
                        if let Some(esc) = step_char(cs, i, line, col, leading) {
                            cur.push(esc);
                        }
                    } else if ch == '"' {
                        if cs.get(*i) == Some(&'"') {
                            cur.push(step_char(cs, i, line, col, leading).unwrap());
                        } else {
                            break;
                        }
                    }
                }
                continue;
            }
            // PostgreSQL dollar-quoted string `$tag$...$tag$`
            if c == '$' {
                if let Some(tag_len) = match_dollar_quote_tag(cs, *i) {
                    let tag: Vec<char> = cs[*i..*i + tag_len].to_vec();
                    for _ in 0..tag_len {
                        cur.push(step_char(cs, i, line, col, leading).unwrap());
                    }
                    loop {
                        if *i >= cs.len() {
                            return Err(Error::at(
                                open_span,
                                "unterminated dollar-quoted literal in syntax island",
                            ));
                        }
                        if slice_matches(cs, *i, &tag) {
                            for _ in 0..tag_len {
                                cur.push(step_char(cs, i, line, col, leading).unwrap());
                            }
                            break;
                        }
                        cur.push(step_char(cs, i, line, col, leading).unwrap());
                    }
                    continue;
                }
            }
        }

        cur.push(step_char(cs, i, line, col, leading).unwrap());
    }

    Err(Error::at(open_span, "unterminated syntax island"))
}

fn format_var_path(vp: &VarPath) -> String {
    if vp.quals.is_empty() {
        vp.name.text.clone()
    } else {
        let mut s = String::new();
        for q in &vp.quals {
            s.push_str(&q.text);
            s.push('/');
        }
        s.push_str(&vp.name.text);
        s
    }
}

pub fn parse_var_path_str(raw: &str, span: Span) -> VarPath {
    let segs: Vec<&str> = raw.split('/').collect();
    if segs.len() <= 1 {
        VarPath {
            quals: Vec::new(),
            name: Name::new(raw, span),
        }
    } else {
        let quals = segs[..segs.len() - 1]
            .iter()
            .map(|q| Name::new(*q, span))
            .collect();
        let name = Name::new(segs[segs.len() - 1], span);
        VarPath { quals, name }
    }
}

pub fn mk_cons_list(items: &[Term], span: Span) -> Term {
    let mut acc = Term::Con(ConPath {
        segments: vec![Name::new("Nil", span)],
    });
    for item in items.iter().rev() {
        let cons = Term::Con(ConPath {
            segments: vec![Name::new("Cons", span)],
        });
        acc = Term::App(Box::new(cons), vec![item.clone(), acc], span);
    }
    acc
}

/// Lower a lexed syntax island into an AST application of `$syntax-island`:
/// `$syntax-island "__island_<hex>" "<site_id_dec>" "<tag>" [part0, ...] hole0 hole1 ...`
pub fn lower_island_term(
    tag: VarPath,
    ordinal: u64,
    lexeme: IslandLexeme,
    span: Span,
) -> Result<Term> {
    let tag_str = format_var_path(&tag);
    let tag_span = tag.span();
    let mut hash_buf = Vec::new();
    hash_buf.extend_from_slice(&ordinal.to_le_bytes());
    hash_buf.extend_from_slice(tag_str.as_bytes());
    hash_buf.push(0xff);
    for (p, _) in &lexeme.parts {
        hash_buf.extend_from_slice(&(p.len() as u64).to_le_bytes());
        hash_buf.extend_from_slice(p.as_bytes());
    }
    let site_id = meta_hash_64(&hash_buf);
    let fn_name = format!("__island_{site_id:016x}");

    let mut hole_terms = Vec::with_capacity(lexeme.holes.len());
    for (hole_src, hole_span) in lexeme.holes {
        let raw_toks = crate::lexer::lex_at(&hole_src, hole_span.line(), hole_span.col())?;
        let laid_out = crate::layout::layout_expr(raw_toks)?;
        let term = crate::parser::parse_unfixed_term_tokens(&laid_out)?;
        hole_terms.push(term);
    }

    let part_terms: Vec<Term> = lexeme
        .parts
        .into_iter()
        .map(|(s, sp)| Term::Str(s, sp))
        .collect();

    let mut args = Vec::with_capacity(4 + hole_terms.len());
    args.push(Term::Str(fn_name, span));
    args.push(Term::Int(site_id.to_string(), span));
    args.push(Term::Str(tag_str, tag_span));
    args.push(Term::List(part_terms, span));
    args.extend(hole_terms);

    let head = Term::Var(VarPath {
        quals: Vec::new(),
        name: Name::new(ISLAND_FORM_NAME, span),
    });
    Ok(Term::App(Box::new(head), args, span))
}

#[derive(Clone, Debug)]
pub struct ExtractedIsland {
    pub site_id: u128,
    pub fn_name: String,
    pub tag: String,
    pub tag_name: String,
    pub parts: Vec<(String, Span)>,
    pub hole_spans: Vec<Span>,
    pub span: Span,
}

fn try_extract_island(t: &Term) -> Option<ExtractedIsland> {
    let Term::App(head, args, span) = t else {
        return None;
    };
    let Term::Var(vp) = head.as_ref() else {
        return None;
    };
    if !vp.quals.is_empty() || vp.name.text != ISLAND_FORM_NAME || args.len() < 4 {
        return None;
    }
    let Term::Str(fn_name, _) = &args[0] else {
        return None;
    };
    let Term::Int(site_dec, _) = &args[1] else {
        return None;
    };
    let site_id = site_dec.parse::<u128>().ok()?;
    let Term::Str(tag, _) = &args[2] else {
        return None;
    };
    let Term::List(part_terms, _) = &args[3] else {
        return None;
    };
    let mut parts = Vec::with_capacity(part_terms.len());
    for pt in part_terms {
        if let Term::Str(s, sp) = pt {
            parts.push((s.clone(), *sp));
        }
    }
    let hole_spans: Vec<Span> = args[4..].iter().map(Term::span).collect();
    let tag_name = tag.rsplit('/').next().unwrap_or(tag).to_string();
    Some(ExtractedIsland {
        site_id,
        fn_name: fn_name.clone(),
        tag: tag.clone(),
        tag_name,
        parts,
        hole_spans,
        span: *span,
    })
}

fn collect_in_local(d: &LocalDecl, out: &mut Vec<ExtractedIsland>) {
    match d {
        LocalDecl::Sig { .. } => {}
        LocalDecl::Eq { body, .. }
        | LocalDecl::Bind { body, .. }
        | LocalDecl::Lazy { body, .. } => collect_in_term(body, out),
    }
}

fn collect_in_field_inits(fields: &[RecordFieldInit], out: &mut Vec<ExtractedIsland>) {
    for f in fields {
        match f {
            RecordFieldInit::Field { path, value, .. } => {
                for seg in path {
                    if let OpticSeg::Ix(ix, _) = seg {
                        collect_in_term(ix, out);
                    }
                }
                if let Some(v) = value {
                    collect_in_term(v, out);
                }
            }
            RecordFieldInit::Splice(tm, _) => collect_in_term(tm, out),
        }
    }
}

fn collect_in_term(t: &Term, out: &mut Vec<ExtractedIsland>) {
    if let Some(isl) = try_extract_island(t) {
        out.push(isl);
    }
    match t {
        Term::App(head, args, _) => {
            collect_in_term(head, out);
            for a in args {
                collect_in_term(a, out);
            }
        }
        Term::Lam(_, body, _)
        | Term::Neg(body, _)
        | Term::Proj(body, _, _)
        | Term::Ann(body, _, _)
        | Term::CpsWrap(body, _)
        | Term::Quote { body, .. }
        | Term::Splice { body, .. }
        | Term::WithRepr { body, .. }
        | Term::Forget { value: body, .. } => collect_in_term(body, out),
        Term::ProjSplice { base, field_expr, .. } => {
            collect_in_term(base, out);
            collect_in_term(field_expr, out);
        }
        Term::Optic(segs, _) => {
            for seg in segs {
                if let OpticSeg::Ix(ix, _) = seg {
                    collect_in_term(ix, out);
                }
            }
        }
        Term::Let(decls, body, _) | Term::Letrec(decls, body, _) => {
            for d in decls {
                collect_in_local(d, out);
            }
            collect_in_term(body, out);
        }
        Term::If { cond, then, els, .. } => {
            collect_in_term(cond, out);
            collect_in_term(then, out);
            collect_in_term(els, out);
        }
        Term::Case(scrut, alts, _) => {
            collect_in_term(scrut, out);
            for alt in alts {
                match alt {
                    Alt::Arm(arm) => {
                        if let Some(g) = &arm.guard {
                            collect_in_term(g, out);
                        }
                        collect_in_term(&arm.body, out);
                    }
                    Alt::Splice(tm, _) => collect_in_term(tm, out),
                }
            }
        }
        Term::Infix(ts, _, _) | Term::Tuple(ts, _) | Term::List(ts, _) => {
            for x in ts {
                collect_in_term(x, out);
            }
        }
        Term::Map(entries, _) => {
            for (k, v) in entries {
                collect_in_term(k, out);
                collect_in_term(v, out);
            }
        }
        Term::Range(a, b, c, _) => {
            collect_in_term(a, out);
            if let Some(x) = b {
                collect_in_term(x, out);
            }
            collect_in_term(c, out);
        }
        Term::Record { spread, fields, .. } => {
            if let Some(s) = spread {
                collect_in_term(s, out);
            }
            collect_in_field_inits(fields, out);
        }
        Term::Do { stmts, .. } => {
            for s in stmts {
                match s {
                    DoStmt::Bind { term, .. } | DoStmt::Expr { term, .. } => {
                        collect_in_term(term, out);
                    }
                    DoStmt::Using { term, close, .. } => {
                        collect_in_term(term, out);
                        if let Some(close) = close { collect_in_term(close, out); }
                    }
                    DoStmt::Let { decls, .. } => {
                        for d in decls {
                            collect_in_local(d, out);
                        }
                    }
                    DoStmt::Splice { body, .. } => collect_in_term(body, out),
                }
            }
        }
        Term::Handle(a, b, _) | Term::With { value: a, body: b, .. } => {
            collect_in_term(a, out);
            collect_in_term(b, out);
        }
        Term::TryCatch { body, arms, .. } => {
            collect_in_term(body, out);
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    collect_in_term(guard, out);
                }
                collect_in_term(&arm.body, out);
            }
        }
        Term::Handler(h) => {
            if let Some((_, rb)) = &h.ret_clause {
                collect_in_term(rb, out);
            }
            for c in &h.clauses {
                collect_in_term(&c.body, out);
            }
        }
        Term::TypeApp(head, _, _) => collect_in_term(head, out),
        Term::CapApply { head, supplies, .. } => {
            collect_in_term(head, out);
            for (_, v) in supplies {
                if let Some(tm) = v.as_term() {
                    collect_in_term(tm, out);
                }
            }
        }
        Term::QuoteBlock { body, .. } => match body {
            QuoteBody::Decls(ds) => {
                for d in ds {
                    collect_in_decl(d, out);
                }
            }
            QuoteBody::Value(tm) => collect_in_term(tm, out),
            QuoteBody::Type(_) | QuoteBody::Instance(_) => {}
        },
        Term::TableQuery { kind, .. } => match kind {
            TableQueryKind::Keyed(fields) => collect_in_field_inits(fields, out),
            TableQueryKind::LatticeIndex(keys) => {
                for k in keys {
                    collect_in_term(k, out);
                }
            }
        },
        Term::Narrow { value, witness, .. } => {
            collect_in_term(value, out);
            collect_in_term(witness, out);
        }
        Term::Var(..)
        | Term::Con(..)
        | Term::Int(..)
        | Term::Float(..)
        | Term::Str(..) | Term::Bytes(..)
        | Term::Char(..)
        | Term::Sym(..)
        | Term::Unit(..)
        | Term::Hole(..)
        | Term::SeqOp(..)
        | Term::MacroCall { .. }
        | Term::SpliceHole { .. } => {}
    }
}

fn collect_in_decl(d: &Decl, out: &mut Vec<ExtractedIsland>) {
    match d {
        Decl::Equation { eq, .. } => {
            for t in eq.terms() {
                collect_in_term(t, out);
            }
            for l in &eq.locals {
                collect_in_local(l, out);
            }
        }
        Decl::Signature(s) => {
            for eq in &s.defaults {
                for t in eq.terms() {
                    collect_in_term(t, out);
                }
                for l in &eq.locals {
                    collect_in_local(l, out);
                }
            }
        }
        Decl::Instance(inst) => {
            for eq in &inst.methods {
                for t in eq.terms() {
                    collect_in_term(t, out);
                }
                for l in &eq.locals {
                    collect_in_local(l, out);
                }
            }
        }
        Decl::Meta(md) => match md {
            MetaDecl::Rule { body, .. }
            | MetaDecl::Lint { body, .. }
            | MetaDecl::Test { body, .. } => collect_in_term(body, out),
            MetaDecl::FnEq { eq } => {
                for t in eq.terms() {
                    collect_in_term(t, out);
                }
                for l in &eq.locals {
                    collect_in_local(l, out);
                }
            }
            MetaDecl::Insert { table, rows, .. } => {
                collect_in_term(table, out);
                collect_in_term(rows, out);
            }
            _ => {}
        },
        Decl::Attributed { inner, .. } => collect_in_decl(inner, out),
        _ => {}
    }
}

/// Populate Step-1 `meta/syntax-islands` from parsed module declarations.
pub fn populate_syntax_islands_table(
    engine: &mut MetaEngine,
    source_decls_snap: &[(String, Vec<(Vec<ast::Attribute>, Decl)>)],
    embedded_modules: &HashSet<String>,
) {
    let Some(tid) = engine.registry.id_of("meta/syntax-islands") else {
        return;
    };
    for (module, flat) in source_decls_snap {
        if embedded_modules.contains(module) {
            continue;
        }
        let mut islands = Vec::new();
        for (_, d) in flat {
            collect_in_decl(d, &mut islands);
        }
        for isl in islands {
            let part_vals: Vec<MetaValue> = isl
                .parts
                .iter()
                .map(|(s, _)| MetaValue::String(s.clone()))
                .collect();
            let part_span_vals: Vec<MetaValue> = isl
                .parts
                .iter()
                .map(|(_, sp)| MetaValue::Span(sp.line(), sp.col()))
                .collect();
            let hole_count = isl.hole_spans.len() as u128;
            let hole_span_vals: Vec<MetaValue> = isl
                .hole_spans
                .iter()
                .map(|sp| MetaValue::Span(sp.line(), sp.col()))
                .collect();
            engine.insert_fact(
                tid,
                &[
                    MetaValue::Nat(isl.site_id),
                    MetaValue::String(isl.fn_name),
                    MetaValue::ModulePath(module.clone()),
                    MetaValue::String(isl.tag),
                    MetaValue::String(isl.tag_name),
                    MetaValue::List(part_vals),
                    MetaValue::List(part_span_vals),
                    MetaValue::Nat(hole_count),
                    MetaValue::List(hole_span_vals),
                    MetaValue::Span(isl.span.line(), isl.span.col()),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::{lex, Tok};

    #[test]
    fn sql_island_handles_pg_quotes_dollar_quotes_comments_and_holes() {
        let src = "\
q = sql!{
  SELECT 'active', 'C:\\', E'it\\'s {ok}', $$ {raw ${not_a_hole}} $$,
         /* {nested /* comment */ } */ u.\"email\"::citext -- {line comment}
  FROM users u
  WHERE u.email = ${target}
    AND u.role = ${'admin}
    AND u.meta = ${UserMeta { active = True }}
  LIMIT 1
}";
        let toks = lex(src).expect("sql syntax island should lex");
        let isl = toks
            .iter()
            .find_map(|t| match &t.tok {
                Tok::Island(x) => Some(x),
                _ => None,
            })
            .expect("expected Tok::Island");
        assert_eq!(isl.holes.len(), 3);
        assert_eq!(isl.parts.len(), 4);
        assert_eq!(isl.holes[0].0.trim(), "target");
        assert_eq!(isl.holes[1].0.trim(), "'admin");
        assert_eq!(isl.holes[2].0.trim(), "UserMeta { active = True }");
        assert!(isl.parts[0].0.contains("'active'"));
        assert!(isl.parts[0].0.contains("$$ {raw ${not_a_hole}} $$"));
        assert!(isl.parts[3].0.contains("LIMIT 1"));
    }

    #[test]
    fn fenced_and_backtick_islands_preserve_unbalanced_braces() {
        let src = "a = rx!#{ a{2,3} }# + sql`SELECT ${x + 1} AS v`";
        let toks = lex(src).expect("fenced and backtick islands should lex");
        let islands: Vec<&IslandLexeme> = toks
            .iter()
            .filter_map(|t| match &t.tok {
                Tok::Island(x) => Some(x),
                _ => None,
            })
            .collect();
        assert_eq!(islands.len(), 2);
        assert_eq!(islands[0].parts[0].0.trim(), "a{2,3}");
        assert_eq!(islands[1].holes.len(), 1);
        assert_eq!(islands[1].holes[0].0.trim(), "x + 1");
    }
}
