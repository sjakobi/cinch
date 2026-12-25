//! Layout pass: converts token streams with significant indentation into the
//! explicit `{`, `;`, `}` form the parser consumes.
//!
//! Rules (Draft 0.3):
//! - Leading `#![...]` inner attributes sit before the root block; if the first
//!   non-inner-attr token is `{`, the file uses an explicit SPJ `{ ; }` root
//!   block, otherwise an implicit layout block opens at that token's column.
//! - `where` is restricted solely to function-local blocks (`f x = ... where ...`);
//!   `where` on declaration or handler headers is rejected.
//! - `module <name>`, `signature`, `instance` (not `type instance`), `effect`,
//!   `prim`, `handler`, and inline `handle ... with <Eff>` use
//!   header-triggered blocks (`HeaderPending`): an explicit `{` (not an
//!   implicit type binder `{a}`) opens a `{ ; }` block; otherwise an indented
//!   following line opens an implicit block, and a non-indented line emits an
//!   empty `{ }`.
//! - `of`, `let`, `do` (skipping a same-line `(Provider)`), and
//!   `quote-decls`/`quote-type`/`quote-instance`/`quote-value` open layout
//!   blocks immediately unless followed by `{`.

use crate::lexer::{Span, Tok, Token};
use crate::{Error, Result};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Delim {
    Paren,
    Bracket,
    Brace,
}

enum Frame {
    /// An implicit block opened by `where`, `of`, `do`, `let`, `quote-*`,
    /// root items, or a `where`-less header; `is_let` marks blocks that `in`
    /// may close.
    Implicit { col: u32, is_let: bool },
    /// An explicit `(`, `[` or `{` shielding enclosing layout.
    Delim(Delim, u8),
}

struct HeaderPending {
    header_col: u32,
    base_delim_depth: usize,
    is_module: bool,
}

fn virtual_tok(tok: Tok, span: Span) -> Token {
    Token { tok, span, virtual_: true }
}

fn find_matching_rparen(tokens: &[Token], lparen_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (idx, t) in tokens.iter().enumerate().skip(lparen_idx) {
        match t.tok {
            Tok::LParen => depth += 1,
            Tok::RParen => {
                depth -= 1;
                if depth == 0 {
                    return Some(idx);
                }
            }
            Tok::Eof => return None,
            _ => {}
        }
    }
    None
}

/// Distinguish an implicit type binder (`{a}`, `{r: Region}`, `{f: Type -> Type}`)
/// inside a declaration header from an explicit SPJ `{ item ; ... }` body block.
fn is_implicit_binder_brace(tokens: &[Token], lbrace_idx: usize, header_col: u32) -> bool {
    let mut depth = 0usize;
    let mut close_idx = None;
    let mut has_stmt_punct = false;
    for (idx, t) in tokens.iter().enumerate().skip(lbrace_idx) {
        match t.tok {
            Tok::LBrace => depth += 1,
            Tok::RBrace => {
                depth -= 1;
                if depth == 0 {
                    close_idx = Some(idx);
                    break;
                }
            }
            Tok::Semicolon | Tok::Equals if depth == 1 => {
                has_stmt_punct = true;
            }
            Tok::Eof => return false,
            _ => {}
        }
    }
    if has_stmt_punct {
        return false;
    }
    let Some(close) = close_idx else {
        return false;
    };
    let close_line = tokens[close].span.line();
    let Some(next) = tokens.get(close + 1) else {
        return false;
    };
    if matches!(
        next.tok,
        Tok::Eof | Tok::Semicolon | Tok::RBrace | Tok::RParen | Tok::RBracket | Tok::Where
    ) {
        return false;
    }
    if next.span.line() == close_line {
        return true;
    }
    next.span.col() > header_col
}

/// Distinguish an indented header parameter/constraint group `(b: a)` or `(Eq a) =>`
/// from a body item starting with an operator `(+) : ...`.
fn is_header_param_paren(tokens: &[Token], lparen_idx: usize) -> bool {
    let Some(close_idx) = find_matching_rparen(tokens, lparen_idx) else {
        return false;
    };
    if close_idx == lparen_idx + 2 && matches!(tokens[lparen_idx + 1].tok, Tok::Op(_)) {
        return false;
    }
    let mut depth = 0usize;
    for t in &tokens[lparen_idx + 1..close_idx] {
        match t.tok {
            Tok::LParen | Tok::LBracket | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RBrace => depth = depth.saturating_sub(1),
            Tok::Colon if depth == 0 => return true,
            _ => {}
        }
    }
    tokens
        .get(close_idx + 1)
        .is_some_and(|t| t.tok == Tok::Darrow)
}

fn is_effect_path_at(tokens: &[Token], mut idx: usize) -> bool {
    while matches!(tokens.get(idx).map(|t| &t.tok), Some(Tok::VarId(_)))
        && matches!(tokens.get(idx + 1).map(|t| &t.tok), Some(Tok::QualSlash))
    {
        idx += 2;
    }
    matches!(tokens.get(idx).map(|t| &t.tok), Some(Tok::ConId(_)))
}

fn is_inline_handle_with(tokens: &[Token], start: usize, handle_col: u32) -> bool {
    let with_line = tokens[start - 1].span.line();
    let mut k = start;
    while matches!(tokens.get(k).map(|t| &t.tok), Some(Tok::VarId(_)))
        && matches!(tokens.get(k + 1).map(|t| &t.tok), Some(Tok::QualSlash))
    {
        k += 2;
    }
    if !matches!(tokens.get(k).map(|t| &t.tok), Some(Tok::ConId(_))) {
        return false;
    }
    k += 1;
    // Skip optional single argument on the `with` line (region/type atom).
    if let Some(t) = tokens.get(k) {
        if t.span.line() == with_line {
            match &t.tok {
                Tok::VarId(_) | Tok::ConId(_) => {
                    k += 1;
                    while matches!(tokens.get(k).map(|x| &x.tok), Some(Tok::QualSlash))
                        && matches!(
                            tokens.get(k + 1).map(|x| &x.tok),
                            Some(Tok::VarId(_) | Tok::ConId(_))
                        )
                    {
                        k += 2;
                    }
                }
                Tok::LParen => {
                    if let Some(end) = find_matching_rparen(tokens, k) {
                        k = end + 1;
                    }
                }
                _ => {}
            }
        }
    }
    let Some(next) = tokens.get(k) else {
        return false;
    };
    if next.tok == Tok::LBrace {
        // Explicit `{ ... }`: distinguish handler clauses (`->`) from record literals (`=`).
        let mut depth = 0usize;
        for t in &tokens[k..] {
            match t.tok {
                Tok::LBrace => depth += 1,
                Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return false;
                    }
                }
                Tok::Semicolon if depth == 1 => return false,
                Tok::Equals if depth == 1 => return false,
                Tok::Arrow if depth == 1 => return true,
                Tok::Eof => return false,
                _ => {}
            }
        }
        return false;
    }
    if next.span.line() > with_line && next.span.col() > handle_col {
        if next.tok == Tok::Return {
            return true;
        }
        if matches!(next.tok, Tok::VarId(_) | Tok::LParen) {
            let line = next.span.line();
            for t in &tokens[k + 1..] {
                if t.span.line() != line {
                    break;
                }
                match t.tok {
                    Tok::Arrow => return true,
                    Tok::Equals | Tok::Semicolon | Tok::RBrace | Tok::In | Tok::Eof => return false,
                    _ => {}
                }
            }
        }
    }
    false
}

/// Insert virtual `{`, `;`, `}` tokens.
pub fn layout(tokens: Vec<Token>) -> Result<Vec<Token>> {
    layout_inner(tokens, true).map(|(out, _)| out)
}

/// Insert virtual `{`, `;`, `}` tokens and report whether an implicit
/// layout block or `where`-less header remains open at EOF (used by the REPL).
pub(crate) fn layout_with_open_state(tokens: Vec<Token>) -> Result<(Vec<Token>, bool)> {
    layout_inner(tokens, true)
}

/// Insert virtual `{`, `;`, `}` tokens for inner expression blocks (`let`,
/// `case`, `do`, `handle`) without wrapping the root token stream in `{ ... }`.
pub fn layout_expr(tokens: Vec<Token>) -> Result<Vec<Token>> {
    layout_inner(tokens, false).map(|(out, _)| out)
}

fn layout_inner(tokens: Vec<Token>, root_block: bool) -> Result<(Vec<Token>, bool)> {
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut stack: Vec<Frame> = Vec::new();
    let mut pending: Option<(Span, bool)> = None;
    let mut header_pending: Option<HeaderPending> = None;
    let mut do_provider_end: Option<(usize, Span)> = None;
    let mut prev: Option<Span> = None;
    let mut prev_tok: Option<Tok> = None;
    let mut last_word_pos: Option<(String, Span)> = None;
    let mut with_paren_pending = false;
    let mut explicit_in_pending = false;
    let mut handle_stack: Vec<(usize, u32)> = Vec::new();
    let mut try_stack: Vec<(usize, u32)> = Vec::new();
    let mut at_root = root_block;
    let mut open_at_eof = false;

    for (idx, tok) in tokens.iter().cloned().enumerate() {
        let span = tok.span;
        let mut check = true;

        if at_root {
            if matches!(tok.tok, Tok::InnerAttr { .. }) {
                out.push(tok);
                continue;
            }
            at_root = false;
            if tok.tok == Tok::Eof {
                out.push(virtual_tok(Tok::LBrace, span));
                out.push(virtual_tok(Tok::RBrace, span));
                out.push(tok);
                return Ok((out, false));
            } else if tok.tok == Tok::LBrace {
                out.push(tok);
                stack.push(Frame::Delim(Delim::Brace, 0));
                prev = Some(span);
                prev_tok = Some(Tok::LBrace);
                continue;
            } else {
                stack.push(Frame::Implicit { col: span.col(), is_let: false });
                out.push(virtual_tok(Tok::LBrace, span));
                check = false;
            }
        }

        if tok.tok == Tok::Eof {
            let root_len = usize::from(root_block);
            open_at_eof = stack.len() > root_len
                || pending.is_some()
                || header_pending.is_some()
                || do_provider_end.is_some()
                || !handle_stack.is_empty()
                || !try_stack.is_empty();
        }

        // Check `HeaderPending` before `with_paren_pending` / delimiter handling.
        if let Some(hp) = header_pending.take() {
            if stack.len() == hp.base_delim_depth {
                if tok.tok == Tok::Where {
                    return Err(Error::at(
                        span,
                        "Draft 0.3 removed `where` from declaration and handler headers; indent the body block directly or use `{ ... }`",
                    ));
                }
                if tok.tok == Tok::LBrace {
                    if hp.is_module || !is_implicit_binder_brace(&tokens, idx, hp.header_col) {
                        out.push(tok);
                        stack.push(Frame::Delim(Delim::Brace, 0));
                        prev = Some(span);
                        prev_tok = Some(Tok::LBrace);
                        continue;
                    }
                    // Implicit binder `{a}` inside header: keep `header_pending`.
                    header_pending = Some(hp);
                } else if matches!(
                    tok.tok,
                    Tok::Eof | Tok::RParen | Tok::RBracket | Tok::RBrace | Tok::Semicolon
                ) {
                    // Bodyless header before EOF / closing delim / `;`.
                    out.push(virtual_tok(Tok::LBrace, span));
                    out.push(virtual_tok(Tok::RBrace, span));
                } else if prev.is_some_and(|p| span.line() != p.line())
                    && !matches!(
                        prev_tok,
                        Some(Tok::Colon | Tok::Darrow | Tok::Arrow | Tok::Comma)
                    )
                {
                    if span.col() > hp.header_col
                        && tok.tok == Tok::LParen
                        && is_header_param_paren(&tokens, idx)
                    {
                        header_pending = Some(hp);
                    } else if span.col() > hp.header_col {
                        if let Some(Frame::Implicit { col, .. }) = stack.last() {
                            if span.col() <= *col {
                                return Err(Error::at(
                                    span,
                                    format!(
                                        "layout block must indent farther than its enclosing block at column {col}, but this one starts at column {}",
                                        span.col()
                                    ),
                                ));
                            }
                        }
                        stack.push(Frame::Implicit { col: span.col(), is_let: false });
                        out.push(virtual_tok(Tok::LBrace, span));
                        check = false;
                    } else {
                        // Bodyless header before next outer declaration.
                        out.push(virtual_tok(Tok::LBrace, span));
                        out.push(virtual_tok(Tok::RBrace, span));
                    }
                } else {
                    header_pending = Some(hp);
                }
            } else {
                header_pending = Some(hp);
            }
        }

        let with_group_open =
            std::mem::replace(&mut with_paren_pending, false) && tok.tok == Tok::LParen;
        let explicit_in = std::mem::replace(&mut explicit_in_pending, false);

        if let Some((kw_span, is_let)) = pending.take() {
            if tok.tok == Tok::Eof {
                out.push(virtual_tok(Tok::LBrace, span));
                out.push(virtual_tok(Tok::RBrace, span));
            } else if tok.tok == Tok::LBrace {
                out.push(tok);
                stack.push(Frame::Delim(Delim::Brace, if is_let { 3 } else { 0 }));
                prev = Some(span);
                prev_tok = Some(Tok::LBrace);
                continue;
            } else {
                if span.line() != kw_span.line() || span.col() < kw_span.col() {
                    if let Some(Frame::Implicit { col, .. }) = stack.last() {
                        if span.col() <= *col {
                            return Err(Error::at(
                                span,
                                format!(
                                    "layout block must indent farther than its enclosing block at column {col}, but this one starts at column {}",
                                    span.col()
                                ),
                            ));
                        }
                    }
                }
                stack.push(Frame::Implicit { col: span.col(), is_let });
                out.push(virtual_tok(Tok::LBrace, span));
                check = false;
            }
        }

        let prev_was_qual_or_dot = matches!(
            prev_tok,
            Some(Tok::QualSlash | Tok::ProjDot | Tok::OpticDot)
        );
        let is_field_punct_next = matches!(
            tokens.get(idx + 1).map(|t| &t.tok),
            Some(Tok::Colon | Tok::Equals | Tok::Comma | Tok::RBrace | Tok::ProjDot)
        );
        let is_field_keyword = prev_was_qual_or_dot || is_field_punct_next;

        match tok.tok {
            Tok::Eof => {
                while let Some(Frame::Implicit { .. }) = stack.last() {
                    stack.pop();
                    out.push(virtual_tok(Tok::RBrace, span));
                }
                out.push(tok);
                return Ok((out, open_at_eof));
            }
            Tok::RParen | Tok::RBracket | Tok::RBrace => {
                while matches!(stack.last(), Some(Frame::Implicit { .. })) {
                    stack.pop();
                    out.push(virtual_tok(Tok::RBrace, span));
                }
                let want = match tok.tok {
                    Tok::RParen => Delim::Paren,
                    Tok::RBracket => Delim::Bracket,
                    _ => Delim::Brace,
                };
                let (got, delimiter_flag) = match stack.pop() {
                    Some(Frame::Delim(d, w)) => (d, w),
                    _ => return Err(Error::at(span, "mismatched closing delimiter")),
                };
                if got != want {
                    return Err(Error::at(span, "mismatched closing delimiter"));
                }
                while handle_stack.last().is_some_and(|(d, _)| *d > stack.len()) {
                    handle_stack.pop();
                }
                while try_stack.last().is_some_and(|(d, _)| *d > stack.len()) {
                    try_stack.pop();
                }
                if matches!(delimiter_flag, 2 | 3) {
                    explicit_in_pending = true;
                }
                let finished_do_provider = do_provider_end
                    .as_ref()
                    .is_some_and(|(close_idx, _)| *close_idx == idx);
                out.push(tok);
                if finished_do_provider {
                    let (_, do_span) = do_provider_end.take().unwrap();
                    pending = Some((do_span, false));
                }
                prev = Some(span);
                prev_tok = Some(out.last().unwrap().tok.clone());
                continue;
            }
            Tok::In if explicit_in && !is_field_keyword => {
                out.push(tok);
                prev = Some(span);
                prev_tok = Some(Tok::In);
                continue;
            }
            Tok::In if !is_field_keyword => {
                let mut let_at = None;
                let mut crossed_delim = false;
                for (i, f) in stack.iter().enumerate().rev() {
                    match f {
                        Frame::Delim(_, _) => {
                            crossed_delim = true;
                            break;
                        }
                        Frame::Implicit { is_let: true, .. } => {
                            let_at = Some(i);
                            break;
                        }
                        Frame::Implicit { .. } => {}
                    }
                }
                let Some(let_at) = let_at else {
                    return Err(Error::at(
                        span,
                        if crossed_delim {
                            "`in` must not cross an unmatched explicit delimiter (a declaration named `in` is written `(in)`)"
                        } else {
                            "`in` has no matching implicit `let` block (a declaration named `in` is written `(in)`)"
                        },
                    ));
                };
                while stack.len() > let_at {
                    stack.pop();
                    out.push(virtual_tok(Tok::RBrace, span));
                }
                out.push(tok);
                prev = Some(span);
                prev_tok = Some(Tok::In);
                continue;
            }
            Tok::Try => {
                if check && prev.is_some_and(|p| span.line() != p.line()) {
                    while let Some(Frame::Implicit { col, .. }) = stack.last() {
                        if span.col() < *col {
                            stack.pop();
                            out.push(virtual_tok(Tok::RBrace, span));
                        } else {
                            break;
                        }
                    }
                }
                let enclosing_col = stack
                    .iter()
                    .rev()
                    .find_map(|f| match f {
                        Frame::Implicit { col, .. } => Some(*col),
                        _ => None,
                    })
                    .unwrap_or(0);
                try_stack.push((stack.len(), enclosing_col));
            }
            Tok::Catch => {
                let Some((depth, _)) = try_stack.pop() else {
                    return Err(Error::at(span, "`catch` without a matching `try`. Use `try-result` to return a Result"));
                };
                if span.col() == 1 {
                    return Err(Error::at(span, "indent `catch` inside the enclosing equation"));
                }
                while stack.len() > depth {
                    match stack.last() {
                        Some(Frame::Implicit { .. }) => {
                            stack.pop();
                            out.push(virtual_tok(Tok::RBrace, span));
                        }
                        _ => {
                            return Err(Error::at(
                                span,
                                "`catch` cannot close an explicit delimiter opened inside `try`",
                            ));
                        }
                    }
                }
                check = false;
            }
            Tok::Handle => {
                if check && prev.is_some_and(|p| span.line() != p.line()) {
                    while let Some(Frame::Implicit { col, .. }) = stack.last() {
                        if span.col() < *col {
                            stack.pop();
                            out.push(virtual_tok(Tok::RBrace, span));
                        } else {
                            break;
                        }
                    }
                }
                let enclosing_col = stack
                    .iter()
                    .rev()
                    .find_map(|f| match f {
                        Frame::Implicit { col, .. } => Some(*col),
                        _ => None,
                    })
                    .unwrap_or(0);
                handle_stack.push((stack.len(), enclosing_col));
            }
            Tok::With if !is_field_keyword => {
                if check && prev.is_some_and(|p| span.line() != p.line()) {
                    while let Some(Frame::Implicit { col, .. }) = stack.last() {
                        if span.col() < *col {
                            stack.pop();
                            out.push(virtual_tok(Tok::RBrace, span));
                        } else {
                            break;
                        }
                    }
                }
                if handle_stack.last().is_some_and(|(d, _)| *d == stack.len()) {
                    let (_, enclosing_col) = handle_stack.pop().unwrap();
                    if is_inline_handle_with(&tokens, idx + 1, enclosing_col) {
                        header_pending = Some(HeaderPending {
                            header_col: enclosing_col,
                            base_delim_depth: stack.len(),
                            is_module: false,
                        });
                    }
                } else {
                    with_paren_pending = true;
                }
            }
            Tok::Equals => {
                if let Some(Frame::Delim(_, m)) = stack.last_mut() {
                    if *m == 1 {
                        *m = 2;
                    }
                }
            }
            Tok::VarId(ref s) if s == "via" => {
                if let Some(Frame::Delim(_, m)) = stack.last_mut() {
                    if *m == 1 {
                        *m = 2;
                    }
                }
            }
            _ => {}
        }

        if check {
            if let Some(p) = prev {
                if span.line() != p.line() {
                    while let Some(Frame::Implicit { col, .. }) = stack.last() {
                        if span.col() < *col {
                            stack.pop();
                            out.push(virtual_tok(Tok::RBrace, span));
                        } else {
                            break;
                        }
                    }
                    if let Some(Frame::Implicit { col, .. }) = stack.last() {
                        if span.col() == *col {
                            out.push(virtual_tok(Tok::Semicolon, span));
                        }
                    }
                }
            }
        }

        let at_decl_boundary = matches!(
            out.last().map(|t| &t.tok),
            Some(Tok::LBrace | Tok::Semicolon | Tok::Attr { .. } | Tok::InnerAttr { .. })
        );

        let is_do = tok.tok == Tok::Do && !prev_was_qual_or_dot;
        let is_quote_block = matches!(
            &tok.tok,
            Tok::VarId(s)
                if !is_field_keyword
                    && matches!(
                        s.as_str(),
                        "quote-decls" | "quote-type" | "quote-instance" | "quote-value"
                    )
        );
        let opens_layout = (matches!(tok.tok, Tok::Where | Tok::Of) && !is_field_keyword)
            || tok.tok == Tok::Let
            || is_quote_block;
        let is_open_delim = matches!(tok.tok, Tok::LParen | Tok::LBracket | Tok::LBrace);

        // Header-triggered blocks (where-less Draft 0.3 headers).
        let enters_header = if header_pending.is_none() && !opens_layout && !is_do {
            match &tok.tok {
                Tok::Module
                    if at_decl_boundary
                        && !matches!(prev_tok, Some(Tok::Export))
                        && !is_field_punct_next
                        && !matches!(tokens.get(idx + 1).map(|t| &t.tok), Some(Tok::LParen)) =>
                {
                    Some((span.col(), true))
                }
                Tok::Signature if !is_field_keyword => {
                    Some((span.col(), false))
                }
                Tok::Instance
                    if !is_field_keyword && !matches!(prev_tok, Some(Tok::TypeKw)) =>
                {
                    let mut hcol = match &last_word_pos {
                        Some((w, w_span)) if (w == "named" || w == "resolve") && w_span.line() == span.line() => {
                            w_span.col()
                        }
                        _ => span.col(),
                    };
                    // `named resolve instance`: the header column is `named`.
                    let mut back = idx;
                    while back > 0 {
                        let t = &tokens[back - 1];
                        if t.span.line() != span.line() { break; }
                        if matches!(&t.tok, Tok::VarId(w) if w == "named") { hcol = t.span.col(); }
                        back -= 1;
                    }
                    Some((hcol, false))
                }
                Tok::Effect if !is_field_keyword => {
                    Some((span.col(), false))
                }
                Tok::Prim if !is_field_keyword => {
                    let hcol = match &last_word_pos {
                        Some((w, w_span)) if w == "unsafe" && w_span.line() == span.line() => {
                            w_span.col()
                        }
                        _ => span.col(),
                    };
                    Some((hcol, false))
                }
                Tok::VarId(s)
                    if s == "handler"
                        && !prev_was_qual_or_dot
                        && is_effect_path_at(&tokens, idx + 1) =>
                {
                    let enclosing_col = stack
                        .iter()
                        .rev()
                        .find_map(|f| match f {
                            Frame::Implicit { col, .. } => Some(*col),
                            _ => None,
                        })
                        .unwrap_or(0);
                    Some((enclosing_col, false))
                }
                _ => None,
            }
        } else {
            None
        };

        let tok_kind = tok.tok.clone();
        out.push(tok);

        if let Some((header_col, is_module)) = enters_header {
            header_pending = Some(HeaderPending {
                header_col,
                base_delim_depth: stack.len(),
                is_module,
            });
        } else if is_do {
            let has_same_line_provider = tokens
                .get(idx + 1)
                .is_some_and(|next| next.tok == Tok::LParen && next.span.line() == span.line());
            if has_same_line_provider {
                if let Some(close_idx) = find_matching_rparen(&tokens, idx + 1) {
                    do_provider_end = Some((close_idx, span));
                } else {
                    pending = Some((span, false));
                }
            } else {
                pending = Some((span, false));
            }
        } else if opens_layout {
            pending = Some((span, tok_kind == Tok::Let));
        } else if matches!(tok_kind, Tok::Try | Tok::Catch) {
            pending = Some((span, false));
        } else if is_open_delim {
            let d = match tok_kind {
                Tok::LParen => Delim::Paren,
                Tok::LBracket => Delim::Bracket,
                _ => Delim::Brace,
            };
            stack.push(Frame::Delim(d, if with_group_open { 1 } else { 0 }));
        }

        match &tok_kind {
            Tok::VarId(w) => last_word_pos = Some((w.clone(), span)),
            _ => last_word_pos = None,
        }
        prev = Some(span);
        prev_tok = Some(tok_kind);
    }
    let root_len = usize::from(root_block);
    let open_layout = stack.len() > root_len
        || pending.is_some()
        || header_pending.is_some()
        || do_provider_end.is_some()
        || !handle_stack.is_empty()
        || !try_stack.is_empty();
    Ok((out, open_layout))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Tok> {
        let toks = crate::lexer::lex(src).expect("lex");
        layout(toks).expect("layout").into_iter().map(|t| t.tok).collect()
    }

    /// Run layout over a token stream built directly, for tests that pin
    /// layout's contract independently of the lexer's surface tokens.
    fn kinds_of(toks: &[Tok]) -> Vec<Tok> {
        let toks: Vec<Token> = toks
            .iter()
            .map(|t| Token {
                tok: t.clone(),
                span: Span::new(1, 1),
                virtual_: false,
            })
            .collect();
        layout(toks).expect("layout").into_iter().map(|t| t.tok).collect()
    }

    fn layout_err(src: &str) -> Option<crate::Error> {
        match crate::lexer::lex(src) {
            Err(e) => Some(e),
            Ok(toks) => layout(toks).err(),
        }
    }

    #[test]
    fn equal_indent_separates_lower_indent_closes() {
        assert_eq!(
            kinds(crate::cinch_corpus::source("src_layout", "equal_indent_separates_lower_indent_closes")),
            vec![
                Tok::LBrace,
                Tok::Signature,
                Tok::ConId("Eq".into()),
                Tok::VarId("a".into()),
                Tok::LBrace,
                Tok::VarId("eq".into()),
                Tok::Colon,
                Tok::VarId("a".into()),
                Tok::Arrow,
                Tok::VarId("a".into()),
                Tok::Arrow,
                Tok::ConId("Bool".into()),
                Tok::Semicolon,
                Tok::VarId("ne".into()),
                Tok::Colon,
                Tok::VarId("a".into()),
                Tok::Arrow,
                Tok::VarId("a".into()),
                Tok::Arrow,
                Tok::ConId("Bool".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn greater_indent_continues_the_item() {
        assert_eq!(
            kinds("a = 1\n  + 2\nb = 3\n"),
            vec![
                Tok::LBrace,
                Tok::VarId("a".into()),
                Tok::Equals,
                Tok::Int("1".to_string()),
                Tok::Op("+".into()),
                Tok::Int("2".to_string()),
                Tok::Semicolon,
                Tok::VarId("b".into()),
                Tok::Equals,
                Tok::Int("3".to_string()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn nested_blocks_close_on_outdent() {
        assert_eq!(
            kinds("case x of\n  A -> case y of\n    B -> 1\n    C -> 2\n  D -> 3\n"),
            vec![
                Tok::LBrace,
                Tok::Case,
                Tok::VarId("x".into()),
                Tok::Of,
                Tok::LBrace,
                Tok::ConId("A".into()),
                Tok::Arrow,
                Tok::Case,
                Tok::VarId("y".into()),
                Tok::Of,
                Tok::LBrace,
                Tok::ConId("B".into()),
                Tok::Arrow,
                Tok::Int("1".to_string()),
                Tok::Semicolon,
                Tok::ConId("C".into()),
                Tok::Arrow,
                Tok::Int("2".to_string()),
                Tok::RBrace,
                Tok::Semicolon,
                Tok::ConId("D".into()),
                Tok::Arrow,
                Tok::Int("3".to_string()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn in_closes_let_block_on_one_line() {
        assert_eq!(
            kinds("let x = 1 in x"),
            vec![
                Tok::LBrace,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Int("1".to_string()),
                Tok::RBrace,
                Tok::In,
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn in_closes_let_block_across_lines() {
        assert_eq!(
            kinds("let x = 1\n    y = 2\n  in x"),
            vec![
                Tok::LBrace,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Int("1".to_string()),
                Tok::Semicolon,
                Tok::VarId("y".into()),
                Tok::Equals,
                Tok::Int("2".to_string()),
                Tok::RBrace,
                Tok::In,
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn in_closes_nested_blocks_above_let() {
        assert_eq!(
            kinds("let x = case y of\n      A -> 1\n  in x"),
            vec![
                Tok::LBrace,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Case,
                Tok::VarId("y".into()),
                Tok::Of,
                Tok::LBrace,
                Tok::ConId("A".into()),
                Tok::Arrow,
                Tok::Int("1".to_string()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::In,
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn explicit_braces_supply_the_block_verbatim() {
        assert_eq!(
            kinds("module sub {\n  a = 1; b = 2 }"),
            vec![
                Tok::LBrace,
                Tok::Module,
                Tok::VarId("sub".into()),
                Tok::LBrace,
                Tok::VarId("a".into()),
                Tok::Equals,
                Tok::Int("1".to_string()),
                Tok::Semicolon,
                Tok::VarId("b".into()),
                Tok::Equals,
                Tok::Int("2".to_string()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn explicit_delimiters_shield_enclosing_layout() {
        assert_eq!(
            kinds(crate::cinch_corpus::source("src_layout", "explicit_delimiters_shield_enclosing_layout")),
            vec![
                Tok::LBrace,
                Tok::Module,
                Tok::VarId("m".into()),
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::LParen,
                Tok::VarId("g".into()),
                Tok::VarId("h".into()),
                Tok::RParen,
                Tok::Semicolon,
                Tok::VarId("i".into()),
                Tok::Equals,
                Tok::Int("2".to_string()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn closing_delimiter_closes_inner_implicit_blocks() {
        assert_eq!(
            kinds("f (case x of\n  A -> 1)"),
            vec![
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::LParen,
                Tok::Case,
                Tok::VarId("x".into()),
                Tok::Of,
                Tok::LBrace,
                Tok::ConId("A".into()),
                Tok::Arrow,
                Tok::Int("1".to_string()),
                Tok::RBrace,
                Tok::RParen,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn do_block_with_let_statement_closes_by_indentation() {
        assert_eq!(
            kinds("do\n  let x = 1\n  f x"),
            vec![
                Tok::LBrace,
                Tok::Do,
                Tok::LBrace,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Int("1".to_string()),
                Tok::RBrace,
                Tok::Semicolon,
                Tok::VarId("f".into()),
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn eof_closes_all_implicit_blocks() {
        assert_eq!(
            kinds(crate::cinch_corpus::source("src_layout", "eof_closes_all_implicit_blocks")),
            vec![
                Tok::LBrace,
                Tok::Module,
                Tok::VarId("m".into()),
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Int("1".to_string()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn empty_block_after_where_at_eof() {
        assert_eq!(
            kinds("f = x where"),
            vec![
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::VarId("x".into()),
                Tok::Where,
                Tok::LBrace,
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn in_must_not_cross_an_explicit_delimiter() {
        let e = layout_err("let x = (1 in 2)").expect("error");
        assert!(e.message.contains("must not cross"), "{e}");
    }

    #[test]
    fn explicit_let_in_preserves_the_enclosing_implicit_let() {
        let tokens = kinds("let x = let { y = 1 } in y in x");
        let closes = tokens
            .windows(2)
            .filter(|pair| pair[0] == Tok::RBrace && pair[1] == Tok::In)
            .count();
        assert_eq!(closes, 2);
        assert!(layout_err("let { x = 1 } y in x").is_some());
    }

    #[test]
    fn in_without_let_block_is_an_error() {
        let e = layout_err("f = 1 in 2").expect("error");
        assert!(e.message.contains("no matching implicit `let`"), "{e}");
    }

    #[test]
    fn implicit_block_must_indent_farther() {
        let e = layout_err(crate::cinch_corpus::source("src_layout", "implicit_block_must_indent_farther")).expect("error");
        assert!(e.message.contains("must indent farther"), "{e}");
    }

    #[test]
    fn mismatched_delimiter_is_an_error() {
        assert!(layout_err("f = (a]").is_some());
    }

    #[test]
    fn tabs_rejected_by_the_lexer_before_layout() {
        let e = layout_err("f\n\tfoo = 1").expect("error");
        assert!(e.message.contains("tabs"), "{e}");
    }

    #[test]
    fn inserted_tokens_are_marked_virtual() {
        let toks = crate::lexer::lex(crate::cinch_corpus::source("src_layout", "inserted_tokens_are_marked_virtual")).unwrap();
        let out = layout(toks).unwrap();
        let virt: Vec<Tok> = out
            .iter()
            .filter(|t| t.virtual_)
            .map(|t| t.tok.clone())
            .collect();
        assert_eq!(
            virt,
            vec![
                Tok::LBrace,
                Tok::LBrace,
                Tok::Semicolon,
                Tok::RBrace,
                Tok::RBrace
            ]
        );
    }

    #[test]
    fn with_clause_in_passes_through() {
        let stream = vec![
            Tok::With,
            Tok::LParen,
            Tok::VarId("io".into()),
            Tok::Equals,
            Tok::Int("1".to_string()),
            Tok::RParen,
            Tok::In,
            Tok::Int("2".to_string()),
            Tok::Eof,
        ];
        let mut expected = vec![Tok::LBrace];
        expected.extend(stream.iter().take(stream.len() - 1).cloned());
        expected.push(Tok::RBrace);
        expected.push(Tok::Eof);
        assert_eq!(kinds_of(&stream), expected);
    }

    #[test]
    fn with_clause_and_let_interleave_by_nesting() {
        let stream = vec![
            Tok::Let,
            Tok::VarId("x".into()),
            Tok::Equals,
            Tok::With,
            Tok::LParen,
            Tok::VarId("io".into()),
            Tok::Equals,
            Tok::Int("1".to_string()),
            Tok::RParen,
            Tok::In,
            Tok::VarId("x".into()),
            Tok::In,
            Tok::VarId("y".into()),
            Tok::Eof,
        ];
        assert_eq!(
            kinds_of(&stream),
            vec![
                Tok::LBrace,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::With,
                Tok::LParen,
                Tok::VarId("io".into()),
                Tok::Equals,
                Tok::Int("1".to_string()),
                Tok::RParen,
                Tok::In,
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::In,
                Tok::VarId("y".into()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn nested_supply_clauses_match_in_order() {
        let stream = vec![
            Tok::With,
            Tok::LParen,
            Tok::VarId("io".into()),
            Tok::Equals,
            Tok::With,
            Tok::LParen,
            Tok::VarId("j".into()),
            Tok::Equals,
            Tok::Int("1".to_string()),
            Tok::RParen,
            Tok::In,
            Tok::VarId("f".into()),
            Tok::RParen,
            Tok::In,
            Tok::VarId("g".into()),
            Tok::Eof,
        ];
        let mut expected = vec![Tok::LBrace];
        expected.extend(stream.iter().take(stream.len() - 1).cloned());
        expected.push(Tok::RBrace);
        expected.push(Tok::Eof);
        assert_eq!(kinds_of(&stream), expected);
    }

    #[test]
    fn handler_with_operand_does_not_take_the_lets_in() {
        assert_eq!(
            kinds("let x = handle e with h in x"),
            vec![
                Tok::LBrace,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Handle,
                Tok::VarId("e".into()),
                Tok::With,
                Tok::VarId("h".into()),
                Tok::RBrace,
                Tok::In,
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
        // A record-valued handler expression `handle e with Cfg { a = 1 }` also stays an expression.
        assert_eq!(
            kinds("let x = handle e with Cfg { a = 1 } in x"),
            vec![
                Tok::LBrace,
                Tok::Let,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::Equals,
                Tok::Handle,
                Tok::VarId("e".into()),
                Tok::With,
                Tok::ConId("Cfg".into()),
                Tok::LBrace,
                Tok::VarId("a".into()),
                Tok::Equals,
                Tok::Int("1".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::In,
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::Eof
            ]
        );
    }

    #[test]
    fn inner_attrs_precede_root_block_and_explicit_root_braces_work() {
        let toks = kinds("#![deny-warnings]\nf = 1\ng = 2\n");
        assert_eq!(
            toks,
            vec![
                Tok::InnerAttr { name: "deny-warnings".into(), args: None },
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::Int("1".into()),
                Tok::Semicolon,
                Tok::VarId("g".into()),
                Tok::Equals,
                Tok::Int("2".into()),
                Tok::RBrace,
                Tok::Eof,
            ]
        );

        let explicit = kinds("#![inline] { f = 1; g = 2 }");
        assert_eq!(
            explicit,
            vec![
                Tok::InnerAttr { name: "inline".into(), args: None },
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::Int("1".into()),
                Tok::Semicolon,
                Tok::VarId("g".into()),
                Tok::Equals,
                Tok::Int("2".into()),
                Tok::RBrace,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn root_module_params_versus_nested_module_block() {
        let root_params = kinds(crate::cinch_corpus::source("src_layout", "root_module_params_versus_nested_module_block"));
        assert_eq!(
            root_params,
            vec![
                Tok::LBrace,
                Tok::Module,
                Tok::LParen,
                Tok::VarId("x".into()),
                Tok::Colon,
                Tok::ConId("Int".into()),
                Tok::RParen,
                Tok::Semicolon,
                Tok::Import,
                Tok::VarId("data".into()),
                Tok::QualSlash,
                Tok::VarId("list".into()),
                Tok::Semicolon,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::Int("1".into()),
                Tok::RBrace,
                Tok::Eof,
            ]
        );

        let nested = kinds("module sub (x: Int)\n  f = x\ng = 1");
        assert_eq!(
            nested,
            vec![
                Tok::LBrace,
                Tok::Module,
                Tok::VarId("sub".into()),
                Tok::LParen,
                Tok::VarId("x".into()),
                Tok::Colon,
                Tok::ConId("Int".into()),
                Tok::RParen,
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::Semicolon,
                Tok::VarId("g".into()),
                Tok::Equals,
                Tok::Int("1".into()),
                Tok::RBrace,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn where_rejected_on_declaration_headers_and_allowed_locally() {
        for bad in [
            crate::cinch_corpus::source("src_layout", "where_rejected_on_declaration_headers_and_allowed_locally"),
            crate::cinch_corpus::source("src_layout", "where_rejected_on_declaration_headers_and_allowed_locally_2"),
            "instance Eq Int where\n  eq x y = True",
            crate::cinch_corpus::source("src_layout", "where_rejected_on_declaration_headers_and_allowed_locally_3"),
            "prim add: Int -> Int where\n  llvm { }",
        ] {
            let e = layout_err(bad).expect("where on header should be rejected");
            assert!(e.message.contains("Draft 0.3 removed `where`"), "{e}");
        }
        assert!(layout_err("f x = y\n  where\n    y = x").is_none());
    }

    #[test]
    fn do_provider_skip_and_next_line_tuple_bind() {
        let with_provider = kinds("do (Result)\n  x <-? y\n  Ok x");
        assert_eq!(
            with_provider,
            vec![
                Tok::LBrace,
                Tok::Do,
                Tok::LParen,
                Tok::ConId("Result".into()),
                Tok::RParen,
                Tok::LBrace,
                Tok::VarId("x".into()),
                Tok::LArrowOpt,
                Tok::VarId("y".into()),
                Tok::Semicolon,
                Tok::ConId("Ok".into()),
                Tok::VarId("x".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof,
            ]
        );

        let next_line_tuple = kinds("do\n  (a, b) <- pair\n  pure a");
        assert_eq!(
            next_line_tuple,
            vec![
                Tok::LBrace,
                Tok::Do,
                Tok::LBrace,
                Tok::LParen,
                Tok::VarId("a".into()),
                Tok::Comma,
                Tok::VarId("b".into()),
                Tok::RParen,
                Tok::LArrow,
                Tok::VarId("pair".into()),
                Tok::Semicolon,
                Tok::VarId("pure".into()),
                Tok::VarId("a".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn inline_handle_and_implicit_binder_in_signature_header() {
        let inline_h = kinds("handle body with Throw e\n  return x -> Ok x\n  throw err -> Err err");
        assert_eq!(
            inline_h,
            vec![
                Tok::LBrace,
                Tok::Handle,
                Tok::VarId("body".into()),
                Tok::With,
                Tok::ConId("Throw".into()),
                Tok::VarId("e".into()),
                Tok::LBrace,
                Tok::Return,
                Tok::VarId("x".into()),
                Tok::Arrow,
                Tok::ConId("Ok".into()),
                Tok::VarId("x".into()),
                Tok::Semicolon,
                Tok::VarId("throw".into()),
                Tok::VarId("err".into()),
                Tok::Arrow,
                Tok::ConId("Err".into()),
                Tok::VarId("err".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof,
            ]
        );

        let sig_binder = kinds(crate::cinch_corpus::source("src_layout", "inline_handle_and_implicit_binder_in_signature_header"));
        assert_eq!(
            sig_binder,
            vec![
                Tok::LBrace,
                Tok::Signature,
                Tok::ConId("Eq".into()),
                Tok::LBrace,
                Tok::VarId("a".into()),
                Tok::Colon,
                Tok::ConId("Type".into()),
                Tok::RBrace,
                Tok::LBrace,
                Tok::VarId("eq".into()),
                Tok::Colon,
                Tok::VarId("a".into()),
                Tok::Arrow,
                Tok::VarId("a".into()),
                Tok::Arrow,
                Tok::ConId("Bool".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn type_instance_does_not_open_header_block() {
        let toks = kinds("type instance F Int = Bool\nf = 1");
        assert_eq!(
            toks,
            vec![
                Tok::LBrace,
                Tok::TypeKw,
                Tok::Instance,
                Tok::ConId("F".into()),
                Tok::ConId("Int".into()),
                Tok::Equals,
                Tok::ConId("Bool".into()),
                Tok::Semicolon,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::Int("1".into()),
                Tok::RBrace,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn multiline_signature_params_and_parenthesized_handler() {
        let sig = kinds(crate::cinch_corpus::source("src_layout", "multiline_signature_params_and_parenthesized_handler"));
        assert_eq!(
            sig,
            vec![
                Tok::LBrace,
                Tok::Signature,
                Tok::ConId("Foo".into()),
                Tok::LBrace,
                Tok::VarId("a".into()),
                Tok::RBrace,
                Tok::LParen,
                Tok::VarId("b".into()),
                Tok::Colon,
                Tok::VarId("a".into()),
                Tok::RParen,
                Tok::LBrace,
                Tok::VarId("op".into()),
                Tok::Colon,
                Tok::VarId("b".into()),
                Tok::Arrow,
                Tok::VarId("b".into()),
                Tok::RBrace,
                Tok::RBrace,
                Tok::Eof,
            ]
        );

        let h = kinds("f = g (handler Eff\n  return x -> x\n  op a resume k -> k a)");
        assert_eq!(
            h,
            vec![
                Tok::LBrace,
                Tok::VarId("f".into()),
                Tok::Equals,
                Tok::VarId("g".into()),
                Tok::LParen,
                Tok::VarId("handler".into()),
                Tok::ConId("Eff".into()),
                Tok::LBrace,
                Tok::Return,
                Tok::VarId("x".into()),
                Tok::Arrow,
                Tok::VarId("x".into()),
                Tok::Semicolon,
                Tok::VarId("op".into()),
                Tok::VarId("a".into()),
                Tok::Resume,
                Tok::VarId("k".into()),
                Tok::Arrow,
                Tok::VarId("k".into()),
                Tok::VarId("a".into()),
                Tok::RBrace,
                Tok::RParen,
                Tok::RBrace,
                Tok::Eof,
            ]
        );
    }

    #[test]
    fn m1_3a_reg_r4_field_keywords_do_not_trigger_header_blocks() {
        let toks = kinds(crate::cinch_corpus::source("src_layout", "m1_3a_reg_r4_field_keywords_do_not_trigger_header_blocks"));
        // Only the root implicit `{` .. `}` plus the explicit `{` .. `}` around R's fields.
        assert_eq!(
            toks.iter().filter(|t| matches!(t, Tok::LBrace)).count(),
            2,
            "unexpected virtual LBrace in {toks:?}"
        );
        assert_eq!(
            toks.iter().filter(|t| matches!(t, Tok::RBrace)).count(),
            2,
            "unexpected virtual RBrace in {toks:?}"
        );
    }

    #[test]
    fn m1_3a_reg_r5_contextual_field_keywords_prim_in_where_of_with() {
        // Record declaration + projections + inits for prim, in, where, of, with, erased
        // must not open header/layout blocks or trigger `in` matching errors.
        let toks = kinds(
            crate::cinch_corpus::source("src_layout", "m1_3a_reg_r5_contextual_field_keywords_prim_in_where_of_with"),
        );
        // Root block `{` + record decl `{` + record init `{` = 3 LBrace / 3 RBrace.
        assert_eq!(
            toks.iter().filter(|t| matches!(t, Tok::LBrace)).count(),
            3,
            "unexpected LBrace in {toks:?}"
        );
        assert_eq!(
            toks.iter().filter(|t| matches!(t, Tok::RBrace)).count(),
            3,
            "unexpected RBrace in {toks:?}"
        );

        // `.with` and `{ with = 1 }` inside an active `handle ... with Eff` must not
        // pop `handle_stack` or corrupt the real `with` handler block.
        let h = kinds(
            "f r = handle (let x = MkR { with = 1 } in r.with)\n\
             \x20 with State Int\n\
             \x20   return v -> v\n",
        );
        // Root `{` + `let` `{` + `MkR` `{` + `with State Int` `{` = 4 LBrace / 4 RBrace.
        assert_eq!(
            h.iter().filter(|t| matches!(t, Tok::LBrace)).count(),
            4,
            "unexpected LBrace in handle+with-field {h:?}"
        );
        assert_eq!(
            h.iter().filter(|t| matches!(t, Tok::RBrace)).count(),
            4,
            "unexpected RBrace in handle+with-field {h:?}"
        );

        // Real `let ... in`, `case ... of`, `where`, and `prim` blocks remain intact.
        let real = kinds(
            crate::cinch_corpus::source("src_layout", "m1_3a_reg_r5_contextual_field_keywords_prim_in_where_of_with_2"),
        );
        // Root `{` + `prim` `{` + `let` `{` + `case ... of` `{` + `where` `{` = 5.
        assert_eq!(
            real.iter().filter(|t| matches!(t, Tok::LBrace)).count(),
            5,
            "real layout openers regressed: {real:?}"
        );
        assert_eq!(
            real.iter().filter(|t| matches!(t, Tok::RBrace)).count(),
            5,
            "real layout closers regressed: {real:?}"
        );
    }
}
