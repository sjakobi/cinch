//! Compile-time negative testing (`#[compile_fail]`), automatic vacuity helpers,
//! and compiler-driven semantic mutation testing (`#[check_mutations]`,
//! `#[skip_mutations]`, `#[mutator]`, and `cinch mutate`).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::ast;
use crate::lexer::Span;
use crate::{Error, Result};

// ============================================================================
// 1. Compile-time negative testing: `#[compile_fail(...)]`
// ============================================================================

/// Closed set of user-facing compile-time error categories for `#[compile_fail]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompileFailCategory {
    Type,
    Effect,
    Ownership,
    Refinement,
    Proof,
    Model,
    Law,
    NoAlloc,
    Jpl,
}

impl CompileFailCategory {
    pub const ALL_NAMES: &'static [&'static str] = &[
        "type",
        "effect",
        "ownership",
        "refinement",
        "proof",
        "model",
        "law",
        "no_alloc",
        "jpl",
    ];

    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "type" => Some(Self::Type),
            "effect" => Some(Self::Effect),
            "ownership" => Some(Self::Ownership),
            "refinement" => Some(Self::Refinement),
            "proof" => Some(Self::Proof),
            "model" => Some(Self::Model),
            "law" => Some(Self::Law),
            "no_alloc" => Some(Self::NoAlloc),
            "jpl" => Some(Self::Jpl),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Type => "type",
            Self::Effect => "effect",
            Self::Ownership => "ownership",
            Self::Refinement => "refinement",
            Self::Proof => "proof",
            Self::Model => "model",
            Self::Law => "law",
            Self::NoAlloc => "no_alloc",
            Self::Jpl => "jpl",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CompileFailSpec {
    pub category: Option<CompileFailCategory>,
    pub contains: Option<String>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct CompileFailCase {
    pub module: String,
    pub target_name: String,
    pub spec: CompileFailSpec,
    pub decls: Vec<ast::Decl>,
}

fn unquote_string(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        let inner = &s[1..s.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        Some(out)
    } else {
        None
    }
}

fn strip_outer_parens(raw: &str) -> &str {
    let s = raw.trim();
    if s.starts_with('(') && s.ends_with(')') {
        let mut depth = 0usize;
        let mut in_str = false;
        let mut esc = false;
        let mut wraps_all = true;
        for (idx, ch) in s.char_indices() {
            if in_str {
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == '"' {
                    in_str = false;
                }
                continue;
            }
            match ch {
                '"' => in_str = true,
                '(' | '[' => depth += 1,
                ')' | ']' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 && idx + ch.len_utf8() < s.len() {
                        wraps_all = false;
                        break;
                    }
                }
                _ => {}
            }
        }
        if wraps_all {
            return s[1..s.len() - 1].trim();
        }
    }
    s
}

fn split_top_level_commas(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    for ch in raw.chars() {
        if in_str {
            cur.push(ch);
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_str = true;
                cur.push(ch);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(ch);
            }
            ')' | ']' | '}' => {
                depth = depth.saturating_sub(1);
                cur.push(ch);
            }
            ',' if depth == 0 => {
                let piece = cur.trim().to_string();
                if !piece.is_empty() {
                    out.push(piece);
                }
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    let tail = cur.trim().to_string();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

/// Parse `#[compile_fail]`, `#[compile_fail("msg")]`, `#[compile_fail(cat)]`,
/// or `#[compile_fail(cat, "msg")]`.
pub fn parse_compile_fail_attr(attr: &ast::Attribute) -> Result<CompileFailSpec> {
    let Some(raw_args) = attr.args.as_deref() else {
        return Ok(CompileFailSpec {
            category: None,
            contains: None,
            span: attr.span,
        });
    };
    let inner = strip_outer_parens(raw_args);
    if inner.is_empty() {
        return Ok(CompileFailSpec {
            category: None,
            contains: None,
            span: attr.span,
        });
    }
    let parts = split_top_level_commas(inner);
    match parts.as_slice() {
        [one] => {
            if let Some(msg) = unquote_string(one) {
                Ok(CompileFailSpec {
                    category: None,
                    contains: Some(msg),
                    span: attr.span,
                })
            } else if let Some(cat) = CompileFailCategory::parse(one) {
                Ok(CompileFailSpec {
                    category: Some(cat),
                    contains: None,
                    span: attr.span,
                })
            } else {
                Err(Error::at(
                    attr.span,
                    format!(
                        "unknown `#[compile_fail]` category `{one}`: expected one of {}",
                        CompileFailCategory::ALL_NAMES
                            .iter()
                            .map(|n| format!("`{n}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ))
            }
        }
        [first, second] => {
            let Some(cat) = CompileFailCategory::parse(first) else {
                return Err(Error::at(
                    attr.span,
                    format!(
                        "unknown `#[compile_fail]` category `{first}`: expected one of {}",
                        CompileFailCategory::ALL_NAMES
                            .iter()
                            .map(|n| format!("`{n}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ));
            };
            let msg = if let Some(m) = unquote_string(second) {
                m
            } else if let Some(rhs) = second.strip_prefix("contains") {
                let rhs = rhs.trim();
                let rhs = rhs.strip_prefix('=').map(str::trim).unwrap_or("");
                unquote_string(rhs).ok_or_else(|| {
                    Error::at(
                        attr.span,
                        "`#[compile_fail(category, \"message\")]` expects a quoted message substring",
                    )
                })?
            } else {
                return Err(Error::at(
                    attr.span,
                    "`#[compile_fail(category, \"message\")]` expects a quoted message substring as its second argument",
                ));
            };
            Ok(CompileFailSpec {
                category: Some(cat),
                contains: Some(msg),
                span: attr.span,
            })
        }
        _ => Err(Error::at(
            attr.span,
            "`#[compile_fail]` accepts at most a category identifier and a quoted message substring (e.g. `#[compile_fail(proof, \"disproved\")]`)",
        )),
    }
}

/// A checker limitation or ill-typed candidate is not evidence that a test
/// observed a behavioral regression.
pub(crate) fn mutation_failure_is_observation(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    !["unsupported", "unimplemented", "not implemented", "fuel exhausted",
      "incompatible carriers", "ill-sorted", "type mismatch", "unknown name"]
        .iter().any(|fragment| lower.contains(fragment))
        && !matches!(classify_error_category(message),
            CompileFailCategory::Type | CompileFailCategory::Effect)
}

/// Classify a compiler error message into the closed user-facing category set.
pub fn classify_error_category(message: &str) -> CompileFailCategory {
    let lower = message.to_ascii_lowercase();
    if lower.contains("temporal ")
        || lower.contains("machine `")
        || lower.contains("invariant `")
        || lower.contains("liveness `")
        || lower.contains("refinement `")
        || lower.contains("refinement violation (`refines")
        || lower.contains("refinement liveness violation")
        || lower.contains("vacuous temporal contract")
        || lower.contains("state exploration cap")
        || lower.contains("unsound symmetry reduction")
        || lower.contains("deadlock")
        || lower.contains("unexplored machine")
    {
        return CompileFailCategory::Model;
    }
    if lower.contains("bv_decide")
        || lower.contains("e-meta-proof-failed")
        || lower.contains("vacuous proof hypothesis")
        || lower.contains("tactic `")
        || lower.contains("disproved")
        || lower.contains("could not prove")
        || lower.contains("proof hole")
        || lower.contains("proof `")
        || lower.contains("by todo")
    {
        return CompileFailCategory::Proof;
    }
    if lower.contains("class law")
        || lower.contains("law `")
        || lower.contains("commutative.")
        || lower.contains("semigroup.")
        || lower.contains("monoid.")
        || lower.contains("idempotent.")
    {
        return CompileFailCategory::Law;
    }
    if lower.contains("#[no-alloc]")
        || lower.contains("no-alloc")
        || lower.contains("#[in-place]")
        || lower.contains("in-place")
        || lower.contains("heap-promote")
        || lower.contains("allocation budget")
        || lower.contains("may allocate")
    {
        return CompileFailCategory::NoAlloc;
    }
    if lower.contains("jpl")
        || lower.contains("#[recursion")
        || lower.contains("#[max-lines")
        || lower.contains("#[max-complexity")
        || lower.contains("#[assert-min")
        || lower.contains("#[no-raw-ptr]")
        || lower.contains("#[no-macros]")
        || lower.contains("#[stack")
    {
        return CompileFailCategory::Jpl;
    }
    if lower.contains("linear")
        || lower.contains("affine")
        || lower.contains("multiplicity")
        || lower.contains("used more than once")
        || lower.contains("consumed")
        || lower.contains("region escape")
        || lower.contains("escapes its region")
        || lower.contains("borrow")
    {
        return CompileFailCategory::Ownership;
    }
    if lower.contains("unhandled effect")
        || lower.contains("effect row")
        || lower.contains("effect `")
        || lower.contains("capability")
        || lower.contains("pure function cannot perform")
        || lower.contains("missing effect")
    {
        return CompileFailCategory::Effect;
    }
    if lower.contains("refinement")
        || lower.contains("the obligation `")
        || lower.contains("dec`/`decide`")
        || lower.contains("cannot discharge")
        || lower.contains("out of range")
        || lower.contains("predicate")
    {
        return CompileFailCategory::Refinement;
    }
    CompileFailCategory::Type
}

#[crate::grows_stack]
fn decl_subject_name(decl: &ast::Decl) -> Option<String> {
    match decl {
        ast::Decl::Attributed { inner, .. } => decl_subject_name(inner),
        ast::Decl::ValueSig { name, .. } => Some(name.text.clone()),
        ast::Decl::Equation { eq, .. } => Some(eq.name.text.clone()),
        ast::Decl::Machine(m) => Some(m.name.text.clone()),
        ast::Decl::Instance(i) => i.name.as_ref().map(|n| n.text.clone()),
        _ => None,
    }
}

#[crate::grows_stack]
fn decl_allows_compile_fail(decl: &ast::Decl) -> bool {
    match decl {
        ast::Decl::Attributed { inner, .. } => decl_allows_compile_fail(inner),
        ast::Decl::ValueSig { .. }
        | ast::Decl::Equation { .. }
        | ast::Decl::Machine(_)
        | ast::Decl::Instance(_) => true,
        _ => false,
    }
}

#[crate::grows_stack]
fn strip_compile_fail_attrs(decl: &ast::Decl) -> Result<(Option<CompileFailSpec>, ast::Decl)> {
    match decl {
        ast::Decl::Attributed { attrs, inner } => {
            let mut found: Option<CompileFailSpec> = None;
            let mut kept = Vec::new();
            for attr in attrs {
                if attr.name() == "compile_fail" {
                    if found.is_some() {
                        return Err(Error::at(
                            attr.span,
                            "duplicate `#[compile_fail]` attribute on one declaration",
                        ));
                    }
                    found = Some(parse_compile_fail_attr(attr)?);
                } else {
                    kept.push(attr.clone());
                }
            }
            let (nested_spec, stripped_inner) = strip_compile_fail_attrs(inner)?;
            if found.is_some() && nested_spec.is_some() {
                return Err(Error::at(
                    found.unwrap().span,
                    "duplicate `#[compile_fail]` attribute on one declaration",
                ));
            }
            let spec = found.or(nested_spec);
            let rebuilt = if kept.is_empty() {
                stripped_inner
            } else {
                ast::Decl::Attributed {
                    attrs: kept,
                    inner: Box::new(stripped_inner),
                }
            };
            Ok((spec, rebuilt))
        }
        other => Ok((None, other.clone())),
    }
}

fn decl_has_compile_fail_attr(mut decl: &ast::Decl) -> bool {
    while let ast::Decl::Attributed { attrs, inner } = decl {
        if attrs.iter().any(|attr| attr.name() == "compile_fail") {
            return true;
        }
        decl = inner;
    }
    false
}

/// Fast zero-allocation check for whether any module contains a `#[compile_fail]` attribute.
pub fn any_compile_fail_attr(modules: &[ast::Module]) -> bool {
    modules
        .iter()
        .any(|m| m.decls.iter().any(decl_has_compile_fail_attr))
}

/// Extract every `#[compile_fail]` declaration (plus sibling equations of the
/// same function/proof name in the same module) out of `modules`.
pub fn extract_compile_fail_cases(
    modules: &[ast::Module],
) -> Result<(Vec<ast::Module>, Vec<CompileFailCase>)> {
    let mut cleaned_modules = Vec::with_capacity(modules.len());
    let mut cases = Vec::new();

    for m in modules {
        // Pass 1: discover all `#[compile_fail]` annotated declarations and their names.
        let mut cf_by_index: HashMap<usize, (CompileFailSpec, ast::Decl, String)> = HashMap::new();
        let mut cf_value_names: HashMap<String, usize> = HashMap::new();
        for (idx, d) in m.decls.iter().enumerate() {
            if !decl_has_compile_fail_attr(d) {
                continue;
            }
            let (spec_opt, stripped) = strip_compile_fail_attrs(d)?;
            if let Some(spec) = spec_opt {
                if !decl_allows_compile_fail(&stripped) {
                    return Err(Error::at(
                        spec.span,
                        "`#[compile_fail]` can annotate functions, `proof`, `instance`, `machine`, `contract`, or `refines` declarations",
                    ));
                }
                let tname = decl_subject_name(&stripped).unwrap_or_else(|| format!("decl#{idx}"));
                if matches!(
                    stripped,
                    ast::Decl::ValueSig { .. }
                        | ast::Decl::Equation { .. }
                        | ast::Decl::Attributed { .. }
                ) {
                    if let Some(name) = decl_subject_name(&stripped) {
                        cf_value_names.entry(name).or_insert(idx);
                    }
                }
                cf_by_index.insert(idx, (spec, stripped, tname));
            }
        }

        if cf_by_index.is_empty() {
            cleaned_modules.push(m.clone());
            continue;
        }

        // Pass 2: group sibling equations for the same function/proof name with the
        // `#[compile_fail]` signature, and strip all negative-test declarations from
        // the clean module.
        let mut grouped: HashMap<usize, Vec<ast::Decl>> = HashMap::new();
        let mut clean_decls = Vec::new();
        for (idx, d) in m.decls.iter().enumerate() {
            if let Some((_, stripped, _)) = cf_by_index.get(&idx) {
                grouped.entry(idx).or_default().push(stripped.clone());
                continue;
            }
            if let Some(name) = decl_subject_name(d) {
                if let Some(&owner_idx) = cf_value_names.get(&name) {
                    let is_fn_piece = matches!(
                        d,
                        ast::Decl::ValueSig { .. }
                            | ast::Decl::Equation { .. }
                            | ast::Decl::Attributed { .. }
                    );
                    if is_fn_piece {
                        grouped.entry(owner_idx).or_default().push(d.clone());
                        continue;
                    }
                }
            }
            clean_decls.push(d.clone());
        }

        let mut indices: Vec<usize> = cf_by_index.keys().copied().collect();
        indices.sort_unstable();
        for idx in indices {
            let (spec, _, target_name) = cf_by_index.remove(&idx).unwrap();
            let decls = grouped.remove(&idx).unwrap_or_default();
            cases.push(CompileFailCase {
                module: m.name.text.clone(),
                target_name,
                spec,
                decls,
            });
        }

        let mut cm = m.clone();
        cm.decls = clean_decls;
        cleaned_modules.push(cm);
    }

    Ok((cleaned_modules, cases))
}

/// Check an isolated compilation result against a `CompileFailCase`.
pub fn verify_compile_fail_result(
    case: &CompileFailCase,
    outcome: std::result::Result<(), Error>,
) -> Result<()> {
    match outcome {
        Ok(()) => Err(Error::at(
            case.spec.span,
            format!(
                "`#[compile_fail]` declaration `{}` in module `{}` unexpectedly compiled without error",
                case.target_name, case.module
            ),
        )),
        Err(err) => {
            let actual_cat = classify_error_category(&err.message);
            if let Some(want_cat) = case.spec.category {
                if actual_cat != want_cat {
                    return Err(Error::at(
                        case.spec.span,
                        format!(
                            "`#[compile_fail({})]` on `{}` failed in category `{}` instead of `{}`: {}",
                            want_cat.as_str(),
                            case.target_name,
                            actual_cat.as_str(),
                            want_cat.as_str(),
                            err.message
                        ),
                    ));
                }
            }
            if let Some(want_sub) = &case.spec.contains {
                if !err.message.contains(want_sub.as_str()) {
                    return Err(Error::at(
                        case.spec.span,
                        format!(
                            "`#[compile_fail]` on `{}` failed, but diagnostic did not contain {:?}: {}",
                            case.target_name, want_sub, err.message
                        ),
                    ));
                }
            }
            Ok(())
        }
    }
}

// ============================================================================
// 2. Mutation attributes: `#[check_mutations]`, `#[skip_mutations]`, `#[mutator]`
// ============================================================================

#[derive(Clone, Debug)]
pub struct CheckMutationsSpec {
    /// Language-level mutator identifiers (empty means default built-in suite).
    pub mutators: Vec<String>,
    pub span: Span,
}

fn is_valid_ident_path(s: &str) -> bool {
    if s.is_empty() || s.starts_with('"') || s.ends_with('"') {
        return false;
    }
    s.split('/').all(|seg| {
        !seg.is_empty()
            && seg
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

/// Parse `#[check_mutations]` or `#[check_mutations(mutators = [ident1, mod/ident2])]`.
/// Strictly rejects string literals so mutators are always language-level identifiers.
pub fn parse_check_mutations_attr(attr: &ast::Attribute) -> Result<CheckMutationsSpec> {
    let Some(raw_args) = attr.args.as_deref() else {
        return Ok(CheckMutationsSpec {
            mutators: Vec::new(),
            span: attr.span,
        });
    };
    let inner = strip_outer_parens(raw_args);
    if inner.is_empty() {
        return Ok(CheckMutationsSpec {
            mutators: Vec::new(),
            span: attr.span,
        });
    }
    let Some(rhs) = inner.strip_prefix("mutators") else {
        return Err(Error::at(
            attr.span,
            "`#[check_mutations(...)]` expects `mutators = [ident1, ident2, ...]`",
        ));
    };
    let rhs = rhs.trim();
    let Some(rhs) = rhs.strip_prefix('=') else {
        return Err(Error::at(
            attr.span,
            "`#[check_mutations(mutators = [...])]` expects `=` before the mutator list",
        ));
    };
    let rhs = rhs.trim();
    if !(rhs.starts_with('[') && rhs.ends_with(']')) {
        return Err(Error::at(
            attr.span,
            "`mutators = [...]` expects a bracketed list of mutator identifiers",
        ));
    }
    let list_body = rhs[1..rhs.len() - 1].trim();
    if list_body.is_empty() {
        return Ok(CheckMutationsSpec {
            mutators: Vec::new(),
            span: attr.span,
        });
    }
    let mut mutators = Vec::new();
    for item in split_top_level_commas(list_body) {
        if item.starts_with('"') || item.ends_with('"') {
            return Err(Error::at(
                attr.span,
                format!(
                    "`mutators = [...]` takes language-level identifiers, not string literal `{item}`"
                ),
            ));
        }
        if !is_valid_ident_path(&item) {
            return Err(Error::at(
                attr.span,
                format!("invalid mutator identifier `{item}` in `#[check_mutations]`"),
            ));
        }
        mutators.push(item);
    }
    Ok(CheckMutationsSpec {
        mutators,
        span: attr.span,
    })
}

/// Validate `#[mutator]` (takes no arguments; the function's own identifier is its name).
pub fn validate_mutator_attr(attr: &ast::Attribute) -> Result<()> {
    if let Some(raw) = attr.args.as_deref() {
        if !strip_outer_parens(raw).is_empty() {
            return Err(Error::at(
                attr.span,
                "`#[mutator]` takes no arguments; the annotated function's own identifier is its mutator name",
            ));
        }
    }
    Ok(())
}

/// Validate `#[skip_mutations]` (takes no arguments).
pub fn validate_skip_mutations_attr(attr: &ast::Attribute) -> Result<()> {
    if let Some(raw) = attr.args.as_deref() {
        if !strip_outer_parens(raw).is_empty() {
            return Err(Error::at(
                attr.span,
                "`#[skip_mutations]` takes no arguments",
            ));
        }
    }
    Ok(())
}

// ============================================================================
// 3. Semantic AST/Core Mutation Engine & Algebraic Law Awareness
// ============================================================================

#[derive(Clone, Debug)]
pub struct MutationTarget {
    pub module: String,
    pub fn_name: String,
    pub spec: CheckMutationsSpec,
}

#[derive(Clone, Debug)]
pub struct AstMutant {
    pub id: usize,
    pub module: String,
    pub fn_name: String,
    pub description: String,
    pub span: Span,
    pub mutated_modules: Vec<ast::Module>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MutantOutcome {
    Killed,
    Equivalent,
    Survived,
    TimedOut,
}

impl MutantOutcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Killed => "killed",
            Self::Equivalent => "equivalent",
            Self::Survived => "survived",
            Self::TimedOut => "timed_out",
        }
    }
}

#[derive(Clone, Debug)]
pub struct MutantReport {
    pub id: usize,
    pub module: String,
    pub fn_name: String,
    pub description: String,
    pub outcome: MutantOutcome,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct MutationSummary {
    pub reports: Vec<MutantReport>,
}

impl MutationSummary {
    pub fn killed(&self) -> usize {
        self.reports.iter().filter(|r| r.outcome == MutantOutcome::Killed).count()
    }
    pub fn equivalent(&self) -> usize {
        self.reports.iter().filter(|r| r.outcome == MutantOutcome::Equivalent).count()
    }
    pub fn survived(&self) -> usize {
        self.reports.iter().filter(|r| r.outcome == MutantOutcome::Survived).count()
    }
    pub fn timed_out(&self) -> usize {
        self.reports.iter().filter(|r| r.outcome == MutantOutcome::TimedOut).count()
    }
}

/// Collect in-scope declared `#[mutator]` function names and `#[check_mutations]` targets.
pub fn collect_mutation_metadata(
    modules: &[ast::Module],
) -> Result<(Vec<MutationTarget>, HashSet<String>, HashSet<String>)> {
    let mut targets = Vec::new();
    let mut skip_fns = HashSet::new();
    let mut mutator_fns = HashSet::new();

    for m in modules {
        for d in &m.decls {
            let mut cur = d;
            let mut attrs = Vec::new();
            while let ast::Decl::Attributed { attrs: a, inner } = cur {
                attrs.extend(a.iter().cloned());
                cur = inner;
            }
            let Some(name) = decl_subject_name(cur) else {
                continue;
            };
            let qname = format!("{}.{}", m.name.text, name);
            for a in &attrs {
                match a.name().as_str() {
                    "mutator" => {
                        validate_mutator_attr(a)?;
                        mutator_fns.insert(name.clone());
                        mutator_fns.insert(qname.clone());
                    }
                    "skip_mutations" => {
                        validate_skip_mutations_attr(a)?;
                        skip_fns.insert(qname.clone());
                    }
                    "check_mutations" => {
                        let spec = parse_check_mutations_attr(a)?;
                        targets.push(MutationTarget {
                            module: m.name.text.clone(),
                            fn_name: name.clone(),
                            spec,
                        });
                    }
                    _ => {}
                }
            }
        }
    }


    Ok((targets, skip_fns, mutator_fns))
}


#[crate::grows_stack]
fn unwrap_decl_equation(d: &ast::Decl) -> Option<&ast::Equation> {
    match d {
        ast::Decl::Attributed { inner, .. } => unwrap_decl_equation(inner),
        ast::Decl::Equation { modifier: None, eq } => Some(&**eq),
        _ => None,
    }
}


#[crate::grows_stack]
fn replace_decl_equation_body(d: &mut ast::Decl, new_body: ast::Term) {
    match d {
        ast::Decl::Attributed { inner, .. } => replace_decl_equation_body(inner, new_body),
        ast::Decl::Equation { eq, .. } => std::sync::Arc::make_mut(eq).body = new_body,
        _ => {}
    }
}

/// Build an equivalence-checking module cloning `fn_name` as `__orig_<fn>` and
/// `__mut_<fn>`, plus a `proof __equiv_check ... = by bv_decide` if the target
/// function has a simple bit-vector signature. Returns `None` if the function
/// is outside the bit-vector fragment.
pub fn build_bv_equiv_check_modules(
    orig_modules: &[ast::Module],
    mut_modules: &[ast::Module],
    target_module: &str,
    target_fn: &str,
) -> Option<Vec<ast::Module>> {
    let m_idx = orig_modules.iter().position(|m| m.name.text == target_module)?;
    let orig_m = &orig_modules[m_idx];
    let mut_m = &mut_modules[m_idx];

    // Find signature & single equation of `target_fn`
    let mut sig_ty: Option<ast::Type> = None;
    let mut orig_eq: Option<ast::Equation> = None;
    let mut mut_eq: Option<ast::Equation> = None;
    let mut sig_span = Span::new(1, 1);
    for d in &orig_m.decls {
        let mut cur = d;
        while let ast::Decl::Attributed { inner, .. } = cur {
            cur = inner;
        }
        match cur {
            ast::Decl::ValueSig { name, modifier: None, ty, span, .. } if name.text == target_fn => {
                sig_ty = Some(ty.clone());
                sig_span = *span;
            }
            ast::Decl::Equation { modifier: None, eq } if eq.name.text == target_fn => {
                if orig_eq.is_some() {
                    return None; // multi-clause
                }
                orig_eq = Some((**eq).clone());
            }
            _ => {}
        }
    }
    for d in &mut_m.decls {
        if let Some(eq) = unwrap_decl_equation(d) {
            if eq.name.text == target_fn {
                mut_eq = Some(eq.clone());
            }
        }
    }

    let (ty, mut oeq, mut meq) = (sig_ty?, orig_eq?, mut_eq?);
    let (param_tys, ret_ty) = split_simple_bv_fn_ty(&ty)?;
    if param_tys.is_empty() || param_tys.len() != oeq.pats.len() || meq.pats.len() != param_tys.len()
    {
        return None;
    }
    let _ = ret_ty;

    let orig_name = format!("__cinch_equiv_orig_{}", target_fn.replace('-', "_"));
    let mut_name = format!("__cinch_equiv_mut_{}", target_fn.replace('-', "_"));
    oeq.name.text = orig_name.clone();
    meq.name.text = mut_name.clone();

    let mut check_mods = orig_modules.to_vec();
    let cm = &mut check_mods[m_idx];
    cm.decls.push(ast::Decl::ValueSig {
        name: ast::Name::new(&orig_name, sig_span),
        modifier: None,
        ty: ty.clone(),
        span: sig_span,
    });
    cm.decls.push(ast::Decl::Equation {
        modifier: None,
        eq: std::sync::Arc::new(oeq),
    });
    cm.decls.push(ast::Decl::ValueSig {
        name: ast::Name::new(&mut_name, sig_span),
        modifier: None,
        ty: ty.clone(),
        span: sig_span,
    });
    cm.decls.push(ast::Decl::Equation {
        modifier: None,
        eq: std::sync::Arc::new(meq),
    });

    // Synthesize:
    //   proof __cinch_equiv_proof : (p0 : T0) -> ... -> Eq (__orig p0 ...) (__mut p0 ...)
    //   proof __cinch_equiv_proof p0 ... = by bv_decide
    let arg_names: Vec<String> = (0..param_tys.len()).map(|i| format!("__eq_p{i}")).collect();
    let make_ty_call = |fname: &str| {
        let mut t = ast::Type::Var(ast::Name::new(fname, sig_span), sig_span);
        for a in &arg_names {
            t = ast::Type::App(
                Box::new(t),
                Box::new(ast::Type::Var(ast::Name::new(a, sig_span), sig_span)),
                sig_span,
            );
        }
        t
    };
    let eq_con = ast::Type::Con(
        ast::ConPath {
            segments: vec![ast::Name::new("Eq", sig_span)],
        },
        sig_span,
    );
    let eq_goal = ast::Type::App(
        Box::new(ast::Type::App(
            Box::new(eq_con),
            Box::new(make_ty_call(&orig_name)),
            sig_span,
        )),
        Box::new(make_ty_call(&mut_name)),
        sig_span,
    );
    let mut proof_ty = eq_goal;
    for (aname, pty) in arg_names.iter().zip(param_tys.iter()).rev() {
        proof_ty = ast::Type::DepFun(
            ast::Name::new(aname, sig_span),
            Box::new(pty.clone()),
            None,
            Box::new(proof_ty),
            sig_span,
        );
    }
    let proof_name = format!("__cinch_equiv_proof_{}", target_fn.replace('-', "_"));
    cm.decls.push(ast::Decl::ValueSig {
        name: ast::Name::new(&proof_name, sig_span),
        modifier: Some(ast::Name::new("proof", sig_span)),
        ty: proof_ty,
        span: sig_span,
    });
    cm.decls.push(ast::Decl::Equation {
        modifier: Some(ast::Name::new("proof", sig_span)),
        eq: std::sync::Arc::new(ast::Equation {
            attrs: Vec::new(),
            name: ast::Name::new(&proof_name, sig_span),
            pats: arg_names
                .iter()
                .map(|a| ast::Pat::Var(ast::Name::new(a, sig_span), sig_span))
                .collect(),
            guard: None,
            body: ast::Term::App(
                Box::new(ast::Term::Var(ast::VarPath {
                    quals: Vec::new(),
                    name: ast::Name::new("by", sig_span),
                })),
                vec![ast::Term::Var(ast::VarPath {
                    quals: Vec::new(),
                    name: ast::Name::new("bv_decide", sig_span),
                })],
                sig_span,
            ),
            locals: Vec::new(),
            span: sig_span,
        }),
    });

    Some(check_mods)
}

fn is_bv_scalar_type(ty: &ast::Type) -> bool {
    match ty {
        ast::Type::Con(cp, _) => {
            cp.segments.len() == 1
                && matches!(
                    cp.segments[0].text.as_str(),
                    "Bool" | "U8" | "U16" | "U32" | "U64" | "I8" | "I16" | "I32" | "I64"
                )
        }
        _ => false,
    }
}

fn split_simple_bv_fn_ty(ty: &ast::Type) -> Option<(Vec<ast::Type>, ast::Type)> {
    let mut params = Vec::new();
    let mut cur = ty;
    loop {
        match cur {
            ast::Type::DepFun(_, dom, _, cod, _) => {
                if !is_bv_scalar_type(dom) {
                    return None;
                }
                params.push((**dom).clone());
                cur = cod;
            }
            ast::Type::Fun { arg, res, .. } => {
                if !is_bv_scalar_type(arg) {
                    return None;
                }
                params.push((**arg).clone());
                cur = res;
            }
            other => {
                if is_bv_scalar_type(other) {
                    return Some((params, other.clone()));
                }
                return None;
            }
        }
    }
}
