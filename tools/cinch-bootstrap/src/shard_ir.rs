//! Split one LLVM IR module into deterministic, independently compiled shards
//! (1:1 port of tooling/shard_ir.py).
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::json::{self, Json};
use crate::sha256;
use crate::sys;

const STRIP_TOKENS: &[&str] = &[
    "external",
    "internal",
    "private",
    "linkonce",
    "linkonce_odr",
    "weak",
    "weak_odr",
    "common",
    "appending",
    "available_externally",
    "dso_local",
    "dso_preemptable",
    "default",
    "hidden",
    "protected",
    "dllimport",
    "dllexport",
    "extern_weak",
    "unnamed_addr",
    "local_unnamed_addr",
];

const GLOBAL_EXTRA_SKIP: &[&str] = &["thread_local", "externally_initialized"];

const LINKAGE_TOKENS: &[&str] = &[
    "internal",
    "private",
    "linkonce",
    "linkonce_odr",
    "weak",
    "weak_odr",
    "common",
    "appending",
    "available_externally",
    "external",
];

const FN_LINKAGE_TOKENS: &[&str] = &[
    "internal",
    "private",
    "linkonce",
    "linkonce_odr",
    "weak",
    "weak_odr",
    "available_externally",
];

pub const FALLBACK_GROUP: &str = "@misc";

const COMPILE_FLAG_PREFIXES: &[&str] = &[
    "-O", "-W", "-f", "-m", "-g", "-std=", "-D", "-I", "-isystem", "-target", "-arch", "-Xclang",
    "-include",
];

const LINK_VALUE_FLAGS: &[&str] = &[
    "-o",
    "-target",
    "-arch",
    "-Xlinker",
    "-L",
    "-l",
    "-Wl,",
    "-framework",
];

fn is_strip_token(w: &str) -> bool {
    STRIP_TOKENS.contains(&w)
}

fn is_global_skip_token(w: &str) -> bool {
    STRIP_TOKENS.contains(&w) || GLOBAL_EXTRA_SKIP.contains(&w) || w.starts_with("thread_local(")
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub kind: &'static str, // "function" or "global"
    pub symbol: String,     // with @ and optional quotes
    pub name: String,       // without @ or quotes
    pub text: String,
    pub linkage: String,
    pub body_kind: String,
}

impl Unit {
    pub fn lines(&self) -> usize {
        let count = self.text.as_bytes().iter().filter(|&&b| b == b'\n').count();
        if count == 0 { 1 } else { count }
    }
}

#[derive(Default, Debug)]
pub struct Module {
    pub header: Vec<String>,
    pub functions: Vec<Unit>,
    pub globals: Vec<Unit>,
    pub declares: HashMap<String, String>,
    pub metadata: Vec<String>,
    pub other: Vec<String>,
    pub has_metadata_attachments: bool,
}

fn balance(text: &str, mut depth: i32, mut in_string: bool, mut escaped: bool) -> (i32, bool, bool) {
    for ch in text.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
    }
    (depth, in_string, escaped)
}

fn is_bare_sym_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || matches!(b, b'$' | b'.' | b'_')
}

fn is_bare_sym_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'$' | b'.' | b'_' | b'-')
}

/// Match `@"..."` or `@[A-Za-z$._][A-Za-z0-9$._-]*` starting at `start` (where `bytes[start] == b'@'`).
/// Returns `(end_offset, raw_name_without_at_or_quotes)`.
fn match_symbol_at(text: &str, start: usize) -> Option<(usize, &str)> {
    let bytes = text.as_bytes();
    if start >= bytes.len() || bytes[start] != b'@' {
        return None;
    }
    let p = start + 1;
    if p >= bytes.len() {
        return None;
    }
    if bytes[p] == b'"' {
        let mut i = p + 1;
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                i += 2;
                continue;
            }
            if bytes[i] == b'"' {
                return Some((i + 1, &text[p + 1..i]));
            }
            i += 1;
        }
        None
    } else if is_bare_sym_start(bytes[p]) {
        let mut i = p + 1;
        while i < bytes.len() && is_bare_sym_cont(bytes[i]) {
            i += 1;
        }
        Some((i, &text[p..i]))
    } else {
        None
    }
}

/// Search for the first `@symbol` anywhere in `text` (equivalent to `SYMBOL_RE.search`).
fn search_symbol(text: &str) -> Option<(usize, usize, &str)> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'@' {
            if let Some((end, name)) = match_symbol_at(text, i) {
                return Some((i, end, name));
            }
        }
        i += 1;
    }
    None
}

fn first_word(text: &str) -> &str {
    text.trim().split_whitespace().next().unwrap_or("")
}

fn global_fields(text: &str) -> (String, String) {
    let rhs = match text.split_once(" = ") {
        Some((_, r)) => r.trim(),
        None => "",
    };
    let words: Vec<&str> = rhs.split_whitespace().collect();
    let mut linkage = String::new();
    let mut idx = 0;
    while idx < words.len() && is_global_skip_token(words[idx]) {
        if LINKAGE_TOKENS.contains(&words[idx]) {
            linkage = words[idx].to_string();
        }
        idx += 1;
    }
    let kind = words.get(idx).copied().unwrap_or("").to_string();
    (linkage, kind)
}

fn is_unicode_line_sep(ch: char) -> bool {
    matches!(
        ch,
        '\n' | '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

fn has_mixed_separators(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(
            c,
            '\r' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    })
}

fn line_end_offset(text: &str, start: usize, mixed: bool) -> usize {
    if !mixed {
        match text[start..].find('\n') {
            Some(rel) => start + rel + 1,
            None => text.len(),
        }
    } else {
        let rest = &text[start..];
        for (idx, ch) in rest.char_indices() {
            if ch == '\r' {
                let next = idx + 1;
                if rest.as_bytes().get(next) == Some(&b'\n') {
                    return start + next + 1;
                }
                return start + next;
            }
            if is_unicode_line_sep(ch) {
                return start + idx + ch.len_utf8();
            }
        }
        text.len()
    }
}

fn line_number_at(text: &str, start: usize, mixed: bool) -> usize {
    if !mixed {
        text[..start].as_bytes().iter().filter(|&&b| b == b'\n').count() + 1
    } else {
        let mut lines = 0usize;
        let prefix = &text[..start];
        let mut cursor = 0;
        while cursor < prefix.len() {
            lines += 1;
            cursor = line_end_offset(prefix, cursor, true);
        }
        lines + 1
    }
}

fn find_closing_brace_line(text: &str, from: usize, mixed: bool) -> Option<usize> {
    if !mixed {
        text[from..].find("\n}").map(|rel| from + rel)
    } else {
        let rest = &text[from..];
        let mut iter = rest.char_indices().peekable();
        while let Some((idx, ch)) = iter.next() {
            if is_unicode_line_sep(ch) {
                if let Some(&(_, '}')) = iter.peek() {
                    return Some(from + idx);
                }
            }
        }
        None
    }
}

/// Detect `,\s*![A-Za-z0-9_.]+\s+!\d` inside a function body.
fn has_metadata_attachment(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b',' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'!' {
                j += 1;
                let name_start = j;
                while j < bytes.len()
                    && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_' || bytes[j] == b'.')
                {
                    j += 1;
                }
                if j > name_start {
                    let ws_start = j;
                    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                        j += 1;
                    }
                    if j > ws_start
                        && j + 1 < bytes.len()
                        && bytes[j] == b'!'
                        && bytes[j + 1].is_ascii_digit()
                    {
                        return true;
                    }
                }
            }
        }
        i += 1;
    }
    false
}

pub fn parse_module(text: &str) -> Result<Module, String> {
    let mut module = Module::default();
    let mixed = has_mixed_separators(text);
    let mut cursor = 0usize;

    while cursor < text.len() {
        let start = cursor;
        cursor = line_end_offset(text, start, mixed);
        let line = &text[start..cursor];
        if line.trim().is_empty() {
            continue;
        }
        if line.starts_with("define") {
            let search_from = if cursor > 0 { cursor - 1 } else { 0 };
            // Adjust search_from to char boundary if mixed UTF-8
            let mut sf = search_from;
            while sf > 0 && !text.is_char_boundary(sf) {
                sf -= 1;
            }
            let Some(closing) = find_closing_brace_line(text, sf, mixed) else {
                return Err(format!(
                    "function at line {} has no closing brace",
                    line_number_at(text, start, mixed)
                ));
            };
            let sep_ch = text[closing..].chars().next().unwrap();
            cursor = line_end_offset(text, closing + sep_ch.len_utf8(), mixed);
            let Some((s_start, s_end, s_name)) = search_symbol(line) else {
                return Err(format!(
                    "function at line {} has no symbol",
                    line_number_at(text, start, mixed)
                ));
            };
            let mut linkage = String::new();
            for word in line.split_whitespace().skip(1) {
                if !is_strip_token(word) {
                    break;
                }
                if FN_LINKAGE_TOKENS.contains(&word) {
                    linkage = word.to_string();
                }
            }
            module.functions.push(Unit {
                kind: "function",
                symbol: line[s_start..s_end].to_string(),
                name: s_name.to_string(),
                text: text[start..cursor].to_string(),
                linkage,
                body_kind: String::new(),
            });
            continue;
        }
        if line.starts_with("declare") || line.starts_with('@') || line.starts_with('!') {
            let (mut depth, mut quoted, mut escaped) = balance(line, 0, false, false);
            while depth != 0 || quoted {
                if cursor >= text.len() {
                    let kind = match line.as_bytes()[0] {
                        b'@' => "global",
                        b'!' => "metadata",
                        _ => "declare",
                    };
                    return Err(format!("unterminated {kind}"));
                }
                let following = line_end_offset(text, cursor, mixed);
                (depth, quoted, escaped) =
                    balance(&text[cursor..following], depth, quoted, escaped);
                cursor = following;
            }
            let block = &text[start..cursor];
            if line.starts_with("declare") {
                let Some((_, _, name)) = search_symbol(block) else {
                    return Err("declare without a symbol".into());
                };
                module.declares.insert(name.to_string(), block.to_string());
            } else if line.starts_with('@') {
                let Some((end, name)) = match_symbol_at(block, 0) else {
                    let preview: String = block.chars().take(80).collect();
                    return Err(format!("global without a symbol: {preview:?}"));
                };
                let (linkage, kind) = global_fields(block);
                module.globals.push(Unit {
                    kind: "global",
                    symbol: block[..end].to_string(),
                    name: name.to_string(),
                    text: block.to_string(),
                    linkage,
                    body_kind: kind,
                });
            } else {
                module.metadata.push(block.to_string());
            }
            continue;
        }
        if line.starts_with("attributes") {
            module.header.push(line.to_string());
            continue;
        }
        let word = first_word(line);
        if line.starts_with(';')
            || matches!(word, "target" | "source_filename")
            || line.starts_with("module asm")
        {
            module.header.push(line.to_string());
        } else if line.starts_with('$')
            || matches!(word, "uselistorder" | "uselistorder_bb")
            || line.starts_with("module ")
        {
            module.other.push(line.to_string());
        } else {
            let preview: String = line.chars().take(80).collect();
            return Err(format!(
                "unrecognised top-level line {}: {preview:?}",
                line_number_at(text, start, mixed)
            ));
        }
    }

    for unit in &module.functions {
        if has_metadata_attachment(&unit.text) {
            module.has_metadata_attachments = true;
            break;
        }
    }
    Ok(module)
}

/// Every symbol name referenced in text, string literals excluded.
pub fn references(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                // Skip string literal
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                    } else if bytes[i] == b'"' {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
            }
            b'@' => {
                if let Some((end, name)) = match_symbol_at(text, i) {
                    found.insert(name.to_string());
                    i = end;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    found
}

fn rewrite_references(text: &str, renamed: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut last = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' {
                        i += 2;
                    } else if bytes[i] == b'"' {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
            }
            b'@' => {
                if let Some((end, name)) = match_symbol_at(text, i) {
                    if let Some(replacement) = renamed.get(name) {
                        out.push_str(&text[last..i]);
                        out.push_str(replacement);
                        last = end;
                    }
                    i = end;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out.push_str(&text[last..]);
    out
}

pub fn strip_generated_suffix(name: &str) -> &str {
    for suffix in [
        ".clo#h", ".blk#h", ".app", ".clo", ".blk", ".mk", ".exit", "#tail", "#h",
    ] {
        if let Some(stripped) = name.strip_suffix(suffix) {
            return stripped;
        }
    }
    // Check `.dec[0-9]+`
    if let Some(pos) = name.rfind(".dec") {
        let tail = &name[pos + 4..];
        if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) {
            return &name[..pos];
        }
    }
    name
}

pub fn group_of(name: &str) -> String {
    let base = strip_generated_suffix(name);
    match base.rsplit_once('.') {
        Some((prefix, _)) => prefix.to_string(),
        None => FALLBACK_GROUP.to_string(),
    }
}

fn skip_operand(text: &str, mut at: usize) -> Result<usize, String> {
    let bytes = text.as_bytes();
    while at < bytes.len() && bytes[at] == b' ' {
        at += 1;
    }
    if at < bytes.len() && matches!(bytes[at], b'<' | b'{' | b'[' | b'(') {
        let mut depth = 0i32;
        let mut offset = at;
        while offset < bytes.len() {
            match bytes[offset] {
                b'"' => {
                    offset += 1;
                    while offset < bytes.len() && bytes[offset] != b'"' {
                        offset += if bytes[offset] == b'\\' { 2 } else { 1 };
                    }
                }
                b'<' | b'{' | b'[' | b'(' => depth += 1,
                b'>' | b'}' | b']' | b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(offset + 1);
                    }
                }
                _ => {}
            }
            offset += 1;
        }
        let preview: String = text[at..].chars().take(60).collect();
        return Err(format!("unbalanced function data: {preview:?}"));
    }
    let mut end = at;
    while end < bytes.len() && bytes[end] != b' ' && bytes[end] != b'(' {
        end += 1;
    }
    if end < bytes.len() && bytes[end] == b'(' {
        return skip_operand(text, end);
    }
    Ok(end)
}

fn find_keyword_boundary(words: &str, keyword: &str) -> Option<(usize, usize)> {
    let bytes = words.as_bytes();
    let kw = keyword.as_bytes();
    let mut i = 0;
    while i + kw.len() + 1 <= bytes.len() {
        let match_start = if i == 0 {
            if &bytes[..kw.len()] == kw && bytes[kw.len()].is_ascii_whitespace() {
                Some((0, kw.len() + 1))
            } else {
                None
            }
        } else if bytes[i - 1].is_ascii_whitespace()
            && &bytes[i..i + kw.len()] == kw
            && bytes[i + kw.len()].is_ascii_whitespace()
        {
            Some((i - 1, i + kw.len() + 1))
        } else {
            None
        };
        if let Some(found) = match_start {
            return Some(found);
        }
        i += 1;
    }
    None
}

fn without_function_data(attrs: &str) -> Result<String, String> {
    let mut words = attrs.to_string();
    for keyword in ["prefix", "prologue"] {
        while let Some((start, end)) = find_keyword_boundary(&words, keyword) {
            let after_type = skip_operand(&words, end)?;
            let after_value = skip_operand(&words, after_type)?;
            words = format!("{}{}", &words[..start], &words[after_value..])
                .trim()
                .to_string();
        }
    }
    Ok(words.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub fn declaration_for(define_text: &str) -> Result<String, String> {
    let mut body = define_text
        .split_once('\n')
        .map(|(l, _)| l)
        .unwrap_or(define_text)
        .trim_end();
    if let Some(stripped) = body.strip_suffix('{') {
        body = stripped.trim_end();
    }
    let Some((s_start, s_end, _)) = search_symbol(body) else {
        return Err("define without a symbol".into());
    };
    let head: Vec<&str> = body[..s_start].split_whitespace().collect();
    if head.first() != Some(&"define") {
        let preview: String = define_text.chars().take(60).collect();
        return Err(format!("not a define line: {preview:?}"));
    }
    let mut words = &head[1..];
    let mut is_hidden = false;
    while let Some(&first) = words.first() {
        if is_strip_token(first) {
            if first == "hidden" {
                is_hidden = true;
            }
            words = &words[1..];
        } else {
            break;
        }
    }
    let rest = &body[s_end..];
    if !rest.starts_with('(') {
        let preview: String = define_text.chars().take(60).collect();
        return Err(format!("define has no parameter list: {preview:?}"));
    }
    let mut depth = 0i32;
    let mut end_pos = None;
    for (offset, ch) in rest.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    end_pos = Some(offset);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(end) = end_pos else {
        let preview: String = define_text.chars().take(60).collect();
        return Err(format!("define has an unbalanced parameter list: {preview:?}"));
    };
    let params = &rest[1..end];
    let attrs = without_function_data(rest[end + 1..].trim())?;
    let vis = if is_hidden { "hidden " } else { "" };
    let mut line = format!(
        "declare {vis}{} {}({})",
        words.join(" "),
        &body[s_start..s_end],
        params
    );
    if !attrs.is_empty() {
        line.push(' ');
        line.push_str(&attrs);
    }
    line.push('\n');
    Ok(line)
}

fn first_type(text: &str) -> &str {
    let mut depth = 0i32;
    for (offset, ch) in text.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            c if depth == 0 && (c.is_whitespace() || c == ',') => return &text[..offset],
            _ => {}
        }
    }
    text
}

pub fn external_declaration(unit: &Unit) -> Result<String, String> {
    let rhs = match unit.text.split_once(" = ") {
        Some((_, r)) => r.trim(),
        None => "",
    };
    let words: Vec<&str> = rhs.split_whitespace().collect();
    let mut idx = 0;
    let mut is_hidden = false;
    let mut thread_local_token: Option<&str> = None;
    while idx < words.len() && is_global_skip_token(words[idx]) {
        if words[idx] == "hidden" {
            is_hidden = true;
        }
        if words[idx] == "thread_local" || words[idx].starts_with("thread_local(") {
            thread_local_token = Some(words[idx]);
        }
        idx += 1;
    }
    let mut kind = words.get(idx).copied().unwrap_or("global");
    if matches!(kind, "alias" | "ifunc") {
        kind = "global";
    }
    let mut rest = rhs;
    for _ in 0..=idx {
        rest = rest.trim_start();
        rest = match rest.split_once(' ') {
            Some((_, r)) => r,
            None => "",
        };
    }
    let value_type = first_type(rest.trim());
    if value_type.is_empty() {
        let preview: String = unit.text.chars().take(60).collect();
        return Err(format!("global has no type: {preview:?}"));
    }
    let vis = if is_hidden { "hidden " } else { "" };
    let tl = match thread_local_token {
        Some(tok) => format!("{tok} "),
        None => String::new(),
    };
    Ok(format!("{} = external {vis}{tl}{kind} {value_type}\n", unit.symbol))
}

fn balanced_assignment(module: &Module, count: usize) -> (Vec<usize>, Vec<usize>) {
    let mut loads = vec![0usize; count];
    loads[0] += module
        .metadata
        .iter()
        .map(|l| {
            let n = l.as_bytes().iter().filter(|&&b| b == b'\n').count();
            if n == 0 { 1 } else { n }
        })
        .sum::<usize>();
    loads[0] += module
        .other
        .iter()
        .map(|l| {
            let n = l.as_bytes().iter().filter(|&&b| b == b'\n').count();
            if n == 0 { 1 } else { n }
        })
        .sum::<usize>();

    let mut global_shards = vec![0usize; module.globals.len()];
    for (idx, unit) in module.globals.iter().enumerate() {
        let lines = unit.lines();
        let shard_zero_only = unit.name.starts_with("llvm.")
            || matches!(unit.linkage.as_str(), "internal" | "private" | "appending");
        if shard_zero_only {
            global_shards[idx] = 0;
            loads[0] += lines;
        } else {
            let mut best = 0usize;
            for k in 1..count {
                if loads[k] < loads[best] {
                    best = k;
                }
            }
            global_shards[idx] = best;
            loads[best] += lines;
        }
    }

    let costs: Vec<usize> = module
        .functions
        .iter()
        .map(|u| {
            let l = u.lines();
            l + (l * l) / 256
        })
        .collect();
    let total: usize = costs.iter().sum();
    let share = (total.div_ceil(count * 4)).max(1);
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, unit) in module.functions.iter().enumerate() {
        groups.entry(group_of(&unit.name)).or_default().push(index);
    }

    let mut chunks: Vec<(usize, Vec<usize>)> = Vec::new();
    for indices in groups.values() {
        let mut chunk = Vec::new();
        let mut size = 0usize;
        for &index in indices {
            let weight = costs[index];
            if !chunk.is_empty() && size + weight > share {
                chunks.push((size, chunk));
                chunk = Vec::new();
                size = 0;
            }
            chunk.push(index);
            size += weight;
            if size >= share {
                chunks.push((size, chunk));
                chunk = Vec::new();
                size = 0;
            }
        }
        if !chunk.is_empty() {
            chunks.push((size, chunk));
        }
    }
    // Longest processing time (LPT) first with deterministic index tie-break.
    chunks.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1[0].cmp(&b.1[0])));

    let mut shards = vec![0usize; module.functions.len()];
    for (_, chunk) in chunks {
        let mut best = 0usize;
        for k in 1..count {
            if loads[k] < loads[best] {
                best = k;
            }
        }
        for idx in chunk {
            shards[idx] = best;
            loads[best] += costs[idx];
        }
    }
    (shards, global_shards)
}

fn bucket(text: &str, count: usize) -> usize {
    let hash = sha256::digest_bytes(text.as_bytes());
    let val = u64::from_be_bytes([
        hash[0], hash[1], hash[2], hash[3], hash[4], hash[5], hash[6], hash[7],
    ]);
    (val as usize) % count
}

pub fn stable_assignment(module: &Module, count: usize) -> Result<Vec<usize>, String> {
    if count < 2 {
        return Err("a stable partition needs at least two shards".into());
    }
    let buckets = count - 1;
    let line_counts: Vec<usize> = module.functions.iter().map(|u| u.lines()).collect();
    let total: usize = line_counts.iter().sum();
    let share = (total.div_ceil(buckets)).max(1);
    let groups: Vec<String> = module.functions.iter().map(|u| group_of(&u.name)).collect();
    let mut sizes: HashMap<&str, usize> = HashMap::new();
    for (group, &lines) in groups.iter().zip(line_counts.iter()) {
        *sizes.entry(group.as_str()).or_insert(0) += lines;
    }
    let mut pieces: HashMap<&str, usize> = HashMap::new();
    for (&group, &size) in &sizes {
        let p = if size <= share {
            1
        } else {
            let q = size.div_ceil(share) - 1;
            let bit_len = usize::BITS - q.leading_zeros();
            1usize << bit_len
        };
        pieces.insert(group, p);
    }
    let mut shards = Vec::with_capacity(module.functions.len());
    for (unit, group) in module.functions.iter().zip(groups.iter()) {
        let p = pieces[group.as_str()];
        let piece = if p > 1 {
            bucket(strip_generated_suffix(&unit.name), p)
        } else {
            0
        };
        shards.push(1 + bucket(&format!("{group}#{piece}"), buckets));
    }
    Ok(shards)
}

fn should_copy_into_shard(linkage: &str) -> bool {
    matches!(linkage, "internal" | "private" | "linkonce_odr" | "linkonce")
}

pub fn promote_locals(module: &mut Module, tag: &str) -> usize {
    let mut renamed: HashMap<String, String> = HashMap::new();
    for unit in &module.functions {
        let header = unit
            .text
            .split_once('\n')
            .map(|(h, _)| h)
            .unwrap_or(&unit.text);
        if (unit.linkage == "internal" || unit.linkage == "private")
            && !header.contains(" alwaysinline")
        {
            renamed.insert(unit.name.clone(), format!("@\"{}${tag}\"", unit.name));
        }
    }
    for unit in &module.globals {
        if (unit.linkage == "internal" || unit.linkage == "private")
            && !unit.name.starts_with("llvm.")
            && !matches!(unit.body_kind.as_str(), "alias" | "ifunc")
        {
            renamed.insert(unit.name.clone(), format!("@\"{}${tag}\"", unit.name));
        }
    }
    if renamed.is_empty() {
        return 0;
    }
    for unit in &mut module.functions {
        let is_local = renamed.contains_key(&unit.name);
        unit.text = rewrite_references(&unit.text, &renamed);
        if is_local {
            if let Some(rest) = unit.text.strip_prefix("define internal ") {
                unit.text = format!("define hidden {rest}");
            } else if let Some(rest) = unit.text.strip_prefix("define private ") {
                unit.text = format!("define hidden {rest}");
            }
            let sym = renamed[&unit.name].clone();
            unit.name = sym[2..sym.len() - 1].to_string();
            unit.symbol = sym;
            unit.linkage.clear();
        }
    }
    for unit in &mut module.globals {
        let is_local = renamed.contains_key(&unit.name);
        unit.text = rewrite_references(&unit.text, &renamed);
        if is_local {
            if let Some((lhs, rhs)) = unit.text.split_once(" = ") {
                let rhs_trimmed = rhs.trim_start();
                let new_rhs = if let Some(rest) = rhs_trimmed.strip_prefix("internal ") {
                    format!("hidden {rest}")
                } else if let Some(rest) = rhs_trimmed.strip_prefix("private ") {
                    format!("hidden {rest}")
                } else {
                    rhs_trimmed.to_string()
                };
                unit.text = format!("{lhs} = {new_rhs}");
            }
            let sym = renamed[&unit.name].clone();
            unit.name = sym[2..sym.len() - 1].to_string();
            unit.symbol = sym;
            unit.linkage.clear();
        }
    }
    for line in &mut module.other {
        *line = rewrite_references(line, &renamed);
    }
    renamed.len()
}

pub fn split_module(text: &str, count: usize, stable: bool) -> Result<Vec<String>, String> {
    if count < 1 {
        return Err("shard count must be positive".into());
    }
    if count == 1 {
        return Ok(vec![text.to_string()]);
    }
    let module = parse_module(text)?;
    let parts = shard_parts(&module, count, stable)?;
    Ok(parts.into_iter().map(|p| p.concat()).collect())
}

fn widen_linkonce_to_weak(unit: &Unit) -> String {
    let (from, to) = match unit.linkage.as_str() {
        "linkonce_odr" => ("linkonce_odr", "weak_odr"),
        "linkonce" => ("linkonce", "weak"),
        _ => return unit.text.clone(),
    };
    let replace_token = |prefix: &str| -> String {
        let mut out = String::with_capacity(prefix.len());
        let mut replaced = false;
        let bytes = prefix.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if !replaced
                && prefix[i..].starts_with(from)
                && (i == 0 || bytes[i - 1].is_ascii_whitespace())
                && (i + from.len() == bytes.len() || bytes[i + from.len()].is_ascii_whitespace())
            {
                out.push_str(to);
                i += from.len();
                replaced = true;
            } else {
                let ch = prefix[i..].chars().next().unwrap();
                out.push(ch);
                i += ch.len_utf8();
            }
        }
        out
    };
    if unit.kind == "function" {
        let (head, rest) = match unit.text.split_once('\n') {
            Some((h, r)) => (h, Some(r)),
            None => (unit.text.as_str(), None),
        };
        if let Some((sym_start, _, _)) = search_symbol(head) {
            let new_prefix = replace_token(&head[..sym_start]);
            return match rest {
                Some(r) => format!("{new_prefix}{}\n{r}", &head[sym_start..]),
                None => format!("{new_prefix}{}", &head[sym_start..]),
            };
        }
    } else if let Some((lhs, rhs)) = unit.text.split_once(" = ") {
        let new_rhs = replace_token(rhs);
        return format!("{lhs} = {new_rhs}");
    }
    unit.text.clone()
}

fn shard_parts(module: &Module, count: usize, stable: bool) -> Result<Vec<Vec<String>>, String> {
    let (shard_of_function, shard_of_global) = if stable {
        (
            stable_assignment(module, count)?,
            vec![0usize; module.globals.len()],
        )
    } else {
        balanced_assignment(module, count)
    };
    let mut definitions: HashMap<&str, &Unit> = HashMap::new();
    for unit in &module.functions {
        definitions.insert(unit.name.as_str(), unit);
    }
    for unit in &module.globals {
        definitions.insert(unit.name.as_str(), unit);
    }
    let mut per_shard: Vec<Vec<&Unit>> = vec![Vec::new(); count];
    for (unit, &shard) in module.functions.iter().zip(shard_of_function.iter()) {
        per_shard[shard].push(unit);
    }
    let mut globals_per_shard: Vec<Vec<&Unit>> = vec![Vec::new(); count];
    for (unit, &shard) in module.globals.iter().zip(shard_of_global.iter()) {
        globals_per_shard[shard].push(unit);
    }

    let mut out = Vec::with_capacity(count);
    let mut linkonce_positions: Vec<(usize, usize, &Unit)> = Vec::new();
    let mut cross_shard_linkonce: BTreeSet<String> = BTreeSet::new();
    for (shard, units) in per_shard.iter().enumerate() {
        let mut parts = module.header.clone();
        let mut defined: BTreeSet<String> = units.iter().map(|u| u.name.clone()).collect();
        if shard == 0 && !module.has_metadata_attachments {
            parts.extend(module.metadata.iter().cloned());
        }
        for u in &globals_per_shard[shard] {
            if matches!(u.linkage.as_str(), "linkonce" | "linkonce_odr") {
                linkonce_positions.push((shard, parts.len(), u));
            }
            parts.push(u.text.clone());
        }
        defined.extend(globals_per_shard[shard].iter().map(|u| u.name.clone()));
        if shard == 0 {
            parts.extend(module.other.iter().cloned());
        }
        if module.has_metadata_attachments {
            parts.extend(module.metadata.iter().cloned());
        }
        for u in units {
            if matches!(u.linkage.as_str(), "linkonce" | "linkonce_odr") {
                linkonce_positions.push((shard, parts.len(), u));
            }
            parts.push(u.text.clone());
        }

        let mut all_refs = BTreeSet::new();
        for p in &parts {
            all_refs.extend(references(p));
        }
        let mut pending: BinaryHeap<Reverse<String>> = BinaryHeap::new();
        let mut discovered = defined.clone();
        for sym in all_refs {
            if !defined.contains(&sym) {
                discovered.insert(sym.clone());
                pending.push(Reverse(sym));
            }
        }

        let mut declarations: BTreeMap<String, String> = BTreeMap::new();
        let mut copies: BTreeMap<String, String> = BTreeMap::new();
        while let Some(Reverse(symbol)) = pending.pop() {
            match definitions.get(symbol.as_str()) {
                None => {
                    if let Some(decl) = module.declares.get(&symbol) {
                        declarations.insert(symbol, decl.clone());
                    } else if symbol.starts_with("llvm.") {
                        continue;
                    } else {
                        return Err(format!("reference to undefined symbol {symbol}"));
                    }
                }
                Some(unit) => {
                    if unit.linkage == "internal" || unit.linkage == "private" {
                        copies.insert(symbol, unit.text.clone());
                        for dep in references(&unit.text) {
                            if discovered.insert(dep.clone()) {
                                pending.push(Reverse(dep));
                            }
                        }
                    } else {
                        if matches!(unit.linkage.as_str(), "linkonce" | "linkonce_odr") {
                            cross_shard_linkonce.insert(symbol.clone());
                        }
                        if unit.kind == "function" {
                            declarations.insert(symbol, declaration_for(&unit.text)?);
                        } else {
                            declarations.insert(symbol, external_declaration(unit)?);
                        }
                    }
                }
            }
        }
        parts.extend(copies.into_values());
        parts.extend(declarations.into_values());
        out.push(parts);
    }
    if !cross_shard_linkonce.is_empty() {
        for (shard_idx, part_idx, unit) in linkonce_positions {
            if cross_shard_linkonce.contains(&unit.name) {
                out[shard_idx][part_idx] = widen_linkonce_to_weak(unit);
            }
        }
    }
    Ok(out)
}

pub fn write_shards(
    ir_path: &Path,
    directory: &Path,
    count: usize,
    stem: &str,
    stable: bool,
    promote: Option<&str>,
) -> Result<Vec<PathBuf>, String> {
    if count == 1 {
        return Ok(vec![ir_path.to_path_buf()]);
    }
    if count < 1 {
        return Err("shard count must be positive".into());
    }
    let raw = fs::read_to_string(ir_path)
        .map_err(|e| format!("read {}: {e}", ir_path.display()))?;
    // Normalize CRLF like Python's Path.read_text()
    let normalized = raw.replace("\r\n", "\n");
    let mut module = parse_module(&normalized)?;
    if let Some(tag) = promote {
        promote_locals(&mut module, tag);
    }
    let all_parts = shard_parts(&module, count, stable)?;
    let paths: Vec<PathBuf> = (0..count)
        .map(|k| directory.join(format!("{stem}.shard{k}.ll")))
        .collect();
    let temp = sys::TempDir::new_in(directory, ".shards-tmp-")
        .map_err(|e| format!("tempdir in {}: {e}", directory.display()))?;
    for (path, parts) in paths.iter().zip(all_parts.iter()) {
        let dest = temp.path().join(path.file_name().unwrap());
        let mut f = fs::File::create(&dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
        for part in parts {
            f.write_all(part.as_bytes())
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
        }
    }
    for path in &paths {
        let src = temp.path().join(path.file_name().unwrap());
        fs::rename(&src, path)
            .map_err(|e| format!("rename {} -> {}: {e}", src.display(), path.display()))?;
    }
    Ok(paths)
}

/// A module name's file name: slash paths flatten to their segments joined by
/// `.` so one module is one flat file (`data/math` -> `data.math.ll`).
pub fn module_file_stem(module: &str) -> String {
    module.replace('/', ".")
}

/// Extract the owning Cinch module name for an LLVM symbol, returning `"Main"`
/// for entry-point, runtime, primitive, or unattributed symbols.
///
/// A symbol is `<module path>.<member>`, and a module path is the slash path
/// under `compiler/cinch` (`cinch/ad/types`, `data/list`) or the bare entry
/// module `Main`. Only the module path can contain `/`, so the owner is the
/// prefix before the first `.` when that prefix is a slash path or an
/// upper-case identifier; anything else (`cinch.runtime.natAdd`) belongs to
/// no module and is attributed to `Main`.
pub fn module_name_of(name: &str) -> String {
    let base = strip_generated_suffix(name);
    // Strip specialization suffixes after `@` or `#` (e.g. `data/list.map@Int`).
    let clean = base
        .split_once('@')
        .map(|(l, _)| l)
        .unwrap_or(base);
    let clean = clean
        .split_once('#')
        .map(|(l, _)| l)
        .unwrap_or(clean);
    let Some((owner, _)) = clean.split_once('.') else {
        return "Main".into();
    };
    let is_module_path = owner.contains('/')
        || (owner
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_uppercase)
            && owner
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    if is_module_path {
        owner.to_string()
    } else {
        "Main".into()
    }
}

fn promote_mutable_internal_globals(module: &mut Module) {
    for unit in &mut module.globals {
        if (unit.linkage == "internal" || unit.linkage == "private")
            && unit.body_kind == "global"
        {
            let needle = format!(" = {} ", unit.linkage);
            if unit.text.contains(&needle) {
                unit.text = unit.text.replacen(&needle, " = ", 1);
                unit.linkage.clear();
            }
        }
    }
}

fn per_module_parts(module: &Module) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut definitions: HashMap<&str, &Unit> = HashMap::new();
    for unit in &module.functions {
        definitions.insert(unit.name.as_str(), unit);
    }
    for unit in &module.globals {
        definitions.insert(unit.name.as_str(), unit);
    }
    let mut grouped: BTreeMap<String, Vec<&Unit>> = BTreeMap::new();
    grouped.entry("Main".into()).or_default();
    for unit in &module.functions {
        let mod_name = module_name_of(&unit.name);
        grouped.entry(mod_name).or_default().push(unit);
    }

    let mut out = BTreeMap::new();
    for (mod_name, units) in grouped {
        let is_main = mod_name == "Main";
        let mut parts = module.header.clone();
        let mut defined: BTreeSet<String> = units.iter().map(|u| u.name.clone()).collect();
        if is_main {
            if !module.has_metadata_attachments {
                parts.extend(module.metadata.iter().cloned());
            }
            parts.extend(module.globals.iter().map(|u| u.text.clone()));
            parts.extend(module.other.iter().cloned());
            defined.extend(module.globals.iter().map(|u| u.name.clone()));
        }
        if module.has_metadata_attachments {
            parts.extend(module.metadata.iter().cloned());
        }
        parts.extend(units.iter().map(|u| u.text.clone()));

        let mut all_refs = BTreeSet::new();
        for p in &parts {
            all_refs.extend(references(p));
        }
        let mut pending: BinaryHeap<Reverse<String>> = BinaryHeap::new();
        let mut discovered = defined.clone();
        for sym in all_refs {
            if !defined.contains(&sym) {
                discovered.insert(sym.clone());
                pending.push(Reverse(sym));
            }
        }

        let mut declarations: BTreeMap<String, String> = BTreeMap::new();
        let mut copies: BTreeMap<String, String> = BTreeMap::new();
        while let Some(Reverse(symbol)) = pending.pop() {
            match definitions.get(symbol.as_str()) {
                None => {
                    if let Some(decl) = module.declares.get(&symbol) {
                        declarations.insert(symbol, decl.clone());
                    } else if symbol.starts_with("llvm.") {
                        continue;
                    } else {
                        return Err(format!("reference to undefined symbol {symbol}"));
                    }
                }
                Some(unit) => {
                    if should_copy_into_shard(&unit.linkage) {
                        copies.insert(symbol, unit.text.clone());
                        for dep in references(&unit.text) {
                            if discovered.insert(dep.clone()) {
                                pending.push(Reverse(dep));
                            }
                        }
                    } else if unit.kind == "function" {
                        declarations.insert(symbol, declaration_for(&unit.text)?);
                    } else {
                        declarations.insert(symbol, external_declaration(unit)?);
                    }
                }
            }
        }
        parts.extend(copies.into_values());
        parts.extend(declarations.into_values());
        out.insert(mod_name, parts);
    }
    Ok(out)
}

/// Split a whole-program LLVM IR text into one self-contained `.ll` string per
/// Cinch module (with `Main` owning `main`, globals, and unattributed helpers).
pub fn split_per_module(text: &str) -> Result<BTreeMap<String, String>, String> {
    let normalized = text.replace("\r\n", "\n");
    let mut module = parse_module(&normalized)?;
    promote_mutable_internal_globals(&mut module);
    let parts = per_module_parts(&module)?;
    Ok(parts
        .into_iter()
        .map(|(name, chunks)| (name, chunks.concat()))
        .collect())
}

fn write_per_module_from_module(
    module: &Module,
    directory: &Path,
) -> Result<Vec<(String, PathBuf)>, String> {
    let mut definitions: HashMap<&str, &Unit> = HashMap::with_capacity(
        module.functions.len() + module.globals.len(),
    );
    for unit in &module.functions {
        definitions.insert(unit.name.as_str(), unit);
    }
    for unit in &module.globals {
        definitions.insert(unit.name.as_str(), unit);
    }
    let mut grouped: BTreeMap<String, Vec<&Unit>> = BTreeMap::new();
    grouped.entry("Main".into()).or_default();
    for unit in &module.functions {
        let mod_name = module_name_of(&unit.name);
        grouped.entry(mod_name).or_default().push(unit);
    }

    let temp = sys::TempDir::new_in(directory, ".modules-tmp-")
        .map_err(|e| format!("tempdir in {}: {e}", directory.display()))?;
    let mut out = Vec::with_capacity(grouped.len());
    for (mod_name, units) in grouped {
        let is_main = mod_name == "Main";
        let mut refs_chunks: Vec<&str> = Vec::new();
        let mut defined: BTreeSet<&str> = units.iter().map(|u| u.name.as_str()).collect();
        for h in &module.header {
            refs_chunks.push(h.as_str());
        }
        if is_main {
            if !module.has_metadata_attachments {
                for m in &module.metadata {
                    refs_chunks.push(m.as_str());
                }
            }
            for g in &module.globals {
                refs_chunks.push(g.text.as_str());
                defined.insert(g.name.as_str());
            }
            for o in &module.other {
                refs_chunks.push(o.as_str());
            }
        }
        if module.has_metadata_attachments {
            for m in &module.metadata {
                refs_chunks.push(m.as_str());
            }
        }
        for u in &units {
            refs_chunks.push(u.text.as_str());
        }

        let mut all_refs = BTreeSet::new();
        for p in &refs_chunks {
            all_refs.extend(references(p));
        }
        let mut pending: BinaryHeap<Reverse<String>> = BinaryHeap::new();
        let mut discovered: BTreeSet<String> = defined.iter().map(|s| (*s).to_string()).collect();
        for sym in all_refs {
            if !defined.contains(sym.as_str()) {
                discovered.insert(sym.clone());
                pending.push(Reverse(sym));
            }
        }

        let mut declarations: BTreeMap<String, String> = BTreeMap::new();
        let mut copies: BTreeMap<String, &str> = BTreeMap::new();
        while let Some(Reverse(symbol)) = pending.pop() {
            match definitions.get(symbol.as_str()) {
                None => {
                    if let Some(decl) = module.declares.get(&symbol) {
                        declarations.insert(symbol, decl.clone());
                    } else if symbol.starts_with("llvm.") {
                        continue;
                    } else {
                        return Err(format!("reference to undefined symbol {symbol}"));
                    }
                }
                Some(unit) => {
                    if should_copy_into_shard(&unit.linkage) {
                        copies.insert(symbol, unit.text.as_str());
                        for dep in references(&unit.text) {
                            if discovered.insert(dep.clone()) {
                                pending.push(Reverse(dep));
                            }
                        }
                    } else if unit.kind == "function" {
                        declarations.insert(symbol, declaration_for(&unit.text)?);
                    } else {
                        declarations.insert(symbol, external_declaration(unit)?);
                    }
                }
            }
        }

        let filename = format!("{}.ll", module_file_stem(&mod_name));
        let dest = temp.path().join(&filename);
        let file = fs::File::create(&dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
        let mut f = std::io::BufWriter::with_capacity(256 * 1024, file);
        for chunk in &refs_chunks {
            f.write_all(chunk.as_bytes())
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
        }
        for copy in copies.values() {
            f.write_all(copy.as_bytes())
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
        }
        for decl in declarations.values() {
            f.write_all(decl.as_bytes())
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
        }
        f.flush().map_err(|e| format!("flush {}: {e}", dest.display()))?;
        out.push((mod_name, directory.join(&filename)));
    }
    for (_, path) in &out {
        let src = temp.path().join(path.file_name().unwrap());
        fs::rename(&src, path)
            .map_err(|e| format!("rename {} -> {}: {e}", src.display(), path.display()))?;
    }
    Ok(out)
}

/// Write one `<Module>.ll` file per Cinch module into `directory`, returning
/// `(module_name, ll_path)` pairs in deterministic sorted order.
pub fn write_per_module_text(
    text: &str,
    directory: &Path,
    promote: Option<&str>,
) -> Result<Vec<(String, PathBuf)>, String> {
    fs::create_dir_all(directory)
        .map_err(|e| format!("create {}: {e}", directory.display()))?;
    let normalized: std::borrow::Cow<'_, str> = if text.contains("\r\n") {
        std::borrow::Cow::Owned(text.replace("\r\n", "\n"))
    } else {
        std::borrow::Cow::Borrowed(text)
    };
    let mut module = parse_module(&normalized)?;
    drop(normalized);
    promote_mutable_internal_globals(&mut module);
    if let Some(tag) = promote {
        promote_locals(&mut module, tag);
    }
    write_per_module_from_module(&module, directory)
}

/// Owned variant of [`write_per_module_text`] that drops the raw LLVM IR buffer
/// immediately after parsing into module units, avoiding holding both the raw
/// text and the parsed module across file emission.
pub fn write_per_module_owned(
    text: String,
    directory: &Path,
    promote: Option<&str>,
) -> Result<Vec<(String, PathBuf)>, String> {
    fs::create_dir_all(directory)
        .map_err(|e| format!("create {}: {e}", directory.display()))?;
    let mut module = if text.contains("\r\n") {
        let normalized = text.replace("\r\n", "\n");
        drop(text);
        parse_module(&normalized)?
    } else {
        let m = parse_module(&text)?;
        drop(text);
        m
    };
    promote_mutable_internal_globals(&mut module);
    if let Some(tag) = promote {
        promote_locals(&mut module, tag);
    }
    write_per_module_from_module(&module, directory)
}

struct DiskUnit {
    name: String,
    linkage: String,
    offset: u64,
    len: usize,
    declaration: Option<String>,
    promoted_needle: Option<String>,
}

fn read_disk_unit(
    file: &mut fs::File,
    unit: &DiskUnit,
    scratch: &mut Vec<u8>,
) -> Result<String, String> {
    use std::io::{Read, Seek, SeekFrom};
    file.seek(SeekFrom::Start(unit.offset))
        .map_err(|e| format!("seek {}: {e}", unit.name))?;
    scratch.resize(unit.len, 0);
    file.read_exact(scratch)
        .map_err(|e| format!("read {}: {e}", unit.name))?;
    let text = String::from_utf8(std::mem::take(scratch))
        .map_err(|e| format!("utf8 {}: {e}", unit.name))?;
    if let Some(needle) = &unit.promoted_needle {
        Ok(text.replacen(needle, " = ", 1))
    } else {
        Ok(text)
    }
}

/// Stream an LLVM IR file from disk and write one `<Module>.ll` per Cinch
/// module into `directory` without holding the full IR text in memory.
///
/// Pass 1 indexes byte ranges of every `define` and `@global` with a
/// `BufReader`, precomputing external declarations. Pass 2 streams each
/// module's units directly from disk into `<Module>.ll`, producing output
/// byte-for-byte identical to [`write_per_module_text`] with `promote = None`.
pub fn write_per_module_streaming_hashed(
    ir_path: &Path,
    directory: &Path,
) -> Result<Vec<(String, PathBuf, String)>, String> {
    use std::io::{BufRead, BufReader};
    fs::create_dir_all(directory)
        .map_err(|e| format!("create {}: {e}", directory.display()))?;

    let file = fs::File::open(ir_path)
        .map_err(|e| format!("open {}: {e}", ir_path.display()))?;
    let mut reader = BufReader::with_capacity(256 * 1024, file);

    let mut header: Vec<String> = Vec::new();
    let mut declares: BTreeMap<String, String> = BTreeMap::new();
    let mut metadata: Vec<String> = Vec::new();
    let mut other: Vec<String> = Vec::new();
    let mut functions: Vec<DiskUnit> = Vec::new();
    let mut globals: Vec<DiskUnit> = Vec::new();
    let mut has_metadata_attachments = false;

    let mut line_buf = String::new();
    let mut offset: u64 = 0;
    let mut line_no: usize = 0;
    let mut block_buf = String::new();

    loop {
        line_buf.clear();
        let n = reader
            .read_line(&mut line_buf)
            .map_err(|e| format!("read {}: {e}", ir_path.display()))?;
        if n == 0 {
            break;
        }
        let start = offset;
        offset += n as u64;
        line_no += 1;
        if line_buf.trim().is_empty() {
            continue;
        }
        if line_buf.starts_with("define") {
            let Some((_, _, s_name)) = search_symbol(&line_buf) else {
                return Err(format!("function at line {line_no} has no symbol"));
            };
            let name = s_name.to_string();
            let mut linkage = String::new();
            for word in line_buf.split_whitespace().skip(1) {
                if !is_strip_token(word) {
                    break;
                }
                if FN_LINKAGE_TOKENS.contains(&word) {
                    linkage = word.to_string();
                }
            }
            let declaration = if linkage != "internal" && linkage != "private" {
                Some(declaration_for(&line_buf)?)
            } else {
                None
            };
            if !has_metadata_attachments && has_metadata_attachment(&line_buf) {
                has_metadata_attachments = true;
            }
            let mut found_close = false;
            loop {
                line_buf.clear();
                let m = reader
                    .read_line(&mut line_buf)
                    .map_err(|e| format!("read {}: {e}", ir_path.display()))?;
                if m == 0 {
                    break;
                }
                offset += m as u64;
                line_no += 1;
                if !has_metadata_attachments && has_metadata_attachment(&line_buf) {
                    has_metadata_attachments = true;
                }
                if line_buf.starts_with('}') && line_buf.trim_end_matches(&['\r', '\n'][..]) == "}" {
                    found_close = true;
                    break;
                }
            }
            if !found_close {
                return Err(format!("function at line {line_no} has no closing brace"));
            }
            functions.push(DiskUnit {
                name,
                linkage,
                offset: start,
                len: (offset - start) as usize,
                declaration,
                promoted_needle: None,
            });
            continue;
        }
        if line_buf.starts_with("declare") || line_buf.starts_with('@') || line_buf.starts_with('!') {
            block_buf.clear();
            block_buf.push_str(&line_buf);
            let (mut depth, mut quoted, mut escaped) = balance(&line_buf, 0, false, false);
            let first_byte = line_buf.as_bytes()[0];
            while depth != 0 || quoted {
                line_buf.clear();
                let m = reader
                    .read_line(&mut line_buf)
                    .map_err(|e| format!("read {}: {e}", ir_path.display()))?;
                if m == 0 {
                    let kind = match first_byte {
                        b'@' => "global",
                        b'!' => "metadata",
                        _ => "declare",
                    };
                    return Err(format!("unterminated {kind}"));
                }
                offset += m as u64;
                line_no += 1;
                (depth, quoted, escaped) = balance(&line_buf, depth, quoted, escaped);
                block_buf.push_str(&line_buf);
            }
            if first_byte == b'd' {
                let Some((_, _, name)) = search_symbol(&block_buf) else {
                    return Err("declare without a symbol".into());
                };
                declares.insert(name.to_string(), block_buf.clone());
            } else if first_byte == b'@' {
                let Some((end, name)) = match_symbol_at(&block_buf, 0) else {
                    let preview: String = block_buf.chars().take(80).collect();
                    return Err(format!("global without a symbol: {preview:?}"));
                };
                let symbol = block_buf[..end].to_string();
                let name = name.to_string();
                let (mut linkage, body_kind) = global_fields(&block_buf);
                let mut promoted_needle = None;
                let effective_text = if (linkage == "internal" || linkage == "private")
                    && body_kind == "global"
                {
                    let needle = format!(" = {} ", linkage);
                    if block_buf.contains(&needle) {
                        let rewritten = block_buf.replacen(&needle, " = ", 1);
                        linkage.clear();
                        promoted_needle = Some(needle);
                        std::borrow::Cow::Owned(rewritten)
                    } else {
                        std::borrow::Cow::Borrowed(block_buf.as_str())
                    }
                } else {
                    std::borrow::Cow::Borrowed(block_buf.as_str())
                };
                let declaration = if linkage != "internal" && linkage != "private" {
                    let tmp_unit = Unit {
                        kind: "global",
                        symbol,
                        name: name.clone(),
                        text: effective_text.into_owned(),
                        linkage: linkage.clone(),
                        body_kind,
                    };
                    Some(external_declaration(&tmp_unit)?)
                } else {
                    None
                };
                globals.push(DiskUnit {
                    name,
                    linkage,
                    offset: start,
                    len: (offset - start) as usize,
                    declaration,
                    promoted_needle,
                });
            } else {
                metadata.push(block_buf.clone());
            }
            continue;
        }
        if line_buf.starts_with("attributes") {
            header.push(line_buf.clone());
            continue;
        }
        let word = first_word(&line_buf);
        if line_buf.starts_with(';')
            || matches!(word, "target" | "source_filename")
            || line_buf.starts_with("module asm")
        {
            header.push(line_buf.clone());
        } else if line_buf.starts_with('$')
            || matches!(word, "uselistorder" | "uselistorder_bb")
            || line_buf.starts_with("module ")
        {
            other.push(line_buf.clone());
        } else {
            let preview: String = line_buf.chars().take(80).collect();
            return Err(format!("unrecognised top-level line {line_no}: {preview:?}"));
        }
    }
    drop(reader);

    let mut definitions: HashMap<&str, &DiskUnit> =
        HashMap::with_capacity(functions.len() + globals.len());
    for unit in &functions {
        definitions.insert(unit.name.as_str(), unit);
    }
    for unit in &globals {
        definitions.insert(unit.name.as_str(), unit);
    }
    let mut grouped: BTreeMap<String, Vec<&DiskUnit>> = BTreeMap::new();
    grouped.entry("Main".into()).or_default();
    for unit in &functions {
        let mod_name = module_name_of(&unit.name);
        grouped.entry(mod_name).or_default().push(unit);
    }

    let mut header_bytes = Vec::new();
    let mut header_refs: Vec<String> = Vec::new();
    for h in &header {
        header_refs.extend(references(h));
        header_bytes.extend_from_slice(h.as_bytes());
    }
    let mut metadata_bytes = Vec::new();
    let mut metadata_refs: Vec<String> = Vec::new();
    for m in &metadata {
        metadata_refs.extend(references(m));
        metadata_bytes.extend_from_slice(m.as_bytes());
    }

    let temp = sys::TempDir::new_in(directory, ".modules-tmp-")
        .map_err(|e| format!("tempdir in {}: {e}", directory.display()))?;
    let mut ir_file = fs::File::open(ir_path)
        .map_err(|e| format!("reopen {}: {e}", ir_path.display()))?;
    let mut scratch: Vec<u8> = Vec::new();
    let mut out: Vec<(String, PathBuf, String)> = Vec::with_capacity(grouped.len());

    struct HashingWriter<W> {
        inner: W,
        hasher: crate::sha256::Sha256,
    }
    impl<W: std::io::Write> std::io::Write for HashingWriter<W> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let n = self.inner.write(buf)?;
            self.hasher.update(&buf[..n]);
            Ok(n)
        }
        fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
            self.hasher.update(buf);
            self.inner.write_all(buf)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            self.inner.flush()
        }
    }

    for (mod_name, units) in grouped {
        let is_main = mod_name == "Main";
        let filename = format!("{}.ll", module_file_stem(&mod_name));
        let dest = temp.path().join(&filename);
        let file = fs::File::create(&dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
        let mut f = HashingWriter {
            inner: std::io::BufWriter::with_capacity(256 * 1024, file),
            hasher: crate::sha256::Sha256::new(),
        };

        let mut all_refs: BTreeSet<String> = BTreeSet::new();
        let mut defined: BTreeSet<&str> = units.iter().map(|u| u.name.as_str()).collect();
        if is_main {
            for g in &globals {
                defined.insert(g.name.as_str());
            }
        }

        all_refs.extend(header_refs.iter().cloned());
        f.write_all(&header_bytes)
            .map_err(|e| format!("write {}: {e}", dest.display()))?;
        if is_main {
            if !has_metadata_attachments {
                all_refs.extend(metadata_refs.iter().cloned());
                f.write_all(&metadata_bytes)
                    .map_err(|e| format!("write {}: {e}", dest.display()))?;
            }
            for g in &globals {
                let text = read_disk_unit(&mut ir_file, g, &mut scratch)?;
                all_refs.extend(references(&text));
                f.write_all(text.as_bytes())
                    .map_err(|e| format!("write {}: {e}", dest.display()))?;
                scratch = text.into_bytes();
            }
            for o in &other {
                all_refs.extend(references(o));
                f.write_all(o.as_bytes())
                    .map_err(|e| format!("write {}: {e}", dest.display()))?;
            }
        }
        if has_metadata_attachments {
            all_refs.extend(metadata_refs.iter().cloned());
            f.write_all(&metadata_bytes)
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
        }
        for u in &units {
            let text = read_disk_unit(&mut ir_file, u, &mut scratch)?;
            all_refs.extend(references(&text));
            f.write_all(text.as_bytes())
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
            scratch = text.into_bytes();
        }

        let mut pending: BinaryHeap<Reverse<String>> = BinaryHeap::new();
        let mut discovered: BTreeSet<String> = defined.iter().map(|s| (*s).to_string()).collect();
        for sym in all_refs {
            if !defined.contains(sym.as_str()) {
                discovered.insert(sym.clone());
                pending.push(Reverse(sym));
            }
        }

        let mut declarations: BTreeMap<String, &str> = BTreeMap::new();
        let mut copies: BTreeMap<String, &DiskUnit> = BTreeMap::new();
        while let Some(Reverse(symbol)) = pending.pop() {
            match definitions.get(symbol.as_str()) {
                None => {
                    if let Some(decl) = declares.get(&symbol) {
                        declarations.insert(symbol, decl.as_str());
                    } else if symbol.starts_with("llvm.") {
                        continue;
                    } else {
                        return Err(format!("reference to undefined symbol {symbol}"));
                    }
                }
                Some(unit) => {
                    if should_copy_into_shard(&unit.linkage) {
                        copies.insert(symbol, unit);
                        let text = read_disk_unit(&mut ir_file, unit, &mut scratch)?;
                        for dep in references(&text) {
                            if discovered.insert(dep.clone()) {
                                pending.push(Reverse(dep));
                            }
                        }
                        scratch = text.into_bytes();
                    } else if let Some(decl) = &unit.declaration {
                        declarations.insert(symbol, decl.as_str());
                    }
                }
            }
        }

        for copy in copies.values() {
            let text = read_disk_unit(&mut ir_file, copy, &mut scratch)?;
            f.write_all(text.as_bytes())
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
            scratch = text.into_bytes();
        }
        for decl in declarations.values() {
            f.write_all(decl.as_bytes())
                .map_err(|e| format!("write {}: {e}", dest.display()))?;
        }
        f.flush().map_err(|e| format!("flush {}: {e}", dest.display()))?;
        let sha = f.hasher.hexdigest();
        out.push((mod_name, directory.join(&filename), sha));
    }
    for (_, path, _) in &out {
        let src = temp.path().join(path.file_name().unwrap());
        fs::rename(&src, path)
            .map_err(|e| format!("rename {} -> {}: {e}", src.display(), path.display()))?;
    }
    Ok(out)
}

pub fn write_per_module_streaming(
    ir_path: &Path,
    directory: &Path,
) -> Result<Vec<(String, PathBuf)>, String> {
    Ok(write_per_module_streaming_hashed(ir_path, directory)?
        .into_iter()
        .map(|(m, p, _)| (m, p))
        .collect())
}

/// Read an LLVM IR file from disk and write one `<Module>.ll` per Cinch module
/// into `directory`.
pub fn write_per_module(
    ir_path: &Path,
    directory: &Path,
    promote: Option<&str>,
) -> Result<Vec<(String, PathBuf)>, String> {
    if promote.is_none() {
        return write_per_module_streaming(ir_path, directory);
    }
    let raw = fs::read_to_string(ir_path)
        .map_err(|e| format!("read {}: {e}", ir_path.display()))?;
    write_per_module_owned(raw, directory, promote)
}

pub fn object_paths(directory: &Path, count: usize, stem: &str) -> Vec<PathBuf> {
    (0..count)
        .map(|k| directory.join(format!("{stem}.shard{k}.o")))
        .collect()
}

pub fn run_parallel(
    commands: &[Vec<String>],
    jobs: usize,
    cwd: &Path,
    env: Option<&BTreeMap<String, String>>,
) -> Vec<(i32, String)> {
    run_parallel_measured(commands, jobs, cwd, env)
        .into_iter()
        .map(|(code, out, _)| (code, out))
        .collect()
}

pub fn run_parallel_measured(
    commands: &[Vec<String>],
    jobs: usize,
    cwd: &Path,
    env: Option<&BTreeMap<String, String>>,
) -> Vec<(i32, String, sys::ProcUsage)> {
    let n = commands.len();
    if n == 0 {
        return Vec::new();
    }
    let workers = jobs.max(1).min(n);
    let next_idx = Arc::new(Mutex::new(0usize));
    let results = Arc::new(Mutex::new(vec![(0i32, String::new(), sys::ProcUsage::default()); n]));
    thread::scope(|scope| {
        for _ in 0..workers {
            let next_idx = Arc::clone(&next_idx);
            let results = Arc::clone(&results);
            scope.spawn(move || loop {
                let idx = {
                    let mut guard = next_idx.lock().unwrap();
                    if *guard >= n {
                        break;
                    }
                    let cur = *guard;
                    *guard += 1;
                    cur
                };
                let cmd_words = &commands[idx];
                let mut cmd = Command::new(&cmd_words[0]);
                cmd.args(&cmd_words[1..]).current_dir(cwd);
                if let Some(env_map) = env {
                    cmd.env_clear().envs(env_map);
                }
                let res = match sys::run_command_output_measured(&mut cmd) {
                    Ok((usage, mut buf, err_buf)) => {
                        buf.extend_from_slice(&err_buf);
                        (usage.exit_code, String::from_utf8_lossy(&buf).into_owned(), usage)
                    }
                    Err(e) => (
                        127,
                        format!("failed to spawn {}: {e}\n", cmd_words[0]),
                        sys::ProcUsage { exit_code: 127, ..Default::default() },
                    ),
                };
                results.lock().unwrap()[idx] = res;
            });
        }
    });
    Arc::try_unwrap(results).unwrap().into_inner().unwrap()
}

pub struct ObjectCache {
    pub directory: PathBuf,
    pub toolchain: String,
    pub hits: usize,
    pub misses: usize,
}

impl ObjectCache {
    pub fn new(directory: PathBuf, clang: &str) -> Result<Self, String> {
        fs::create_dir_all(&directory)
            .map_err(|e| format!("create cache dir {}: {e}", directory.display()))?;
        let out = Command::new(clang)
            .arg("--version")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| format!("run {clang} --version: {e}"))?;
        let mut version = out.stdout;
        version.extend_from_slice(&out.stderr);
        let mut h = sha256::Sha256::new();
        h.update(clang.as_bytes());
        h.update(&[0]);
        h.update(&version);
        Ok(Self {
            directory,
            toolchain: h.hexdigest(),
            hits: 0,
            misses: 0,
        })
    }

    fn profile_use_path(flag: &str) -> Option<&Path> {
        flag.strip_prefix("-fprofile-use=")
            .or_else(|| flag.strip_prefix("-fprofile-instr-use="))
            .filter(|p| !p.is_empty())
            .map(Path::new)
    }

    pub fn admits(flags: &[String]) -> bool {
        flags.iter().all(|w| {
            if let Some(path) = Self::profile_use_path(w) {
                path.is_file()
            } else {
                !(w.starts_with("-fprofile")
                    || w.starts_with("-fcs-profile")
                    || w.starts_with("-fcoverage"))
            }
        })
    }

    // Snapshot the profile identity once per compilation batch. Clang still
    // receives the original path. Never retain this across build passes.
    pub(crate) fn normalized_flags(flags: &[String]) -> Result<Vec<String>, String> {
        let mut parts = Vec::with_capacity(flags.len());
        for flag in flags {
            if let Some(path) = Self::profile_use_path(flag) {
                let digest = sha256::file_hash(path)
                    .map_err(|e| format!("hash profile {}: {e}", path.display()))?;
                parts.push(format!("-fprofile-use-sha256={digest}"));
            } else {
                parts.push(flag.clone());
            }
        }
        Ok(parts)
    }

    pub fn key(&self, shard: &Path, flags: &[String]) -> Result<PathBuf, String> {
        self.shard_key(shard, &Self::normalized_flags(flags)?)
    }

    pub(crate) fn shard_key(&self, shard: &Path, normalized: &[String]) -> Result<PathBuf, String> {
        let hash = sha256::file_hash(shard).map_err(|e| format!("hash {}: {e}", shard.display()))?;
        Ok(self.key_for_digest(&hash, normalized))
    }

    pub(crate) fn key_for_digest(&self, hash: &str, normalized: &[String]) -> PathBuf {
        let mut identity = format!("{}\0{hash}", self.toolchain);
        for flag in normalized {
            identity.push('\0');
            identity.push_str(flag);
        }
        self.directory.join(format!("{}.o", sha256::digest(identity.as_bytes())))
    }

    pub fn fetch(&mut self, entry: &Path, obj: &Path) -> bool {
        if !entry.is_file() {
            self.misses += 1;
            return false;
        }
        let _ = fs::remove_file(obj);
        if fs::hard_link(entry, obj).is_err() && fs::copy(entry, obj).is_err() {
            self.misses += 1;
            return false;
        }
        crate::shared_cache::touch_mtime(entry);
        self.hits += 1;
        true
    }

    pub fn store(&self, entry: &Path, obj: &Path) -> Result<(), String> {
        let tmp = entry.with_file_name(format!(
            "{}.{}.tmp",
            entry.file_name().unwrap().to_string_lossy(),
            std::process::id()
        ));
        fs::copy(obj, &tmp)
            .map_err(|e| format!("copy {} -> {}: {e}", obj.display(), tmp.display()))?;
        fs::rename(&tmp, entry)
            .map_err(|e| format!("rename {} -> {}: {e}", tmp.display(), entry.display()))?;
        Ok(())
    }
}

pub fn object_cache(clang: &str, flags: &[String]) -> Result<Option<ObjectCache>, String> {
    let dir = env::var("CINCH_SHARD_CACHE").unwrap_or_default();
    let trimmed = dir.trim();
    if trimmed.is_empty()
        || matches!(
            trimmed.to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "none"
        )
        || !ObjectCache::admits(flags)
    {
        return Ok(None);
    }
    Ok(Some(ObjectCache::new(PathBuf::from(trimmed), clang)?))
}

#[allow(clippy::too_many_arguments)]
pub fn compile_shards(
    shards: &[PathBuf],
    objects: &[PathBuf],
    clang: &str,
    opt_level: i32,
    jobs: usize,
    cwd: &Path,
    env: Option<&BTreeMap<String, String>>,
    extra: &[String],
    cache: Option<&mut ObjectCache>,
) -> Result<(i32, String), String> {
    let (code, log, _) =
        compile_shards_measured(shards, objects, clang, opt_level, jobs, cwd, env, extra, cache)?;
    Ok((code, log))
}

/// Resolve Apple's system launcher once for a batch of IR files. The launcher
/// selects both the toolchain and the SDK. Bypassing it without the latter
/// changes the target SDK recorded by Clang. Leave custom drivers alone.
pub fn ir_driver(
    clang: &str,
    environment: Option<&BTreeMap<String, String>>,
    extra: &[String],
) -> (String, Vec<String>) {
    let fallback = || (clang.to_owned(), extra.to_vec());
    if !cfg!(target_os = "macos") || clang != "/usr/bin/clang" {
        return fallback();
    }
    let override_set = match environment {
        Some(vars) => vars.get("CINCH_CLANG").is_some_and(|s| !s.is_empty()),
        None => env::var_os("CINCH_CLANG").is_some_and(|s| !s.is_empty()),
    };
    if override_set || extra.iter().any(|f| f.starts_with("-isysroot") || f.starts_with("--sysroot")) {
        return fallback();
    }
    let lookup = |args: &[&str]| {
        let mut cmd = Command::new("/usr/bin/xcrun");
        if let Some(vars) = environment {
            cmd.env_clear().envs(vars);
        }
        let out = cmd.args(args).output().ok()?;
        let path = String::from_utf8(out.stdout).ok()?.trim_end().to_owned();
        (out.status.success() && Path::new(&path).is_absolute()).then_some(path)
    };
    let Some(driver) = lookup(&["--find", "clang"]) else {
        return fallback();
    };
    let Some(sdk) = lookup(&["--show-sdk-path"]) else {
        return fallback();
    };
    if !sys::is_executable(Path::new(&driver)) || !Path::new(&sdk).is_dir() {
        return fallback();
    }
    let mut flags = vec!["-isysroot".to_owned(), sdk];
    flags.extend_from_slice(extra);
    (driver, flags)
}

/// Shared defaults for compiling LLVM IR to an object. Apple Clang otherwise
/// launches a separate cc1 process for each module or shard. Keep extra flags
/// last so explicit driver options still take precedence.
pub fn ir_compile_flags(opt: impl std::fmt::Display) -> Vec<String> {
    let mut flags = vec![format!("-O{opt}"), "-Wno-override-module".to_string()];
    if cfg!(target_os = "macos") {
        flags.push("-fintegrated-cc1".into());
    }
    flags
}

#[allow(clippy::too_many_arguments)]
pub fn compile_shards_measured(
    shards: &[PathBuf],
    objects: &[PathBuf],
    clang: &str,
    opt_level: i32,
    jobs: usize,
    cwd: &Path,
    env: Option<&BTreeMap<String, String>>,
    extra: &[String],
    mut cache: Option<&mut ObjectCache>,
) -> Result<(i32, String, sys::ProcUsage), String> {
    let batch_started = std::time::Instant::now();
    let (driver, extra) = ir_driver(clang, env, extra);
    let mut flags = ir_compile_flags(opt_level);
    flags.extend(extra);

    let mut entries: Vec<Option<PathBuf>> = Vec::with_capacity(shards.len());
    if let Some(ref c) = cache {
        let normalized = ObjectCache::normalized_flags(&flags)?;
        for shard in shards {
            entries.push(Some(c.shard_key(shard, &normalized)?));
        }
    } else {
        entries.resize(shards.len(), None);
    }

    let mut pending = Vec::new();
    for (k, (obj, entry)) in objects.iter().zip(entries.iter()).enumerate() {
        let hit = match (&mut cache, entry) {
            (Some(c), Some(e)) => c.fetch(e, obj),
            _ => false,
        };
        if !hit {
            pending.push(k);
        }
    }

    let mut commands = Vec::with_capacity(pending.len());
    for &k in &pending {
        let mut cmd = vec![driver.clone()];
        cmd.extend(flags.iter().cloned());
        cmd.push("-c".into());
        cmd.push(shards[k].to_string_lossy().into_owned());
        cmd.push("-o".into());
        cmd.push(objects[k].to_string_lossy().into_owned());
        commands.push(cmd);
    }

    let mut results = vec![(0i32, "reused from the object cache\n".to_string()); shards.len()];
    let mut order: Vec<usize> = (0..pending.len()).collect();
    order.sort_by_key(|&at| {
        let size = fs::metadata(&shards[pending[at]]).map(|m| m.len()).unwrap_or(0);
        std::cmp::Reverse(size)
    });
    let ordered_cmds: Vec<Vec<String>> = order.iter().map(|&at| commands[at].clone()).collect();
    let ran = run_parallel_measured(&ordered_cmds, jobs, cwd, env);
    let mut agg_user_ms = 0u64;
    let mut agg_sys_ms = 0u64;
    let mut agg_max_rss = 0u64;
    for (at, (code, output, usage)) in order.into_iter().zip(ran.into_iter()) {
        agg_user_ms = agg_user_ms.saturating_add(usage.user_cpu_ms);
        agg_sys_ms = agg_sys_ms.saturating_add(usage.sys_cpu_ms);
        agg_max_rss = agg_max_rss.max(usage.max_rss_bytes);
        let shard_idx = pending[at];
        if code == 0 {
            if let (Some(ref c), Some(ref e)) = (&cache, &entries[shard_idx]) {
                c.store(e, &objects[shard_idx])?;
            }
        }
        results[shard_idx] = (code, output);
    }

    let mut log = String::new();
    for (k, (code, output)) in results.iter().enumerate() {
        log.push_str(&format!("shard{k}: exit {code}\n{output}"));
    }
    if let Some(ref c) = cache {
        log.push_str(&format!(
            "object cache: {} reused, {} compiled\n",
            c.hits, c.misses
        ));
    }
    let failure = results.iter().find(|(c, _)| *c != 0).map(|(c, _)| *c).unwrap_or(0);
    let total_usage = sys::ProcUsage {
        exit_code: failure,
        wall_ms: batch_started.elapsed().as_millis() as u64,
        user_cpu_ms: agg_user_ms,
        sys_cpu_ms: agg_sys_ms,
        max_rss_bytes: agg_max_rss,
    };
    Ok((failure, log, total_usage))
}

/// Choose a balanced shard count for parallel single-object compilation.
/// Targets ~16 MiB per shard while keeping at least `jobs` shards (and capping
/// at `min(jobs * 4, 32)`) so multi-core builds have low per-process RSS and
/// minimal tail latency without over-fragmenting small inputs.
pub fn default_object_shards(jobs: usize, ir_bytes: u64) -> usize {
    if jobs <= 1 {
        return 1;
    }
    let by_size = ir_bytes.div_ceil(16 << 20) as usize;
    by_size
        .max(jobs)
        .min(jobs.saturating_mul(4))
        .min(32)
        .max(2)
}

/// Relocatable-link multiple compiled shard `.o` files into a single deterministic
/// relocatable object file (`ET_REL` on ELF, `MH_OBJECT` on Mach-O) in input order.
pub fn relink_objects(
    clang: &str,
    objects: &[PathBuf],
    output: &Path,
    cwd: &Path,
    env: Option<&BTreeMap<String, String>>,
) -> Result<(i32, String), String> {
    if objects.is_empty() {
        return Err("relink_objects requires at least one object file".into());
    }
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    if objects.len() == 1 {
        fs::copy(&objects[0], output).map_err(|e| {
            format!(
                "copy {} -> {}: {e}",
                objects[0].display(),
                output.display()
            )
        })?;
        return Ok((0, String::new()));
    }
    let out_parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let tmp_dir = sys::TempDir::new_in(out_parent, ".relink-obj-")
        .map_err(|e| format!("tempdir in {}: {e}", out_parent.display()))?;
    let tmp_out = tmp_dir.path().join("relinked.o");
    let mut cmd = Command::new(clang);
    cmd.arg("-r").arg("-nostdlib");
    if cfg!(target_os = "linux") {
        cmd.arg("-Wl,--build-id=none");
    }
    for obj in objects {
        cmd.arg(obj);
    }
    cmd.arg("-o").arg(&tmp_out).current_dir(cwd);
    if let Some(vars) = env {
        cmd.env_clear().envs(vars);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("run relink {clang}: {e}"))?;
    let mut combined = out.stdout;
    combined.extend_from_slice(&out.stderr);
    let text = String::from_utf8_lossy(&combined).into_owned();
    let code = out.status.code().unwrap_or(1);
    if code == 0 {
        fs::rename(&tmp_out, output).map_err(|e| {
            format!(
                "rename {} -> {}: {e}",
                tmp_out.display(),
                output.display()
            )
        })?;
    }
    Ok((code, text))
}

/// Shard a single LLVM IR module, compile its shards concurrently with `clang -c`,
/// and relocatable-link the shard objects into one deterministic `.o` file.
#[allow(clippy::too_many_arguments)]
pub fn compile_sharded_object(
    ir_path: &Path,
    output: &Path,
    clang: &str,
    opt_level: i32,
    jobs: usize,
    shards_count: usize,
    stable: bool,
    promote_tag: Option<&str>,
    compile_flags: &[String],
    cwd: &Path,
    env: Option<&BTreeMap<String, String>>,
    cache: Option<&mut ObjectCache>,
) -> Result<(i32, String), String> {
    if shards_count < 1 {
        return Err("shard count must be positive".into());
    }
    let ir_abs = if ir_path.is_absolute() {
        ir_path.to_path_buf()
    } else {
        cwd.join(ir_path)
    };
    let out_abs = if output.is_absolute() {
        output.to_path_buf()
    } else {
        cwd.join(output)
    };
    let out_parent = out_abs
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(cwd);
    fs::create_dir_all(out_parent)
        .map_err(|e| format!("create {}: {e}", out_parent.display()))?;

    if shards_count == 1 {
        let (driver, extra) = ir_driver(clang, env, compile_flags);
        let mut flags = ir_compile_flags(opt_level);
        flags.extend(extra);
        let mut cmd = Command::new(&driver);
        cmd.args(&flags)
            .arg("-c")
            .arg(&ir_abs)
            .arg("-o")
            .arg(&out_abs)
            .current_dir(cwd);
        if let Some(vars) = env {
            cmd.env_clear().envs(vars);
        }
        let out = cmd
            .output()
            .map_err(|e| format!("run {driver}: {e}"))?;
        let mut combined = out.stdout;
        combined.extend_from_slice(&out.stderr);
        return Ok((
            out.status.code().unwrap_or(1),
            String::from_utf8_lossy(&combined).into_owned(),
        ));
    }

    let work = sys::TempDir::new_in(out_parent, ".shard-obj-")
        .map_err(|e| format!("tempdir in {}: {e}", out_parent.display()))?;
    let shards = write_shards(&ir_abs, work.path(), shards_count, "object", stable, promote_tag)?;
    let objects = object_paths(work.path(), shards.len(), "object");
    let (failure, mut log) = compile_shards(
        &shards,
        &objects,
        clang,
        opt_level,
        jobs.max(1),
        work.path(),
        env,
        compile_flags,
        cache,
    )?;
    if failure != 0 {
        return Ok((failure, log));
    }
    let (relink_code, relink_log) =
        relink_objects(clang, &objects, &out_abs, work.path(), env)?;
    if !relink_log.is_empty() {
        log.push_str(&relink_log);
    }
    Ok((relink_code, log))
}

// ---------------------------------------------------------------- clang wrapper

pub fn clang_command(argv: &[String]) -> (Option<String>, Vec<String>, Option<String>) {
    let real = env::var("CINCH_CLANG_REAL")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| sys::which("clang").map(|p| p.to_string_lossy().into_owned()));
    let mut inputs = Vec::new();
    let mut output = None;
    let mut index = 0;
    while index < argv.len() {
        let word = &argv[index];
        if word == "-o" {
            index += 1;
            output = argv.get(index).cloned();
        } else if let Some(rest) = word.strip_prefix("-o") {
            if !rest.is_empty() {
                output = Some(rest.to_string());
            }
        } else if word.starts_with('-') {
            // skip flag
        } else {
            inputs.push(word.clone());
        }
        index += 1;
    }
    (real, inputs, output)
}

fn append_flags() -> Vec<String> {
    match env::var("CINCH_CLANG_APPEND") {
        Ok(val) if !val.is_empty() => sys::shlex_split(&val).unwrap_or_default(),
        _ => Vec::new(),
    }
}

pub fn record_invocation(argv: &[String]) {
    let Ok(path) = env::var("CINCH_CLANG_RECORD") else {
        return;
    };
    if path.is_empty() {
        return;
    }
    if !argv.iter().any(|w| !w.starts_with('-') && w.ends_with(".ll")) {
        return;
    }
    if !argv.iter().any(|w| w == "-o" || w.starts_with("-o")) {
        return;
    }
    let cwd = env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".into());
    let entry = json::obj([
        ("argv", Json::Array(argv.iter().cloned().map(Json::Str).collect())),
        ("cwd", Json::Str(cwd)),
    ]);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{}", entry.to_python_default());
    }
}

pub fn shard_directory(ir_path: &Path) -> Result<PathBuf, String> {
    let fp = sha256::file_hash(ir_path).map_err(|e| format!("hash {}: {e}", ir_path.display()))?;
    let parent = ir_path.parent().unwrap_or_else(|| Path::new("."));
    Ok(parent.join(format!(".shards-{}", &fp[..16])))
}

pub fn should_passthrough(
    argv: &[String],
    inputs: &[String],
    output: Option<&str>,
    count: usize,
    threshold: u64,
) -> Option<PathBuf> {
    let ir_inputs: Vec<PathBuf> = inputs
        .iter()
        .filter(|w| w.ends_with(".ll"))
        .map(PathBuf::from)
        .collect();
    let compile_only = argv.iter().any(|w| matches!(w.as_str(), "-c" | "-S" | "-E"));
    let has_target_flag = argv.iter().any(|w| {
        let head = w.split('=').next().unwrap_or(w.as_str());
        matches!(head, "-target" | "--target" | "-arch")
    });
    if compile_only
        || count <= 1
        || ir_inputs.len() != 1
        || has_target_flag
        || output.is_none()
    {
        return None;
    }
    let size = fs::metadata(&ir_inputs[0]).map(|m| m.len()).unwrap_or(0);
    if size < threshold {
        return None;
    }
    Some(ir_inputs.into_iter().next().unwrap())
}

/// Locate a deterministic archiver, preferring `CINCH_AR` then `llvm-ar*` then `ar`.
pub fn find_archiver() -> String {
    if let Ok(explicit) = env::var("CINCH_AR") {
        if !explicit.is_empty() {
            return explicit;
        }
    }
    for candidate in ["llvm-ar", "llvm-ar-20", "llvm-ar-19", "llvm-ar-18"] {
        if sys::which(candidate).is_some() {
            return candidate.to_owned();
        }
    }
    "ar".to_owned()
}

/// Pack object files into a deterministic static archive (`rcsD` for `llvm-ar` / GNU `ar`).
pub fn archive_objects(objects: &[PathBuf], output: &Path) -> Result<(), String> {
    if objects.is_empty() {
        return Err("archive_objects requires at least one object file".into());
    }
    let mut sorted: Vec<PathBuf> = objects.to_vec();
    sorted.sort();
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
    }
    match fs::remove_file(output) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("remove {}: {e}", output.display())),
    }
    let ar = find_archiver();
    let is_llvm_ar = Path::new(&ar)
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|n| n.starts_with("llvm-ar"));
    let flags = if cfg!(target_os = "macos") && !is_llvm_ar {
        "rcs"
    } else {
        "rcsD"
    };
    let mut cmd = Command::new(&ar);
    cmd.arg(flags).arg(output);
    for obj in &sorted {
        cmd.arg(obj);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("run {ar} {flags} {}: {e}", output.display()))?;
    if !out.status.success() {
        return Err(format!(
            "{ar} failed ({}):\n{}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

/// Whether ThinLTO should be used for compilation at `opt` (`opt >= 2`, unless `CINCH_THINLTO=0`).
pub fn thinlto_enabled(opt: i32) -> bool {
    opt >= 2 && env::var("CINCH_THINLTO").ok().as_deref() != Some("0")
}

/// Compile flags enabling ThinLTO bitcode emission for release builds.
pub fn thinlto_compile_flags(opt: i32) -> Vec<String> {
    if thinlto_enabled(opt) {
        vec!["-flto=thin".into()]
    } else {
        Vec::new()
    }
}

/// Link flags enabling parallel ThinLTO (using `ld.lld` + ThinLTO cache when available).
pub fn thinlto_link_flags(
    target: &str,
    opt: i32,
    cache_dir: Option<&Path>,
    jobs: usize,
) -> Vec<String> {
    thinlto_link_flags_for(target, opt, false, cache_dir, jobs)
}

/// Like [`thinlto_link_flags`], but also enables ThinLTO linking when `has_bitcode_archive` is true
/// (e.g. `-O0` changed-source probes linking against a ThinLTO bitcode `library.a`).
pub fn thinlto_link_flags_for(
    target: &str,
    opt: i32,
    has_bitcode_archive: bool,
    cache_dir: Option<&Path>,
    jobs: usize,
) -> Vec<String> {
    if !thinlto_enabled(opt) && !has_bitcode_archive {
        return Vec::new();
    }
    let mut flags = vec!["-flto=thin".into()];
    let is_darwin = target.contains("-apple-") || target.contains("-darwin");
    if is_darwin {
        if let Some(d) = cache_dir {
            if fs::create_dir_all(d).is_ok() {
                flags.push(format!("-Wl,-cache_path_lto,{}", d.display()));
            }
        }
    } else if sys::which("ld.lld").is_some() {
        flags.push("-fuse-ld=lld".into());
        // Closure `.app` wrappers embed a `ptrtoint` in LLVM prefix data (`.text`),
        // producing TEXTREL entries that GNU `ld` allows by default but `ld.lld` rejects unless `-z notext` is passed.
        flags.push("-Wl,-z,notext".into());
        flags.push(format!("-Wl,--thinlto-jobs={}", jobs.max(1)));
        if let Some(d) = cache_dir {
            if fs::create_dir_all(d).is_ok() {
                flags.push(format!("-Wl,--thinlto-cache-dir={}", d.display()));
            }
        }
    }
    flags
}

fn compile_ir_to_archive(
    real: &str,
    ir_path: &Path,
    output: &Path,
    argv: &[String],
    append: &[String],
    jobs: usize,
) -> Result<i32, String> {
    let mut opt_level = 0i32;
    for word in argv {
        if word.len() == 3 && word.starts_with("-O") {
            match word.as_bytes()[2] {
                b'0'..=b'3' => opt_level = (word.as_bytes()[2] - b'0') as i32,
                b's' | b'z' => opt_level = 0,
                _ => {}
            }
        }
    }
    let mut compile_flags: Vec<String> = argv
        .iter()
        .filter(|w| {
            COMPILE_FLAG_PREFIXES.iter().any(|p| w.starts_with(p))
                && !LINK_VALUE_FLAGS.iter().any(|p| w.starts_with(p))
                && !(w.len() == 3 && w.starts_with("-O"))
        })
        .cloned()
        .collect();
    compile_flags.extend(append.iter().cloned());
    for flag in thinlto_compile_flags(opt_level) {
        if !compile_flags.iter().any(|f| f == &flag || f.starts_with("-flto")) {
            compile_flags.push(flag);
        }
    }
    let directory = shard_directory(ir_path)?;
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory)
        .map_err(|e| format!("create {}: {e}", directory.display()))?;
    let result = (|| -> Result<i32, String> {
        let pairs = write_per_module(ir_path, &directory, Some("cinchbase"))?;
        if pairs.is_empty() {
            return Err(format!("per-module split produced no modules for {}", ir_path.display()));
        }
        let mut shards = Vec::with_capacity(pairs.len());
        let mut objects = Vec::with_capacity(pairs.len());
        for (_, ll_path) in pairs {
            let o_path = ll_path.with_extension("o");
            shards.push(ll_path);
            objects.push(o_path);
        }
        let env_map: BTreeMap<String, String> = env::vars().collect();
        let mut cache = object_cache(real, &compile_flags)?;
        let (failure, log) = compile_shards(
            &shards,
            &objects,
            real,
            opt_level,
            jobs.max(1),
            &directory,
            Some(&env_map),
            &compile_flags,
            cache.as_mut(),
        )?;
        if failure != 0 {
            eprint!("{log}");
            return Ok(failure);
        }
        let trimmed = log.trim_end();
        if !trimmed.is_empty() {
            if let Some(last_line) = trimmed.rsplit('\n').next() {
                eprintln!("{last_line}");
            }
        }
        archive_objects(&objects, output)?;
        Ok(0)
    })();
    let _ = fs::remove_dir_all(&directory);
    result
}

/// Decide whether a `-c` clang invocation should be sharded and relocatable-linked.
pub fn should_shard_object(
    argv: &[String],
    inputs: &[String],
    output: Option<&str>,
    jobs: usize,
    shards_override: Option<usize>,
    threshold: u64,
) -> Option<(PathBuf, usize)> {
    let has_c = argv.iter().any(|w| w == "-c");
    let has_non_obj_stage = argv.iter().any(|w| matches!(w.as_str(), "-S" | "-E"));
    let has_target_flag = argv.iter().any(|w| {
        let head = w.split('=').next().unwrap_or(w.as_str());
        matches!(head, "-target" | "--target" | "-arch")
    });
    if !has_c
        || has_non_obj_stage
        || has_target_flag
        || inputs.len() != 1
        || !inputs[0].ends_with(".ll")
        || output.is_none()
    {
        return None;
    }
    let ir_path = PathBuf::from(&inputs[0]);
    let size = fs::metadata(&ir_path).map(|m| m.len()).unwrap_or(0);
    if size < threshold {
        return None;
    }
    let count = match shards_override {
        Some(n) => n,
        None => default_object_shards(jobs, size),
    };
    if count <= 1 {
        return None;
    }
    Some((ir_path, count))
}

fn env_flag_enabled(name: &str) -> bool {
    env::var(name).ok().is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

fn clean_child_clang_env() -> BTreeMap<String, String> {
    let mut env_map: BTreeMap<String, String> = env::vars().collect();
    env_map.remove("CINCH_CLANG");
    env_map.remove("CINCH_BASE_ARTIFACT_CLANG_WRAPPER");
    env_map.remove("CINCH_SHARD_COMPILE_ONLY");
    env_map
}

pub fn clang_main(argv: &[String]) -> i32 {
    let (real, inputs, output) = clang_command(argv);
    let Some(real) = real else {
        eprintln!("shard_ir: clang not found (set CINCH_CLANG_REAL)");
        return 127;
    };
    let append = append_flags();
    record_invocation(argv);
    let jobs: usize = env::var("CINCH_BOOTSTRAP_JOBS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let shards_override: Option<usize> = env::var("CINCH_BOOTSTRAP_SHARDS")
        .ok()
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse().ok());
    let count: usize = shards_override.unwrap_or(jobs);
    let stable = env::var("CINCH_SHARD_PARTITION").ok().as_deref() == Some("stable");
    let threshold: u64 = env::var("CINCH_SHARD_MIN_BYTES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4 << 20);

    // Per-module parallel archive mode: `cinch-shard-ir -O2 -c library.ll -o library.a`
    let compile_only = argv.iter().any(|w| w == "-c");
    let ir_inputs: Vec<PathBuf> = inputs
        .iter()
        .filter(|w| w.ends_with(".ll"))
        .map(PathBuf::from)
        .collect();
    let archive_mode = output.as_deref().is_some_and(|o| o.ends_with(".a"))
        && (compile_only || env::var("CINCH_SHARD_ARCHIVE").ok().as_deref() == Some("1"))
        && ir_inputs.len() == 1;
    if archive_mode {
        let out_path = PathBuf::from(output.as_deref().unwrap());
        return match compile_ir_to_archive(&real, &ir_inputs[0], &out_path, argv, &append, jobs) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("shard_ir: {e}");
                1
            }
        };
    }

    let parse_opt_and_compile_flags = || {
        let mut opt_level = 0i32;
        for word in argv {
            if word.len() == 3 && word.starts_with("-O") {
                match word.as_bytes()[2] {
                    b'0'..=b'3' => opt_level = (word.as_bytes()[2] - b'0') as i32,
                    b's' | b'z' => opt_level = 0,
                    _ => {}
                }
            }
        }
        let mut compile_flags: Vec<String> = argv
            .iter()
            .filter(|w| {
                COMPILE_FLAG_PREFIXES.iter().any(|p| w.starts_with(p))
                    && !LINK_VALUE_FLAGS.iter().any(|p| w.starts_with(p))
                    && !matches!(w.as_str(), "-O0" | "-O1" | "-O2" | "-O3")
            })
            .cloned()
            .collect();
        compile_flags.extend(append.iter().cloned());
        (opt_level, compile_flags)
    };

    if env_flag_enabled("CINCH_SHARD_COMPILE_ONLY") {
        if let Some((ir_path, obj_shards)) =
            should_shard_object(argv, &inputs, output.as_deref(), jobs, shards_override, threshold)
        {
            let output_path = PathBuf::from(output.unwrap());
            let (opt_level, compile_flags) = parse_opt_and_compile_flags();
            let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let env_map = clean_child_clang_env();
            let result = (|| -> Result<i32, String> {
                let mut cache = object_cache(&real, &compile_flags)?;
                let (code, log) = compile_sharded_object(
                    &ir_path,
                    &output_path,
                    &real,
                    opt_level,
                    jobs,
                    obj_shards,
                    stable,
                    Some("cinchobj"),
                    &compile_flags,
                    &cwd,
                    Some(&env_map),
                    cache.as_mut(),
                )?;
                if code != 0 {
                    eprint!("{log}");
                } else {
                    let trimmed = log.trim_end();
                    if trimmed.ends_with("compiled") {
                        if let Some(last_line) = trimmed.rsplit('\n').next() {
                            eprintln!("{last_line}");
                        }
                    }
                }
                Ok(code)
            })();
            return match result {
                Ok(code) => code,
                Err(e) => {
                    eprintln!("shard_ir: {e}");
                    1
                }
            };
        }
    }

    let Some(ir_path) = should_passthrough(argv, &inputs, output.as_deref(), count, threshold) else {
        let env_map = clean_child_clang_env();
        return Command::new(&real)
            .args(argv)
            .args(&append)
            .env_clear()
            .envs(&env_map)
            .status()
            .ok()
            .and_then(|s| s.code())
            .unwrap_or(1);
    };
    let output = output.unwrap();

    let (opt_level, compile_flags) = parse_opt_and_compile_flags();

    let link_flags: Vec<String> = argv
        .iter()
        .filter(|w| {
            w.starts_with("-Wl,")
                || w.starts_with("-L")
                || w.starts_with("-l")
                || w.starts_with("-framework")
                || w.starts_with("-Xlinker")
        })
        .cloned()
        .collect();

    let link_inputs: Vec<String> = inputs
        .into_iter()
        .filter(|w| !w.ends_with(".ll"))
        .collect();

    let directory = match shard_directory(&ir_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("shard_ir: {e}");
            return 1;
        }
    };
    let _ = fs::remove_dir_all(&directory);
    if let Err(e) = fs::create_dir_all(&directory) {
        eprintln!("shard_ir: create {}: {e}", directory.display());
        return 1;
    }

    let result = (|| -> Result<i32, String> {
        let promote = if count > 1 { Some("cinchsh") } else { None };
        let shards = write_shards(&ir_path, &directory, count, "compiler", stable, promote)?;
        let objects = object_paths(&directory, count, "compiler");
        let env_map = clean_child_clang_env();
        let mut cache = object_cache(&real, &compile_flags)?;
        let (failure, log) = compile_shards(
            &shards,
            &objects,
            &real,
            opt_level,
            jobs,
            &directory,
            Some(&env_map),
            &compile_flags,
            cache.as_mut(),
        )?;
        if failure != 0 {
            eprint!("{log}");
            return Ok(failure);
        }
        let trimmed = log.trim_end();
        if trimmed.ends_with("compiled") {
            if let Some(last_line) = trimmed.rsplit('\n').next() {
                eprintln!("{last_line}");
            }
        }
        let mut cmd = Command::new(&real);
        for obj in &objects {
            cmd.arg(obj);
        }
        cmd.args(&link_inputs);
        cmd.arg("-o").arg(&output);
        cmd.args(&append);
        cmd.args(&link_flags);
        cmd.env_clear().envs(&env_map);
        let code = cmd
            .status()
            .map_err(|e| format!("run {real}: {e}"))?
            .code()
            .unwrap_or(1);
        Ok(code)
    })();

    let _ = fs::remove_dir_all(&directory);
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("shard_ir: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ir_driver_preserves_overrides_and_explicit_sdk_flags() {
        let custom = BTreeMap::from([("CINCH_CLANG".to_string(), "/usr/bin/clang".to_string())]);
        for (driver, vars, flags) in [
            ("/tools/clang", None, vec!["-g".to_owned()]),
            ("/usr/bin/clang", Some(&custom), Vec::new()),
            ("/usr/bin/clang", None, vec!["-isysroot".into(), "/sdk".into()]),
            ("/usr/bin/clang", None, vec!["--sysroot=/sdk".into()]),
        ] {
            assert_eq!(ir_driver(driver, vars, &flags), (driver.to_owned(), flags));
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn resolved_apple_driver_keeps_the_launchers_cc1_arguments() {
        let mut vars: BTreeMap<_, _> = env::vars().collect();
        vars.remove("CINCH_CLANG");
        let launcher = "/usr/bin/clang";
        let flags = ir_compile_flags(2);
        let (driver, args) = ir_driver(launcher, Some(&vars), &flags);
        assert_ne!(driver, launcher);
        let trace = |exe: &str, options: &[String]| {
            let out = Command::new(exe)
                .env_clear()
                .envs(&vars)
                .args(options)
                .args(["-###", "-c", "-x", "ir", "-", "-o", "/dev/null"])
                .output()
                .unwrap();
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert!(out.status.success(), "{stderr}");
            stderr.lines().find(|line| line.contains("\"-cc1\"")).unwrap().to_owned()
        };
        assert_eq!(trace(&driver, &args), trace(launcher, &flags));
    }

    #[test]
    fn promote_locals_promotes_private_functions_and_globals_and_skips_llvm() {
        let ir = "\
@llvm.compiler.used = appending global [1 x ptr] [ptr @priv_fn], section \"llvm.metadata\"\n\
@priv_g = private unnamed_addr constant [9 x i8] c\"internal \"\n\
@\"self$2eg\" = private unnamed_addr constant { ptr, ptr } { ptr @\"self$2eg\", ptr @priv_g }\n\
define internal fastcc i64 @priv_fn() {\n\
  %p = ptrtoint ptr @\"self$2eg\" to i64\n\
  ret i64 %p\n\
}\n\
define i64 @pub_fn() {\n\
  %v = call fastcc i64 @priv_fn()\n\
  ret i64 %v\n\
}\n";
        let mut module = parse_module(ir).unwrap();
        let count = promote_locals(&mut module, "cinchsh");
        assert_eq!(count, 3);

        let llvm_used = &module.globals[0];
        assert_eq!(llvm_used.name, "llvm.compiler.used");
        assert_eq!(llvm_used.linkage, "appending");
        assert!(llvm_used.text.contains("ptr @\"priv_fn$cinchsh\""));

        let priv_g = &module.globals[1];
        assert_eq!(priv_g.name, "priv_g$cinchsh");
        assert!(priv_g.linkage.is_empty());
        assert!(priv_g.text.starts_with("@\"priv_g$cinchsh\" = hidden unnamed_addr constant"));
        // String literal content must stay untouched.
        assert!(priv_g.text.contains("c\"internal \""));

        let self_g = &module.globals[2];
        assert_eq!(self_g.name, "self$2eg$cinchsh");
        assert!(self_g.text.contains("ptr @\"self$2eg$cinchsh\", ptr @\"priv_g$cinchsh\""));

        let parts = shard_parts(&module, 2, false).unwrap();
        let shard0 = parts[0].concat();
        let shard1 = parts[1].concat();
        // Promoted private function and globals are never defined in both shards.
        assert_eq!(
            shard0.matches("define hidden fastcc i64 @\"priv_fn$cinchsh\"").count()
                + shard1.matches("define hidden fastcc i64 @\"priv_fn$cinchsh\"").count(),
            1
        );
        assert_eq!(
            shard0.matches("@\"priv_g$cinchsh\" = hidden").count()
                + shard1.matches("@\"priv_g$cinchsh\" = hidden").count(),
            1
        );
        assert_eq!(
            shard0.matches("@\"self$2eg$cinchsh\" = hidden").count()
                + shard1.matches("@\"self$2eg$cinchsh\" = hidden").count(),
            1
        );
        // Cross-shard references use external hidden declarations.
        let combined_decls = format!("{shard0}\n{shard1}");
        assert!(combined_decls.contains("declare hidden fastcc i64 @\"priv_fn$cinchsh\"()"));
        assert!(
            combined_decls.contains("@\"priv_g$cinchsh\" = external hidden constant")
                || combined_decls.contains("@\"self$2eg$cinchsh\" = external hidden constant")
        );
    }

    #[test]
    fn balanced_assignment_distributes_globals_and_lpt_functions() {
        let mut ir = String::new();
        for i in 0..8 {
            ir.push_str(&format!(
                "@\"g{i}$cinchsh\" = hidden constant i64 {i}\n"
            ));
        }
        // Two huge functions in alphabetical order inside the same module group.
        let big_body = "  %x = add i64 1, 2\n".repeat(40);
        ir.push_str(&format!("define i64 @\"A.fn1\"() {{\n{big_body}  ret i64 0\n}}\n"));
        ir.push_str(&format!("define i64 @\"A.fn2\"() {{\n{big_body}  ret i64 0\n}}\n"));
        ir.push_str("define i64 @\"B.small1\"() {\n  ret i64 1\n}\n");
        ir.push_str("define i64 @\"B.small2\"() {\n  ret i64 2\n}\n");

        let module = parse_module(&ir).unwrap();
        let (fn_shards, g_shards) = balanced_assignment(&module, 2);
        // Globals distributed across both shards, not dumped only on shard 0.
        assert!(g_shards.contains(&0));
        assert!(g_shards.contains(&1));
        // The two huge functions land on separate shards.
        assert_ne!(fn_shards[0], fn_shards[1]);
    }

    #[test]
    fn promote_locals_preserves_alwaysinline_functions_and_copies_per_shard() {
        let ir = "\
define internal void @cinch.typed.rc.dup(i64 %w) alwaysinline {\n\
  ret void\n\
}\n\
define internal i64 @helper() {\n\
  call void @cinch.typed.rc.dup(i64 1)\n\
  ret i64 1\n\
}\n\
define i64 @pub_a() {\n\
  call void @cinch.typed.rc.dup(i64 2)\n\
  ret i64 2\n\
}\n\
define i64 @pub_b() {\n\
  call void @cinch.typed.rc.dup(i64 3)\n\
  %r = call i64 @helper()\n\
  ret i64 %r\n\
}\n";
        let mut module = parse_module(ir).unwrap();
        // Only @helper should be promoted; alwaysinline helper stays internal.
        let count = promote_locals(&mut module, "cinchsh");
        assert_eq!(count, 1);
        assert!(module
            .functions
            .iter()
            .any(|u| u.name == "cinch.typed.rc.dup" && u.linkage == "internal"));

        let parts = shard_parts(&module, 2, false).unwrap();
        let shard0 = parts[0].concat();
        let shard1 = parts[1].concat();
        assert!(shard0.contains("define internal void @cinch.typed.rc.dup(i64 %w) alwaysinline"));
        assert!(shard1.contains("define internal void @cinch.typed.rc.dup(i64 %w) alwaysinline"));
    }

    #[test]
    fn archive_objects_is_deterministic() {
        let dir = env::temp_dir().join(format!("cinch-ar-det-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut objs = Vec::new();
        for name in ["b.o", "a.o"] {
            let ll = dir.join(name).with_extension("ll");
            let o = dir.join(name);
            let sym = if name == "a.o" { "fn_a" } else { "fn_b" };
            fs::write(&ll, format!("define i64 @{sym}() {{\n  ret i64 1\n}}\n")).unwrap();
            let status = Command::new("clang")
                .args(["-O2", "-c", "-Wno-override-module"])
                .arg(&ll)
                .arg("-o")
                .arg(&o)
                .status()
                .expect("clang available");
            assert!(status.success());
            objs.push(o);
        }
        let ar1 = dir.join("out1.a");
        let ar2 = dir.join("out2.a");
        archive_objects(&objs, &ar1).unwrap();
        let mut reversed = objs.clone();
        reversed.reverse();
        archive_objects(&reversed, &ar2).unwrap();
        assert_eq!(sha256::file_hash(&ar1).unwrap(), sha256::file_hash(&ar2).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn thinlto_flags_respect_opt_level() {
        if env::var("CINCH_THINLTO").ok().as_deref() == Some("0") {
            assert!(thinlto_compile_flags(2).is_empty());
            assert!(thinlto_link_flags("x86_64-unknown-linux-gnu", 2, None, 4).is_empty());
        } else {
            assert!(thinlto_compile_flags(0).is_empty());
            assert!(thinlto_compile_flags(1).is_empty());
            assert_eq!(thinlto_compile_flags(2), vec!["-flto=thin"]);
            assert_eq!(thinlto_compile_flags(3), vec!["-flto=thin"]);
            let link = thinlto_link_flags("x86_64-unknown-linux-gnu", 2, None, 4);
            assert!(link.contains(&"-flto=thin".to_string()));
            assert!(thinlto_link_flags("x86_64-unknown-linux-gnu", 1, None, 4).is_empty());
        }
    }

    #[test]
    fn per_module_copies_linkonce_odr_helpers() {
        let ir = "\
target triple = \"x86_64-unknown-linux-gnu\"\n\
define linkonce_odr i64 @\"cinch.prim.wrappingSubU64\"(i64 %a, i64 %b) alwaysinline {\n\
  %r = sub i64 %a, %b\n\
  ret i64 %r\n\
}\n\
define i64 @\"text/show.nat-to-string\"(i64 %x) {\n\
  %r = call i64 @\"cinch.prim.wrappingSubU64\"(i64 %x, i64 1)\n\
  ret i64 %r\n\
}\n";
        let dir = env::temp_dir().join(format!("cinch-linkonce-copy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let pairs = write_per_module_text(ir, &dir, Some("cinchbase")).unwrap();
        let show_path = pairs
            .iter()
            .find(|(m, _)| m == "text/show")
            .map(|(_, p)| p)
            .expect("text/show module emitted");
        let show_ll = fs::read_to_string(show_path).unwrap();
        assert!(
            show_ll.contains("define linkonce_odr i64 @\"cinch.prim.wrappingSubU64\""),
            "expected linkonce_odr helper copied into text/show.ll, got:\n{show_ll}"
        );
        assert!(
            !show_ll.contains("declare i64 @\"cinch.prim.wrappingSubU64\""),
            "must copy definition instead of emitting bare declare:\n{show_ll}"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn external_declaration_preserves_thread_local_model_and_type() {
        let line = "@CINCH_TLS_FAST_HEAP = weak thread_local(initialexec) global ptr null\n";
        let (linkage, kind) = global_fields(line);
        assert_eq!(linkage, "weak");
        assert_eq!(kind, "global");
        let unit = Unit {
            kind: "global",
            symbol: "@CINCH_TLS_FAST_HEAP".to_string(),
            name: "CINCH_TLS_FAST_HEAP".to_string(),
            text: line.to_string(),
            linkage,
            body_kind: kind,
        };
        assert_eq!(
            external_declaration(&unit).unwrap(),
            "@CINCH_TLS_FAST_HEAP = external thread_local(initialexec) global ptr\n"
        );

        let bare = "@TLS_BARE = thread_local global i64 0\n";
        let (b_link, b_kind) = global_fields(bare);
        assert_eq!(b_link, "");
        assert_eq!(b_kind, "global");
        let bare_unit = Unit {
            kind: "global",
            symbol: "@TLS_BARE".to_string(),
            name: "TLS_BARE".to_string(),
            text: bare.to_string(),
            linkage: b_link,
            body_kind: b_kind,
        };
        assert_eq!(
            external_declaration(&bare_unit).unwrap(),
            "@TLS_BARE = external thread_local global i64\n"
        );
    }

    #[test]
    fn cross_shard_linkonce_odr_is_widened_to_weak_odr_while_dead_stays_linkonce() {
        // Put the big caller and big linkonce_odr callee on separate shards.
        let pad: String = (0..20)
            .map(|i| format!("  %tmp{i} = add i64 %x, 1\n"))
            .collect();
        let ir = format!(
            "define linkonce_odr i64 @used_weak(i64 %x) {{\n{pad}  ret i64 %x\n}}\n\
             define linkonce_odr i64 @dead_weak(i64 %x) {{\n  ret i64 %x\n}}\n\
             define i64 @caller_fn(i64 %x) {{\n{pad}  %r = call i64 @used_weak(i64 %x)\n  ret i64 %r\n}}\n"
        );
        let module = parse_module(&ir).unwrap();
        let parts = shard_parts(&module, 2, false).unwrap();
        let joined = format!("{}\n---SHARD---\n{}", parts[0].concat(), parts[1].concat());
        // @used_weak is defined in one shard and called from the other, so it must widen to weak_odr.
        assert!(
            joined.contains("define weak_odr i64 @used_weak(i64 %x)"),
            "expected cross-shard @used_weak to widen to weak_odr:\n{joined}"
        );
        // @dead_weak is never referenced across shards, so it remains discardable linkonce_odr.
        assert!(
            joined.contains("define linkonce_odr i64 @dead_weak(i64 %x)"),
            "expected unreferenced @dead_weak to stay linkonce_odr:\n{joined}"
        );
    }

    #[test]
    fn default_object_shards_scales_with_jobs_and_size() {
        assert_eq!(default_object_shards(1, 200 << 20), 1);
        assert_eq!(default_object_shards(4, 1 << 20), 4);
        assert_eq!(default_object_shards(4, 204 << 20), 13);
        assert_eq!(default_object_shards(8, 204 << 20), 13);
        assert_eq!(default_object_shards(8, 800 << 20), 32);
        assert_eq!(default_object_shards(2, 204 << 20), 8);
    }

    #[test]
    fn should_shard_object_filters_compile_only_flags_and_thresholds() {
        let dir = sys::TempDir::new("shard-obj-filter-").unwrap();
        let ir = dir.path().join("library.ll");
        fs::write(&ir, "define i64 @f() {\n  ret i64 0\n}\n").unwrap();
        let out = dir.path().join("library.o");
        let base_args = vec![
            "-O2".into(),
            "-c".into(),
            ir.to_string_lossy().into_owned(),
            "-o".into(),
            out.to_string_lossy().into_owned(),
            "-ffunction-sections".into(),
            "-fdata-sections".into(),
        ];
        let (_, inputs, output) = clang_command(&base_args);
        assert_eq!(
            should_shard_object(&base_args, &inputs, output.as_deref(), 4, None, 1),
            Some((ir.clone(), 4))
        );
        assert_eq!(
            should_shard_object(&base_args, &inputs, output.as_deref(), 4, Some(6), 1),
            Some((ir.clone(), 6))
        );
        // Below threshold or jobs==1 passes through.
        assert!(should_shard_object(&base_args, &inputs, output.as_deref(), 4, None, 1 << 20).is_none());
        assert!(should_shard_object(&base_args, &inputs, output.as_deref(), 1, None, 1).is_none());
        // Assembly (-S), preprocess (-E), foreign -target, or missing -c pass through.
        for extra in ["-S", "-E", "-target=aarch64-unknown-linux-gnu"] {
            let mut a = base_args.clone();
            a.push(extra.into());
            let (_, ins, outp) = clang_command(&a);
            assert!(should_shard_object(&a, &ins, outp.as_deref(), 4, None, 1).is_none());
        }
        let no_c: Vec<String> = base_args.iter().filter(|a| *a != "-c").cloned().collect();
        let (_, ins, outp) = clang_command(&no_c);
        assert!(should_shard_object(&no_c, &ins, outp.as_deref(), 4, None, 1).is_none());
    }

    #[test]
    fn compile_sharded_object_relinks_deterministically_and_links_with_consumer() {
        let Some(clang_path) = sys::which("clang") else {
            return;
        };
        let clang = clang_path.to_string_lossy().into_owned();
        let pad: String = (0..16)
            .map(|i| format!("  %t{i} = add i64 %x, {i}\n"))
            .collect();
        let library_ir = format!(
            "@priv_const = internal constant [4 x i8] c\"ok!\\00\"\n\
             @tls_slot = internal thread_local global [2 x i64] zeroinitializer\n\
             @weak_flag = weak global i64 7\n\
             define internal i64 @inline_inc(i64 %x) alwaysinline {{\n  %r = add i64 %x, 1\n  ret i64 %r\n}}\n\
             define internal i64 @priv_double(i64 %x) {{\n{pad}  %r = mul i64 %x, 2\n  ret i64 %r\n}}\n\
             define linkonce_odr i64 @shared_weak(i64 %x) {{\n{pad}  %r = add i64 %x, 3\n  ret i64 %r\n}}\n\
             define i64 @api_first(i64 %x) {{\n{pad}  %a = call i64 @priv_double(i64 %x)\n  %b = call i64 @inline_inc(i64 %a)\n  ret i64 %b\n}}\n\
             define i64 @api_second(i64 %x) {{\n{pad}  %a = call i64 @shared_weak(i64 %x)\n  %p = getelementptr [2 x i64], ptr @tls_slot, i64 0, i64 0\n  store i64 %a, ptr %p\n  %v = load i64, ptr %p\n  %w = load i64, ptr @weak_flag\n  %s = add i64 %v, %w\n  ret i64 %s\n}}\n\
             define i64 @dead_unused_symbol(i64 %x) {{\n  ret i64 %x\n}}\n"
        );
        let flags: Vec<String> = if cfg!(target_os = "linux") {
            vec!["-ffunction-sections".into(), "-fdata-sections".into()]
        } else {
            Vec::new()
        };

        let run_once = |prefix: &str| {
            let dir = sys::TempDir::new(prefix).unwrap();
            let ir_path = dir.path().join("library.ll");
            let obj_path = dir.path().join("library.o");
            fs::write(&ir_path, &library_ir).unwrap();
            let (code, log) = compile_sharded_object(
                &ir_path,
                &obj_path,
                &clang,
                2,
                3,
                3,
                false,
                Some("cinchobj"),
                &flags,
                dir.path(),
                None,
                None,
            )
            .unwrap();
            assert_eq!(code, 0, "compile_sharded_object failed:\n{log}");
            // Temporary shard directory must be cleaned up.
            let entries: Vec<String> = fs::read_dir(dir.path())
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            assert_eq!(entries.len(), 2, "unexpected leftover temp files: {entries:?}");
            (dir, obj_path)
        };

        let (dir1, obj1) = run_once("sharded-obj-a-");
        let (_dir2, obj2) = run_once("sharded-obj-b-");
        assert_eq!(
            sha256::file_hash(&obj1).unwrap(),
            sha256::file_hash(&obj2).unwrap(),
            "relocatable object output must be deterministic across runs and directories"
        );

        // Link a consumer against the sharded relocatable object and run it.
        // api_first(5) = 5*2 + 1 = 11; api_second(11) = (11 + 3) + 7 = 21.
        let consumer_ll = dir1.path().join("consumer.ll");
        let exe = dir1.path().join("consumer");
        fs::write(
            &consumer_ll,
            "declare i64 @api_first(i64)\n\
             declare i64 @api_second(i64)\n\
             define i32 @main() {\n\
               %a = call i64 @api_first(i64 5)\n\
               %b = call i64 @api_second(i64 %a)\n\
               %r = trunc i64 %b to i32\n\
               ret i32 %r\n\
             }\n",
        )
        .unwrap();
        let mut link = Command::new(&clang);
        link.arg("-O2").arg("-Wno-override-module");
        if cfg!(target_os = "linux") {
            link.arg("-Wl,--gc-sections");
        } else if cfg!(target_os = "macos") {
            link.arg("-Wl,-dead_strip");
        }
        let link_out = link
            .arg(&consumer_ll)
            .arg(&obj1)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            link_out.status.success(),
            "consumer link failed:\n{}",
            String::from_utf8_lossy(&link_out.stderr)
        );
        let run_status = Command::new(&exe).status().unwrap();
        assert_eq!(run_status.code(), Some(21));
    }
}
