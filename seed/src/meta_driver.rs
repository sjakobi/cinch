//! Relational metaprogramming compiler driver bridge (Step 1–2 pipeline).
//!
//! Coordinates AST collection (`meta` rules, lints, tables, lattices, attrs,
//! facts, snapshots, `use meta`, `meta test`), Step 1 & Step 2a/2b table
//! population, `meta_stratify -> meta_plan -> meta_eval` orchestration, pure
//! sandbox `meta fn` evaluation, `compiler/*` sink materialization (capability
//! authorization, orphan checking, `HideSymbol` lexical subtraction, `Diagnostic`
//! filtering), and the in-memory `meta test` runner.

use crate::ast;
use crate::lexer::Span;
use crate::meta_eval::{MetaEngine, ProvenanceArena};
use crate::meta_tables::{
    ast_type_to_lattice_kind, ast_type_to_meta_col_type, meta_hash_64, parse_meta_table_attrs,
    AttrTargetSite, MetaColType, MetaValue, TableRegistry, TableStep,
};
use crate::{Error, Result};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

/// Payload arena for lossless AST syntax (`Decls`, `Code`) carried through
/// relational tuples (`MetaValue::Adt`) between `meta fn` / `quote-*` and
/// `compiler/*` sinks. A quoted type is its canonical text (`crate::type_expr`);
/// the identities that text names by handle are kept here, per compilation.
#[derive(Clone, Debug, Default)]
pub struct AstPayloadArena {
    pub decls: Vec<Vec<ast::Decl>>,
    pub exprs: Vec<ast::Term>,
    /// The identities `TypeExpr` texts name by handle (`crate::type_expr`).
    pub(crate) type_handles: crate::type_expr::Handles,
}

impl AstPayloadArena {
    pub fn push_decls(&mut self, ds: Vec<ast::Decl>) -> MetaValue {
        let id = self.decls.len() as u128;
        self.decls.push(ds);
        MetaValue::Adt {
            ctor: "__meta_ast_decls".into(),
            tag: 9001,
            fields: vec![MetaValue::Nat(id)],
        }
    }

    pub fn push_expr(&mut self, t: ast::Term) -> MetaValue {
        let id = self.exprs.len() as u128;
        self.exprs.push(t);
        MetaValue::Adt {
            ctor: "__meta_ast_expr".into(),
            tag: 9002,
            fields: vec![MetaValue::Nat(id)],
        }
    }

    pub fn get_decls(&self, val: &MetaValue) -> Option<&[ast::Decl]> {
        match val {
            MetaValue::Adt { ctor, tag: 9001, fields } if ctor == "__meta_ast_decls" => {
                if let Some(MetaValue::Nat(id)) = fields.first() {
                    return self.decls.get(*id as usize).map(Vec::as_slice);
                }
                None
            }
            _ => None,
        }
    }

    pub fn get_expr(&self, val: &MetaValue) -> Option<&ast::Term> {
        match val {
            MetaValue::Adt { ctor, tag: 9002, fields } if ctor == "__meta_ast_expr" => {
                if let Some(MetaValue::Nat(id)) = fields.first() {
                    return self.exprs.get(*id as usize);
                }
                None
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct MetaAttrDef {
    pub name: String,
    pub module: String,
    pub targets: Vec<AttrTargetSite>,
    pub payload: Option<ast::Type>,
    pub params: Vec<(String, MetaColType)>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct CollectedMetaRule {
    pub module: String,
    pub attrs: Vec<ast::Attribute>,
    pub scoped: bool,
    pub is_lint: bool,
    pub name: String,
    pub body: ast::Term,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct CollectedMetaFact {
    pub module: String,
    pub scoped: bool,
    pub table: ast::TableRef,
    pub payload: ast::FactPayload,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct CollectedMetaSnapshot {
    pub module: String,
    pub name: String,
    pub options: Vec<(ast::Name, ast::Term)>,
    pub table: Option<ast::ConPath>,
    pub source: Option<ast::Term>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct UseMetaEntry {
    pub plugin_module: String,
    pub alias: Option<String>,
    pub args: Vec<ast::Term>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct HiddenSymbolEntry {
    pub symbol: String,
    pub reason: String,
    pub span: Span,
    pub derivation: Option<u32>,
    pub trace_summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuggestEdit {
    pub module: Option<String>,
    pub span: Span,
    pub replacement: String,
    pub description: String,
    pub verified: Option<bool>,
}

/// Find `(start_byte, end_byte)` in `source` corresponding to `edit.span` (1-based line, col).
pub fn suggest_edit_byte_range(source: &str, span: Span) -> Option<(usize, usize)> {
    let target_line = span.line().max(1) as usize;
    let target_col = span.col().max(1) as usize;
    let mut cur_line = 1usize;
    let mut line_start = 0usize;
    for (idx, ch) in source.char_indices() {
        if cur_line == target_line {
            break;
        }
        if ch == '\n' {
            cur_line += 1;
            line_start = idx + 1;
        }
    }
    if cur_line != target_line || line_start > source.len() {
        return None;
    }
    let line_slice = &source[line_start..];
    let line_end_rel = line_slice.find('\n').unwrap_or(line_slice.len());
    let line_str = &line_slice[..line_end_rel];
    let mut col = 1usize;
    let mut start_rel = line_str.len();
    for (i, _) in line_str.char_indices() {
        if col == target_col {
            start_rel = i;
            break;
        }
        col += 1;
    }
    if col < target_col {
        return None;
    }
    let start_byte = line_start + start_rel;
    let rest = &source[start_byte..];
    let len = if rest.starts_with('"') {
        let mut esc = false;
        let mut end = 1usize;
        for (i, ch) in rest[1..].char_indices() {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                end = 1 + i + 1;
                break;
            }
        }
        end.min(rest.len())
    } else if rest.starts_with('\'') {
        let mut end = 1usize;
        for (i, ch) in rest[1..].char_indices() {
            if !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '/' | '.')) {
                break;
            }
            end = 1 + i + ch.len_utf8();
        }
        end
    } else {
        let mut end = 0usize;
        for (i, ch) in rest.char_indices() {
            if !(ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '/' | '.')) {
                break;
            }
            end = i + ch.len_utf8();
        }
        if end == 0 {
            rest.chars().next().map(|c| c.len_utf8()).unwrap_or(0)
        } else {
            end
        }
    };
    Some((start_byte, (start_byte + len).min(source.len())))
}

/// Apply one `SuggestEdit` in memory, returning `(start_byte, end_byte, new_source)`.
pub fn apply_suggest_edit_to_source(
    source: &str,
    edit: &SuggestEdit,
) -> Option<(usize, usize, String)> {
    let (start, end) = suggest_edit_byte_range(source, edit.span)?;
    let mut out = String::with_capacity(source.len() + edit.replacement.len());
    out.push_str(&source[..start]);
    out.push_str(&edit.replacement);
    out.push_str(&source[end..]);
    Some((start, end, out))
}

/// Verify a `SuggestEdit` by applying it in memory and running parse + layout + typecheck
/// (`check_program_multi_diag` with `run_meta_tests = false`).
pub fn verify_suggested_edit(
    source: &str,
    module_name: &str,
    extra_modules: &[ast::Module],
    prelude: &[ast::Module],
    edit: &SuggestEdit,
) -> bool {
    verify_suggested_edit_with_ctx(
        source,
        module_name,
        extra_modules,
        prelude,
        edit,
        &HashMap::new(),
        &HashMap::new(),
    )
    .is_ok()
}

pub fn verify_suggested_edit_result(
    source: &str,
    module_name: &str,
    extra_modules: &[ast::Module],
    prelude: &[ast::Module],
    edit: &SuggestEdit,
) -> std::result::Result<(), String> {
    verify_suggested_edit_with_ctx(
        source,
        module_name,
        extra_modules,
        prelude,
        edit,
        &HashMap::new(),
        &HashMap::new(),
    )
}

pub fn verify_suggested_edit_with_ctx(
    source: &str,
    module_name: &str,
    extra_modules: &[ast::Module],
    prelude: &[ast::Module],
    edit: &SuggestEdit,
    fixities: &HashMap<String, crate::parser::FixityTable>,
    module_owners: &HashMap<String, String>,
) -> std::result::Result<(), String> {
    let (_, _, edited) = apply_suggest_edit_to_source(source, edit)
        .ok_or_else(|| "invalid SuggestEdit span".to_string())?;
    verify_edited_source_with_ctx(
        &edited,
        module_name,
        extra_modules,
        prelude,
        fixities,
        module_owners,
    )
}

pub fn verify_edited_source_with_ctx(
    edited: &str,
    module_name: &str,
    extra_modules: &[ast::Module],
    prelude: &[ast::Module],
    fixities: &HashMap<String, crate::parser::FixityTable>,
    module_owners: &HashMap<String, String>,
) -> std::result::Result<(), String> {
    let toks = crate::lexer::lex(edited).map_err(|e| format!("lex: {e}"))?;
    let laid = crate::layout::layout(toks).map_err(|e| format!("layout: {e}"))?;
    let root_fix = fixities.get(module_name).cloned().unwrap_or_default();
    let parsed = crate::parser::parse_modules_with_root(
        &laid,
        module_name,
        &root_fix,
        fixities,
    )
    .map_err(|e| format!("parse: {e}"))?;
    if parsed.modules.is_empty() {
        return Err("no modules parsed".to_string());
    }
    let edited_names: HashSet<String> = parsed
        .modules
        .iter()
        .map(|m| m.name.text.clone())
        .collect();
    let mut modules: Vec<ast::Module> = extra_modules
        .iter()
        .filter(|m| !edited_names.contains(&m.name.text))
        .cloned()
        .collect();
    modules.extend(parsed.modules);
    let mut hashes = HashMap::new();
    let mut files = HashMap::new();
    for m in &modules {
        hashes.insert(m.name.text.clone(), "verify-edit".to_string());
        files.insert(m.name.text.clone(), format!("{}.cinch", m.name.text));
    }
    let cap = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let mut scx = crate::check::StagingCx::default();
    scx.fixities = parsed.fixities;
    scx.files = files;
    scx.module_owners = module_owners.clone();
    scx.entry_modules = edited_names.into_iter().collect();
    scx.run_meta_tests = false;
    scx.captured_meta_diagnostics = Some(cap.clone());
    let owned_prelude;
    let eff_prelude = if prelude.is_empty() {
        owned_prelude = crate::driver::parse_prelude(&[])
            .map(|p| p.modules)
            .unwrap_or_default();
        owned_prelude.as_slice()
    } else {
        prelude
    };
    let check_res = if prelude.is_empty() {
        let mut no_prelude = HashMap::new();
        for m in &modules {
            no_prelude.insert(m.name.text.clone(), String::new());
        }
        crate::check::check_program_multi_full_with_preludes(
            eff_prelude,
            &modules,
            &hashes,
            &scx,
            &[],
            &crate::core::TargetProfile::native(),
            &no_prelude,
        )
    } else {
        crate::check::check_program_multi_diag(eff_prelude, &modules, &hashes, &scx)
    };
    match check_res {
        Ok(_) => {
            let guard = cap.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(err) = guard
                .iter()
                .find(|d| d.severity.eq_ignore_ascii_case("Error"))
            {
                Err(format!("meta diagnostic error: {}: {}", err.code, err.message))
            } else {
                Ok(())
            }
        }
        Err(e) => Err(format!("check: {e}")),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaArtifactRecord {
    pub module: String,
    pub rel_path: String,
    pub content: String,
    pub format: String,
    pub derivation: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedOptHint {
    pub fn_name: String,
    pub hint: String,
    pub payload: String,
    pub module: String,
}

#[derive(Clone, Debug)]
pub struct MetaDiagnosticRecord {
    pub severity: String,
    pub code: String,
    pub module: String,
    pub span: Span,
    pub message: String,
    pub notes: Vec<(Span, String)>,
    pub target: Option<String>,
    pub derivation: Option<u32>,
    pub code_flow: Vec<(Span, String)>,
    pub suggest_edit: Option<SuggestEdit>,
}

/// Complete relational metaprogramming state attached to `Checker`.
#[derive(Clone, Debug, Default)]
pub struct MetaState {
    pub tables: Vec<(String, Vec<ast::Attribute>, ast::Name, Vec<ast::FieldDecl>, Span)>,
    pub lattices: Vec<(
        String,
        Vec<ast::Attribute>,
        ast::Name,
        Vec<ast::TypeBinder>,
        ast::Type,
        Span,
    )>,
    pub attr_defs: HashMap<String, MetaAttrDef>,
    pub rules: Vec<CollectedMetaRule>,
    pub facts: Vec<CollectedMetaFact>,
    pub snapshots: Vec<CollectedMetaSnapshot>,
    pub use_metas: HashMap<String, Vec<UseMetaEntry>>,
    pub tests: Vec<(String, String, ast::Term, Span)>,
    pub meta_fn_names: HashSet<(String, String)>,
    pub source_decls_snap: Vec<(String, Vec<(Vec<ast::Attribute>, ast::Decl)>)>,
    /// Each module's own attributes (`#![safe]`, and the outer attributes
    /// of a nested `module` block), for `meta/modules.attrs`.
    pub module_attrs: HashMap<String, Vec<ast::Attribute>>,
    /// The type declarations `compiler/TypeDecl` rows generated, by target
    /// module, flattened as `source_decls_snap` is: their `deriving`
    /// clauses request derived instances exactly as a source type's do.
    pub generated_type_decls: Vec<(String, Vec<(Vec<ast::Attribute>, ast::Decl)>)>,
    pub hidden_symbols: HashMap<String, Vec<HiddenSymbolEntry>>,
    pub meta_diagnostics: Vec<MetaDiagnosticRecord>,
    pub allow_lints: HashSet<(String, Option<String>)>,
    pub allow_lint_details: HashMap<(String, Option<String>), (Option<String>, Span)>,
    pub deny_lints: HashSet<(String, Option<String>)>,
    pub derivation_arena: ProvenanceArena,
    pub ast_payloads: AstPayloadArena,
    pub last_tables: HashMap<String, Vec<Vec<MetaValue>>>,
    pub last_registry: Option<TableRegistry>,
    pub derived_names: HashSet<(String, String)>,
    pub emitted_sink_keys: HashSet<u64>,
    pub executed_rules: bool,
    pub meta_artifacts: Vec<MetaArtifactRecord>,
    pub opt_hints: Vec<AppliedOptHint>,
    pub(crate) open_variants: HashMap<String, Vec<(String, String, Option<crate::interface::JsonValue>)>>,
    /// The identity of every table's row type: the built-in
    /// `meta/*`/`compiler/*` rows, `attr/*` and `snapshot/*` rows, and each
    /// user `meta table`'s record.
    pub row_types: BTreeSet<String>,
    /// The `(module, name)` of each user `meta table` that declares its row
    /// record.
    pub user_row_types: HashSet<(String, String)>,
    /// The compiled closure of every rule site, by the site's index (the
    /// planner's `MetaExpr::Closure` site).
    pub sites: Vec<Option<MetaSiteFn>>,
    /// The first site index and the site count of every rule checked in
    /// this program, by `(module, rule name)`: the stable identity a rule
    /// read from a package interface resolves its sites through.
    pub rule_sites: HashMap<(String, String), (u32, u32)>,
    /// The checked code of the rules' hidden typing definitions and their
    /// hoisted lambdas, which the site closures run.
    pub site_fns: HashMap<String, crate::core::FnDef>,
    /// The types the checker inferred for the site lambdas of the rule body
    /// being checked, by site tag, and whether each takes a `RuleSite`;
    /// read once the body is checked.
    pub site_types: Vec<(String, crate::types::Ty, bool)>,
    /// The module each site of the rule body being checked was written in,
    /// by site tag, where it is not the rule's own: a site from a query
    /// function the rule inlined resolves its names in that function's
    /// module.
    pub site_modules: HashMap<String, String>,
}

/// One rule site's compiled closure: the hoisted lambda, its parameter
/// types (the rule binders it reads), its result type, and the rule it
/// belongs to (for the context functions that read the current rule).
#[derive(Clone, Debug)]
pub struct MetaSiteFn {
    pub fn_id: crate::core::GlobalId,
    pub params: Vec<Option<crate::types::Ty>>,
    pub result: Option<crate::types::Ty>,
    pub module: String,
    pub span: Span,
    /// Whether the site takes the rule's `RuleSite` as its first argument.
    pub context: bool,
}

impl MetaState {
    /// The `compiler/HideSymbol` entry hiding the qualified meta symbol
    /// `symbol` (`Helper/secret-api`) in `module`. The comparison is exact: a
    /// same-named member of another module is a different symbol. Every
    /// entry is qualified, because the sink refuses a bare name.
    pub fn is_symbol_hidden(&self, module: &str, symbol: &str) -> Option<&HiddenSymbolEntry> {
        self.hidden_symbols
            .get(module)
            .and_then(|entries| entries.iter().find(|e| e.symbol == symbol))
    }

    /// `is_symbol_hidden` for the declaration `name` of `def_module` that a
    /// reference in `in_module` resolved to.
    pub fn is_symbol_hidden_resolved(
        &self,
        in_module: &str,
        def_module: &str,
        name: &str,
    ) -> Option<&HiddenSymbolEntry> {
        self.is_symbol_hidden(in_module, &crate::meta_tables::qualified_meta_symbol(def_module, name))
    }

    pub fn active_plugins_for(&self, module: &str, scx_uses: &HashMap<String, Vec<String>>) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(entries) = self.use_metas.get(module) {
            for e in entries {
                if !out.contains(&e.plugin_module) {
                    out.push(e.plugin_module.clone());
                }
            }
        }
        if let Some(extra) = scx_uses.get(module) {
            for p in extra {
                if !out.contains(p) {
                    out.push(p.clone());
                }
            }
        }
        out
    }

    pub fn any_uses_plugin(&self, plugin: &str, scx_uses: &HashMap<String, Vec<String>>) -> bool {
        self.use_metas
            .values()
            .any(|v| v.iter().any(|e| e.plugin_module == plugin))
            || scx_uses.values().any(|v| v.iter().any(|p| p == plugin))
    }

    pub fn plugin_authorized_for_target(
        &self,
        plugin: &str,
        target_module: &str,
        scx_uses: &HashMap<String, Vec<String>>,
    ) -> bool {
        if plugin == target_module {
            return true;
        }
        self.use_metas
            .get(target_module)
            .is_some_and(|v| v.iter().any(|e| e.plugin_module == plugin))
            || scx_uses
                .get(target_module)
                .is_some_and(|v| v.iter().any(|p| p == plugin))
    }
}

/// Built-in non-meta and meta attribute spellings recognized across declarations.
pub const BUILTIN_META_AND_CORE_ATTRS: &[&str] = &[
    "meta",
    "weight",
    "likely",
    "unlikely",
    "cold",
    "inline",
    "noinline",
    "unroll",
    "multiversion",
    "specialize",
    "pure",
    "safe",
    "no-alloc",
    "noalloc",
    "zero-assumptions",
    "reads-pii",
    "route",
    "codec",
    "critical",
    "test",
    "test_only",
    "bench_only",
    "cfg",
    "derive",
    "direct",
    "diverges",
    "decreases",
    "hotpatch",
    "global-allocator",
    "mutator",
    "capability",
    "multishot",
    "reclaim",
    "repr",
    "role",
    "packed",
    "align",
    "fip",
    "alloc",
    "key",
    "check",
    "foreign-key",
    "private",
    "lsp-badge",
    "widen-after",
    "check-conflicts",
    "unchecked-lattice",
    "allow",
    "deny",
    "materialize",
    "meta-limit",
    "profile",
    "deny-warnings",
    "stack",
    "recursion",
    "rewrite",
    "invariant",
    "liveness",
    "recurrence",
    "refines",
];

pub fn levenshtein(a: &str, b: &str) -> usize {
    let ab: Vec<char> = a.chars().collect();
    let bb: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=bb.len()).collect();
    let mut curr = vec![0usize; bb.len() + 1];
    for (i, ac) in ab.iter().enumerate() {
        curr[0] = i + 1;
        for (j, bc) in bb.iter().enumerate() {
            let cost = usize::from(ac != bc);
            curr[j + 1] = (prev[j + 1] + 1)
                .min(curr[j] + 1)
                .min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[bb.len()]
}

pub fn suggest_attr_typo<'a>(unknown: &str, extras: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut best: Option<(usize, String)> = None;
    for cand in BUILTIN_META_AND_CORE_ATTRS.iter().copied().chain(extras) {
        if cand == unknown {
            continue;
        }
        let d = levenshtein(unknown, cand);
        if d <= 2 {
            if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                best = Some((d, cand.to_string()));
            }
        }
    }
    best.map(|(_, s)| s)
}

/// Split attribute arguments `(a, "b,c", d)` respecting string quotes and nested parens/brackets.
pub fn split_attr_args(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut escape = false;
    let mut depth = 0usize;
    for ch in trimmed.chars() {
        if in_str {
            cur.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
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
    let piece = cur.trim().to_string();
    if !piece.is_empty() {
        out.push(piece);
    }
    out
}

/// An attribute as the relational `Attr` record (`data/reflect.Attr`): its
/// name and its arguments, each parsed into an `AttrArg`.
pub fn attr_value(attr: &ast::Attribute) -> MetaValue {
    MetaValue::Record {
        fields: vec![
            ("name".to_string(), MetaValue::String(attr.name())),
            ("args".to_string(), MetaValue::List(attr_arg_values(attr.args.as_deref()))),
        ],
    }
}

/// Attributes as a list of `Attr` records, in source order.
pub fn attr_values(attrs: &[ast::Attribute]) -> Vec<MetaValue> {
    attrs.iter().map(attr_value).collect()
}

/// The arguments of an attribute as `AttrArg` values: the comma-separated
/// items between its parentheses, or the one value after `#[name=...]`.
pub fn attr_arg_values(raw: Option<&str>) -> Vec<MetaValue> {
    match raw {
        None => Vec::new(),
        Some(raw) => match raw.trim().strip_prefix('=') {
            Some(value) => vec![attr_arg_value(value)],
            None => split_attr_args(raw).iter().map(|item| attr_arg_value(item)).collect(),
        },
    }
}

/// One attribute argument as an `AttrArg`: a whole string literal, an
/// integer or boolean literal, a bare name, `key = value`, a nested call
/// `name(args)`, or, for anything else, its source text.
#[crate::grows_stack]
pub fn attr_arg_value(item: &str) -> MetaValue {
    use crate::known;
    let ctor = |identity: &str, tag: u32, fields: Vec<MetaValue>| MetaValue::Adt { ctor: identity.to_string(), tag, fields };
    let item = item.trim();
    if let Some(text) = whole_string_literal(item) {
        return ctor(known::ATTR_STRING, 2, vec![MetaValue::String(text)]);
    }
    if let Ok(n) = item.parse::<i128>() {
        return ctor(known::ATTR_INT, 3, vec![MetaValue::Int(n)]);
    }
    match item {
        "True" | "true" => return ctor(known::ATTR_BOOL, 4, vec![MetaValue::Bool(true)]),
        "False" | "false" => return ctor(known::ATTR_BOOL, 4, vec![MetaValue::Bool(false)]),
        _ => {}
    }
    if is_attr_name(item) {
        return ctor(known::ATTR_FLAG, 0, vec![MetaValue::String(item.to_string())]);
    }
    if let Some((key, value)) = split_keyed_attr_arg(item) {
        return ctor(known::ATTR_KEYED, 1, vec![MetaValue::String(key.to_string()), attr_arg_value(value)]);
    }
    if let Some((name, inner)) = item.split_once('(').filter(|(name, inner)| {
        is_attr_name(name) && inner.ends_with(')') && balanced_attr_text(&inner[..inner.len() - 1])
    }) {
        let args = split_attr_args(&inner[..inner.len() - 1]).iter().map(|a| attr_arg_value(a)).collect();
        return ctor(known::ATTR_CALL, 5, vec![MetaValue::String(name.to_string()), MetaValue::List(args)]);
    }
    ctor(known::ATTR_TEXT, 6, vec![MetaValue::String(item.to_string())])
}

/// A name an attribute argument may be: a (possibly qualified) identifier
/// such as `flatten`, `meta-cartesian`, `C` or `text/show/Show`.
fn is_attr_name(text: &str) -> bool {
    let mut chars = text.chars();
    matches!(chars.next(), Some(c) if c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/' | '.' | '\'' | '?' | '!'))
        && !text.ends_with(['-', '/', '.'])
}

/// The text of `item` when all of it is one string literal, unescaped.
fn whole_string_literal(item: &str) -> Option<String> {
    let inner = item.strip_prefix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return (at + 1 == inner.len()).then_some(out),
            '\\' => match chars.next().map(|(_, e)| e) {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => return None,
            },
            _ => out.push(c),
        }
    }
    None
}

/// `key = value` at the item's top level: an `=` outside any string or
/// bracket that is not part of `==`, `/=`, `<=`, `>=` or `!=`.
fn split_keyed_attr_arg(item: &str) -> Option<(&str, &str)> {
    let bytes = item.as_bytes();
    let (mut depth, mut in_str, mut escape) = (0usize, false, false);
    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            match b {
                _ if escape => escape = false,
                b'\\' => escape = true,
                b'"' => in_str = false,
                _ => {}
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'=' if depth == 0 => {
                let before = i.checked_sub(1).map(|j| bytes[j]);
                let after = bytes.get(i + 1).copied();
                if after == Some(b'=') || matches!(before, Some(b'=' | b'/' | b'<' | b'>' | b'!')) {
                    return None;
                }
                let key = item[..i].trim();
                return is_attr_name(key).then(|| (key, item[i + 1..].trim()));
            }
            _ => {}
        }
    }
    None
}

/// Whether brackets balance in `text` outside its string literals, so a
/// trailing `)` closes the call's own `(`.
fn balanced_attr_text(text: &str) -> bool {
    let (mut depth, mut in_str, mut escape) = (0i64, false, false);
    for c in text.chars() {
        if in_str {
            match c {
                _ if escape => escape = false,
                '\\' => escape = true,
                '"' => in_str = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && !in_str
}

/// Strip an optional `param = ` prefix and decode an attribute argument according to `col_ty`.
pub fn parse_attr_arg_for_col(raw: &str, col_name: &str, col_ty: &MetaColType) -> MetaValue {
    let val_part = raw
        .trim()
        .strip_prefix(col_name)
        .and_then(|rest| rest.trim_start().strip_prefix('='))
        .map(str::trim)
        .unwrap_or_else(|| raw.trim());
    let trimmed = val_part
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(val_part)
        .trim();
    let unquote = |s: &str| -> Option<String> {
        let inner = s.strip_prefix('"')?.strip_suffix('"')?;
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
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
    };
    match col_ty {
        MetaColType::AttrArg => attr_arg_value(val_part),
        MetaColType::List(item) if matches!(**item, MetaColType::AttrArg) => MetaValue::List(attr_arg_values(Some(raw))),
        MetaColType::String => {
            MetaValue::String(unquote(trimmed).unwrap_or_else(|| trimmed.to_string()))
        }
        MetaColType::Nat => trimmed
            .parse::<u128>()
            .map(MetaValue::Nat)
            .unwrap_or_else(|_| MetaValue::String(trimmed.to_string())),
        MetaColType::Int => trimmed
            .parse::<i128>()
            .map(MetaValue::Int)
            .unwrap_or_else(|_| MetaValue::String(trimmed.to_string())),
        MetaColType::Bool => match trimmed {
            "True" | "true" => MetaValue::Bool(true),
            "False" | "false" => MetaValue::Bool(false),
            _ => MetaValue::String(trimmed.to_string()),
        },
        MetaColType::Symbol => MetaValue::Symbol(
            unquote(trimmed)
                .unwrap_or_else(|| trimmed.strip_prefix('\'').unwrap_or(trimmed).to_string()),
        ),
        _ => {
            if let Some(s) = unquote(trimmed) {
                MetaValue::String(s)
            } else if let Some(sym) = trimmed.strip_prefix('\'') {
                MetaValue::Symbol(sym.to_string())
            } else if trimmed == "True" || trimmed == "true" {
                MetaValue::Bool(true)
            } else if trimmed == "False" || trimmed == "false" {
                MetaValue::Bool(false)
            } else if let Ok(n) = trimmed.parse::<u128>() {
                MetaValue::Nat(n)
            } else if let Ok(i) = trimmed.parse::<i128>() {
                MetaValue::Int(i)
            } else {
                MetaValue::Symbol(trimmed.to_string())
            }
        }
    }
}

/// Validate a user-declared `meta attr` attachment against site and payload constraints.
pub fn validate_user_attr_attachment(
    def: &MetaAttrDef,
    site: AttrTargetSite,
    attr: &ast::Attribute,
) -> Result<()> {
    if !def.targets.is_empty() && !def.targets.contains(&AttrTargetSite::Any) && !def.targets.contains(&site) {
        let form = if def.params.is_empty() && def.payload.is_none() {
            format!("#[{}]", def.name)
        } else {
            format!("#[{}(...)]", def.name)
        };
        let allowed = def.targets.iter().map(|t| t.describe()).collect::<Vec<_>>().join(" or to ");
        return Err(Error::at(attr.span, format!("`{form}` attaches to {allowed}")));
    }

    let raw_args = attr.args.as_deref().unwrap_or("").trim();
    if def.params.is_empty() && def.payload.is_none() {
        if !raw_args.is_empty() {
            return Err(Error::at(
                attr.span,
                format!("`#[{}]` takes no arguments", def.name),
            ));
        }
        return Ok(());
    }

    if let Some(payload_ty) = &def.payload {
        // A list payload may be empty; its attribute's rules judge that.
        let is_list = matches!(crate::meta_tables::ast_type_to_meta_col_type(payload_ty), MetaColType::List(_));
        if raw_args.is_empty() && !is_list {
            return Err(Error::at(
                attr.span,
                format!("`#[{}]` requires a payload argument", def.name),
            ));
        }
        validate_attr_payload_value(payload_ty, raw_args, &def.name, attr.span)?;
    } else if !def.params.is_empty() {
        if raw_args.is_empty() {
            return Err(Error::at(
                attr.span,
                format!(
                    "`#[{}]` requires {} parameter argument(s)",
                    def.name,
                    def.params.len()
                ),
            ));
        }
        let parts = if def.params.len() == 1 {
            vec![raw_args.to_string()]
        } else {
            split_attr_args(raw_args)
        };
        if parts.len() != def.params.len() {
            return Err(Error::at(
                attr.span,
                format!(
                    "`#[{}]` requires {} parameter argument(s), found {}",
                    def.name,
                    def.params.len(),
                    parts.len()
                ),
            ));
        }
        for (i, (pname, pty)) in def.params.iter().enumerate() {
            if let Some(arg_raw) = parts.get(i) {
                let val_part = arg_raw
                    .strip_prefix(pname.as_str())
                    .and_then(|rest| rest.trim_start().strip_prefix('='))
                    .map(str::trim)
                    .unwrap_or(arg_raw.as_str());
                validate_attr_meta_col_value(pty, val_part, &def.name, attr.span)?;
            }
        }
    }
    Ok(())
}

fn validate_attr_meta_col_value(
    col: &MetaColType,
    raw: &str,
    attr_name: &str,
    span: Span,
) -> Result<()> {
    let trimmed = raw
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(raw)
        .trim();
    match col {
        MetaColType::String => {
            if !(trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2) {
                return Err(Error::at(
                    span,
                    format!("`#[{attr_name}]` expects a `String` literal argument, found `{trimmed}`"),
                ));
            }
        }
        MetaColType::Nat => {
            if trimmed.parse::<u64>().is_err() {
                return Err(Error::at(
                    span,
                    format!("`#[{attr_name}]` expects a `Nat` integer literal, found `{trimmed}`"),
                ));
            }
        }
        MetaColType::Int => {
            if trimmed.parse::<i64>().is_err() {
                return Err(Error::at(
                    span,
                    format!("`#[{attr_name}]` expects an `Int` integer literal, found `{trimmed}`"),
                ));
            }
        }
        MetaColType::Bool => {
            if !matches!(trimmed, "True" | "False" | "true" | "false") {
                return Err(Error::at(
                    span,
                    format!("`#[{attr_name}]` expects `True` or `False`, found `{trimmed}`"),
                ));
            }
        }
        _ => {}
    }
    Ok(())
}

fn validate_attr_payload_value(
    ty: &ast::Type,
    raw: &str,
    attr_name: &str,
    span: Span,
) -> Result<()> {
    let trimmed = raw
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(raw)
        .trim();
    match ty {
        ast::Type::Con(p, _) => {
            let tname = p.parts().last().copied().unwrap_or("");
            match tname {
                "String" => {
                    if !(trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2) {
                        return Err(Error::at(
                            span,
                            format!("`#[{attr_name}]` expects a `String` literal argument, found `{trimmed}`"),
                        ));
                    }
                }
                "Nat" | "U8" | "U16" | "U32" | "U64" | "Usize" => {
                    if trimmed.parse::<u64>().is_err() {
                        return Err(Error::at(
                            span,
                            format!("`#[{attr_name}]` expects a `{tname}` integer literal, found `{trimmed}`"),
                        ));
                    }
                }
                "Int" | "I8" | "I16" | "I32" | "I64" | "Isize" => {
                    if trimmed.parse::<i64>().is_err() {
                        return Err(Error::at(
                            span,
                            format!("`#[{attr_name}]` expects an `{tname}` integer literal, found `{trimmed}`"),
                        ));
                    }
                }
                "Bool" => {
                    if trimmed != "True" && trimmed != "False" && trimmed != "true" && trimmed != "false" {
                        return Err(Error::at(
                            span,
                            format!("`#[{attr_name}]` expects `True` or `False`, found `{trimmed}`"),
                        ));
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(())
}

pub fn site_to_meta_target(site: &str) -> AttrTargetSite {
    AttrTargetSite::parse(site).unwrap_or(AttrTargetSite::Any)
}

/// Build an initialized `TableRegistry` including all built-ins plus collected user
/// `meta attr`, `meta table`, `meta lattice`, and `snapshot` schemas.
pub fn build_meta_registry(state: &MetaState) -> Result<TableRegistry> {
    let mut reg = TableRegistry::with_builtins();

    // Register user `meta attr` declarations (`attr/<name>` tables)
    for def in state.attr_defs.values() {
        let payload_meta = def
            .payload
            .as_ref()
            .map(crate::meta_tables::ast_type_to_meta_col_type);
        let targets = if def.targets.is_empty() {
            vec![AttrTargetSite::Any]
        } else {
            def.targets.clone()
        };
        let _ = reg.register_attr_columns(
            &def.module,
            &def.name,
            &def.params,
            payload_meta,
            targets,
            def.span,
        );
    }

    // Register user `meta table` declarations
    for (module, attrs, name, fields, span) in &state.tables {
        let spec_attrs = parse_meta_table_attrs(attrs)
            .map_err(|(sp, msg)| Error::at(sp, msg))?;
        let canonical = if name.text.contains('/') {
            name.text.clone()
        } else {
            format!("user/{module}/{}", name.text)
        };
        let tid = reg.register_user_table(
            canonical,
            fields,
            &spec_attrs,
            TableStep::Step2ResolveDerive,
            *span,
        );
        // Also alias short table name for unqualified lookup
        if !reg.by_name.contains_key(&name.text) {
            reg.by_name.insert(name.text.clone(), tid);
        }
    }

    // Register user `meta lattice` declarations
    for (module, attrs, name, params, ty, span) in &state.lattices {
        let spec_attrs = parse_meta_table_attrs(attrs)
            .map_err(|(sp, msg)| Error::at(sp, msg))?;
        let param_cols: Vec<(String, MetaColType)> = params
            .iter()
            .map(|p| {
                let cty = p
                    .ann
                    .as_ref()
                    .map(ast_type_to_meta_col_type)
                    .unwrap_or(MetaColType::MetaDyn);
                (p.name.text.clone(), cty)
            })
            .collect();
        let kind = ast_type_to_lattice_kind(ty, &spec_attrs);
        let canonical = if name.text.contains('/') {
            name.text.clone()
        } else {
            format!("user/{module}/{}", name.text)
        };
        let tid = reg.register_user_lattice(
            canonical,
            &param_cols,
            kind,
            &spec_attrs,
            TableStep::Step2ResolveDerive,
            *span,
        );
        if !reg.by_name.contains_key(&name.text) {
            reg.by_name.insert(name.text.clone(), tid);
        }
    }

    // Register `snapshot` leaf tables (Step 1 leaf sources)
    for snap in &state.snapshots {
        let canonical = format!("snapshot/{}", snap.name);
        let fields = vec![
            ast::FieldDecl::Field(ast::FieldItem {
                name: ast::Name::new("key", snap.span),
                ty: ast::Type::Con(
                    ast::ConPath {
                        segments: vec![ast::Name::new("String", snap.span)],
                    },
                    snap.span,
                ),
                erased: false,
                attrs: Vec::new(),
                span: snap.span,
            }),
            ast::FieldDecl::Field(ast::FieldItem {
                name: ast::Name::new("value", snap.span),
                ty: ast::Type::Con(
                    ast::ConPath {
                        segments: vec![ast::Name::new("String", snap.span)],
                    },
                    snap.span,
                ),
                erased: false,
                attrs: Vec::new(),
                span: snap.span,
            }),
        ];
        let mut attrs_spec = crate::meta_tables::MetaTableAttrSpec::default();
        attrs_spec.key_columns = vec!["key".into()];
        let tid = reg.register_user_table(
            canonical,
            &fields,
            &attrs_spec,
            TableStep::Step1Parse,
            snap.span,
        );
        if !reg.by_name.contains_key(&snap.name) {
            reg.by_name.insert(snap.name.clone(), tid);
        }
    }

    Ok(reg)
}

/// Evaluate a pure constant/literal AST term into a `MetaValue` (for `fact` rows & `snapshot` options).
#[crate::grows_stack]
pub fn eval_meta_const_term(term: &ast::Term) -> MetaValue {
    match term {
        ast::Term::Ann(inner, _, _) => eval_meta_const_term(inner),
        ast::Term::Unit(_) => MetaValue::Unit,
        ast::Term::Str(s, _) => MetaValue::String(s.clone()),
        ast::Term::Sym(s, _) => MetaValue::Symbol(s.strip_prefix('\'').unwrap_or(s).to_string()),
        ast::Term::Int(digits, _) => {
            if let Ok(v) = digits.parse::<i128>() {
                MetaValue::Int(v)
            } else {
                MetaValue::String(digits.clone())
            }
        }
        ast::Term::Neg(inner, _) => match eval_meta_const_term(inner) {
            MetaValue::Int(i) => MetaValue::Int(-i),
            other => other,
        },
        ast::Term::Var(p) => MetaValue::Symbol(p.name.text.clone()),
        ast::Term::Con(p) => match p.parts().last().copied().unwrap_or("") {
            "True" => MetaValue::Bool(true),
            "False" => MetaValue::Bool(false),
            "Nothing" | "None" => MetaValue::Unit,
            other => MetaValue::Adt {
                ctor: other.to_string(),
                tag: meta_hash_64(other.as_bytes()) as u32,
                fields: Vec::new(),
            },
        },
        ast::Term::Tuple(items, _) => {
            MetaValue::Tuple(items.iter().map(eval_meta_const_term).collect())
        }
        ast::Term::List(items, _) => {
            MetaValue::List(items.iter().map(eval_meta_const_term).collect())
        }
        ast::Term::Record { fields, .. } => {
            let mut out_fields = Vec::new();
            for f in fields {
                if let ast::RecordFieldInit::Field { path, value, .. } = f {
                    if let Some(ast::OpticSeg::Field(n)) = path.last() {
                        let v = value
                            .as_ref()
                            .map(|e| eval_meta_const_term(e))
                            .unwrap_or_else(|| MetaValue::Symbol(n.text.clone()));
                        out_fields.push((n.text.clone(), v));
                    }
                }
            }
            MetaValue::Record { fields: out_fields }
        }
        ast::Term::App(f, args, _) => {
            if let ast::Term::Con(cp) = f.as_ref() {
                let ctor = cp.parts().last().copied().unwrap_or("");
                if ctor == "Some" || ctor == "Just" {
                    return MetaValue::Option(
                        args.first().map(|a| Box::new(eval_meta_const_term(a))),
                    );
                }
                return MetaValue::Adt {
                    ctor: ctor.to_string(),
                    tag: meta_hash_64(ctor.as_bytes()) as u32,
                    fields: args.iter().map(eval_meta_const_term).collect(),
                };
            }
            MetaValue::String(format!("{term:?}"))
        }
        _ => MetaValue::String(format!("{term:?}")),
    }
}

fn resolve_snapshot_file_path(
    workdir: &Path,
    module_files: &HashMap<String, String>,
    snap_module: &str,
    rel_str: &str,
) -> Option<std::path::PathBuf> {
    let p = Path::new(rel_str);
    if p.is_absolute()
        || p.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
    {
        return None;
    }
    if let Some(mod_file) = module_files.get(snap_module) {
        if let Some(mod_dir) = Path::new(mod_file).parent() {
            let direct = mod_dir.join(p);
            if direct.is_file() {
                return Some(direct);
            }
            let mut anc_opt = Some(mod_dir);
            for _ in 0..6 {
                let Some(anc) = anc_opt else { break };
                if anc.join("package.toml").is_file() || anc.join(".cinchpkg").is_file() {
                    let pkg_rel = anc.join(p);
                    if pkg_rel.is_file() {
                        return Some(pkg_rel);
                    }
                    break;
                }
                anc_opt = anc.parent();
            }
        }
    }
    let wd = workdir.join(p);
    if wd.is_file() {
        Some(wd)
    } else {
        None
    }
}

fn resolve_snapshot_target_table(
    registry: &TableRegistry,
    snap_module: &str,
    target_name: &str,
) -> Option<crate::meta_tables::TableId> {
    if let Some(tid) = registry.id_of(target_name) {
        return Some(tid);
    }
    let norm = target_name.replace('.', "/");
    if let Some(tid) = registry.id_of(&norm) {
        return Some(tid);
    }
    let short = norm.rsplit('/').next().unwrap_or(&norm);
    if let Some(tid) = registry.id_of(&format!("user/{snap_module}/{short}")) {
        return Some(tid);
    }
    registry
        .all_schemas()
        .iter()
        .find(|s| {
            s.canonical_name.starts_with("user/")
                && s.canonical_name.rsplit('/').next() == Some(short)
        })
        .map(|s| s.id)
}

#[crate::grows_stack]
fn serde_json_to_meta_value(v: &serde_json::Value, col_ty: &MetaColType) -> MetaValue {
    let as_raw_str = |jv: &serde_json::Value| -> String {
        match jv {
            serde_json::Value::Null => String::new(),
            serde_json::Value::Bool(b) => if *b { "true".into() } else { "false".into() },
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::String(s) => s.clone(),
            other => serde_json::to_string(other).unwrap_or_default(),
        }
    };
    match col_ty {
        MetaColType::Unit => MetaValue::Unit,
        MetaColType::Bool => match v {
            serde_json::Value::Bool(b) => MetaValue::Bool(*b),
            serde_json::Value::String(s) => {
                MetaValue::Bool(matches!(s.as_str(), "true" | "True" | "1" | "t" | "yes" | "YES"))
            }
            serde_json::Value::Number(n) => MetaValue::Bool(n.as_i64().unwrap_or(0) != 0),
            _ => MetaValue::Bool(false),
        },
        MetaColType::Int => {
            let parsed = match v {
                serde_json::Value::Number(n) => n
                    .as_i64()
                    .map(i128::from)
                    .or_else(|| n.to_string().parse::<i128>().ok()),
                serde_json::Value::String(s) => s.trim().parse::<i128>().ok(),
                serde_json::Value::Bool(b) => Some(i128::from(*b)),
                _ => None,
            };
            MetaValue::Int(parsed.unwrap_or(0))
        }
        MetaColType::Nat => {
            let parsed = match v {
                serde_json::Value::Number(n) => n
                    .as_u64()
                    .map(u128::from)
                    .or_else(|| n.to_string().parse::<u128>().ok()),
                serde_json::Value::String(s) => s.trim().parse::<u128>().ok(),
                serde_json::Value::Bool(b) => Some(u128::from(*b)),
                _ => None,
            };
            MetaValue::Nat(parsed.unwrap_or(0))
        }
        MetaColType::Symbol => MetaValue::Symbol(as_raw_str(v)),
        MetaColType::ModulePath => MetaValue::ModulePath(as_raw_str(v)),
        MetaColType::Option(inner) => match v {
            serde_json::Value::Null => MetaValue::Option(None),
            other => MetaValue::Option(Some(Box::new(serde_json_to_meta_value(other, inner)))),
        },
        MetaColType::List(inner) => match v {
            serde_json::Value::Array(items) => MetaValue::List(
                items
                    .iter()
                    .map(|item| serde_json_to_meta_value(item, inner))
                    .collect(),
            ),
            serde_json::Value::Null => MetaValue::List(Vec::new()),
            single => MetaValue::List(vec![serde_json_to_meta_value(single, inner)]),
        },
        MetaColType::Set(inner) => match v {
            serde_json::Value::Array(items) => MetaValue::Set(
                items
                    .iter()
                    .map(|item| serde_json_to_meta_value(item, inner))
                    .collect(),
            ),
            _ => MetaValue::Set(Vec::new()),
        },
        _ => MetaValue::String(as_raw_str(v)),
    }
}

/// The provenance column a snapshot fills on every row it populates: the
/// module that declared the snapshot, so a rule can add declarations to
/// that module (`decl/in row.snapshot_module ...`).
pub const SNAPSHOT_MODULE_COLUMN: &str = "snapshot_module";

pub(crate) type FrozenInputs = HashMap<String, std::collections::BTreeMap<String, crate::interface::JsonValue>>;

/// Record just the cells supplied by this input. Copying an engine table
/// would include unrelated producers and rules. Copying the raw file
/// would expose ignored fields and let consumer schemas reinterpret it.
struct SnapshotWriter<'a, 'reg> {
    engine: &'a mut MetaEngine<'reg>,
    rows: &'a mut Vec<crate::interface::JsonValue>,
}

impl SnapshotWriter<'_, '_> {
    fn insert_fact(&mut self, tid: crate::meta_tables::TableId, values: &[MetaValue]) {
        use crate::interface::{JsonValue as J, serde_json_to_iface_json};
        use crate::meta_tables::MetaData;
        let schema = self.engine.registry.get_by_id(tid).expect("resolved snapshot table");
        let cells = values.iter().map(|v| serde_json_to_iface_json(&v.to_canonical_json())).collect();
        self.rows.push(J::Arr(vec![schema.canonical_name.as_str().into(), J::Arr(cells)]));
        self.engine.insert_fact(tid, values);
    }
}

/// The same cell shapes as `serde_json_to_meta_value`. Internal
/// reflection handles and arbitrary ADTs are not snapshot inputs.
#[crate::grows_stack]
fn snapshot_cell_matches(ty: &MetaColType, value: &MetaValue) -> bool {
    match (ty, value) {
        (MetaColType::Unit, MetaValue::Unit)
        | (MetaColType::Bool, MetaValue::Bool(_))
        | (MetaColType::Int, MetaValue::Int(_))
        | (MetaColType::Nat, MetaValue::Nat(_))
        | (MetaColType::Symbol, MetaValue::Symbol(_))
        | (MetaColType::ModulePath, MetaValue::ModulePath(_)) => true,
        (MetaColType::Option(inner), MetaValue::Option(v)) =>
            v.as_ref().is_none_or(|item| snapshot_cell_matches(inner, item)),
        (MetaColType::List(inner), MetaValue::List(items))
        | (MetaColType::Set(inner), MetaValue::Set(items)) =>
            items.iter().all(|item| snapshot_cell_matches(inner, item)),
        (MetaColType::Unit | MetaColType::Bool | MetaColType::Int | MetaColType::Nat
            | MetaColType::Symbol | MetaColType::ModulePath | MetaColType::Option(_)
            | MetaColType::List(_) | MetaColType::Set(_), _) => false,
        (_, MetaValue::String(_)) => true,
        _ => false,
    }
}

fn replay_snapshot(
    snap: &CollectedMetaSnapshot,
    iface: &crate::interface::Iface,
    engine: &mut MetaEngine<'_>,
) -> Result<()> {
    use crate::interface::{JsonValue as J, iface_json_to_serde_json};
    use crate::meta_tables::MetaData;
    let invalid = || Error::at(snap.span, format!("{}.{}: missing or invalid frozen snapshot rows", snap.module, snap.name));
    let Some(J::Obj(inputs)) = iface.exports.extra.get("meta_snapshots") else { return Err(invalid()) };
    let Some(J::Arr(rows)) = inputs.get(&snap.name) else { return Err(invalid()) };
    let leaf = format!("snapshot/{}", snap.name);
    let explicit = snap.table.as_ref().map(|path| path.parts().join("/"));
    for row in rows {
        let J::Arr(parts) = row else { return Err(invalid()) };
        let [J::Str(table), J::Arr(cells)] = parts.as_slice() else { return Err(invalid()) };
        let tid = engine.registry.id_of(table).ok_or_else(invalid)?;
        let schema = engine.registry.get_by_id(tid).ok_or_else(invalid)?;
        let owner = table.strip_prefix("user/").and_then(|p| p.rsplit_once('/')).map(|(m, _)| m);
        if schema.canonical_name != *table || cells.len() != schema.columns.len()
            || (table != &leaf && owner != Some(snap.module.as_str()))
            || explicit.as_ref().is_some_and(|name| {
                resolve_snapshot_target_table(engine.registry, &snap.module, name) != Some(tid)
            }) {
            return Err(invalid());
        }
        let mut values = Vec::with_capacity(cells.len());
        for (cell, column) in cells.iter().zip(&schema.columns) {
            let value = MetaValue::from_canonical_json(&iface_json_to_serde_json(cell)).map_err(|_| invalid())?;
            if !snapshot_cell_matches(&column.col_type, &value) { return Err(invalid()); }
            if column.name == SNAPSHOT_MODULE_COLUMN && column.col_type == MetaColType::ModulePath
                && !matches!(&value, MetaValue::ModulePath(module) if module == &snap.module) {
                return Err(invalid());
            }
            values.push(value);
        }
        engine.insert_fact(tid, &values);
    }
    Ok(())
}

fn insert_typed_json_rows(
    engine: &mut SnapshotWriter<'_, '_>,
    target_tid: crate::meta_tables::TableId,
    items: &[serde_json::Value],
    snapshot_module: &str,
) {
    let Some(cols): Option<Vec<(String, MetaColType)>> = engine.engine
        .registry
        .get_by_id(target_tid)
        .map(|s| s.columns.iter().map(|c| (c.name.clone(), c.col_type.clone())).collect())
    else {
        return;
    };
    let is_kv_pair = cols.len() == 2 && cols[0].0 == "key" && cols[1].0 == "value";
    for item in items {
        let serde_json::Value::Object(obj) = item else {
            continue;
        };
        if is_kv_pair && (obj.contains_key("key") || obj.contains_key("value")) {
            let k = obj
                .get("key")
                .map(|v| match v {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .unwrap_or_default();
            let val = obj
                .get("value")
                .map(|v| match v {
                    serde_json::Value::String(s) => s.clone(),
                    other => serde_json::to_string(other).unwrap_or_default(),
                })
                .unwrap_or_else(|| serde_json::to_string(obj).unwrap_or_default());
            engine.insert_fact(target_tid, &[MetaValue::String(k), MetaValue::String(val)]);
            continue;
        }
        let mut row = Vec::with_capacity(cols.len());
        for (cname, cty) in &cols {
            if cname == SNAPSHOT_MODULE_COLUMN && *cty == MetaColType::ModulePath {
                row.push(MetaValue::ModulePath(snapshot_module.to_string()));
                continue;
            }
            let alt_snake = cname.replace('-', "_");
            let alt_kebab = cname.replace('_', "-");
            let cell_json = obj
                .get(cname)
                .or_else(|| obj.get(&alt_snake))
                .or_else(|| obj.get(&alt_kebab))
                .unwrap_or(&serde_json::Value::Null);
            row.push(serde_json_to_meta_value(cell_json, cty));
        }
        engine.insert_fact(target_tid, &row);
    }
}

/// Populate snapshot leaf tables purely from env vars (`CINCH_META_SNAPSHOT_<NAME>`)
/// or confined file sources under the declaring module/package or `workdir`
/// (supporting typed `snapshot <name> into <MetaTable> = ...` and multi-table JSON bundles).
pub(crate) fn populate_snapshot_tables(
    state: &MetaState,
    workdir: &Path,
    module_files: &HashMap<String, String>,
    imported: &HashMap<String, crate::interface::Iface>,
    engine: &mut MetaEngine<'_>,
) -> Result<FrozenInputs> {
    use crate::interface::JsonValue as J;
    let mut frozen = FrozenInputs::new();
    for snap in &state.snapshots {
        // This branch precedes even the environment and path lookups.
        // Missing and explicitly empty snapshots are different contracts.
        if let Some(iface) = imported.get(&snap.module) {
            replay_snapshot(snap, iface, engine)?;
            continue;
        }
        let input = frozen.entry(snap.module.clone()).or_default().entry(snap.name.clone());
        let J::Arr(rows) = input.or_insert_with(|| J::Arr(Vec::new())) else { unreachable!() };
        let snap_tid = engine
            .registry
            .id_of(&format!("snapshot/{}", snap.name))
            .or_else(|| engine.registry.id_of(&snap.name));
        let explicit_target_tid = snap.table.as_ref().and_then(|cp| {
            let joined = cp.parts().join("/");
            resolve_snapshot_target_table(engine.registry, &snap.module, &joined)
        });
        if snap_tid.is_none() && explicit_target_tid.is_none() {
            continue;
        }

        let env_key_1 = format!(
            "CINCH_META_SNAPSHOT_{}",
            snap.name.to_uppercase().replace('-', "_")
        );
        let env_key_2 = format!(
            "CINCH_SNAPSHOT_{}",
            snap.name.to_uppercase().replace('-', "_")
        );
        let raw_payload = if let Ok(v) = std::env::var(&env_key_1).or_else(|_| std::env::var(&env_key_2)) {
            Some(v)
        } else if let Some(src_term) = &snap.source {
            match eval_meta_const_term(src_term) {
                MetaValue::String(s) => {
                    if let Some(resolved_file) =
                        resolve_snapshot_file_path(workdir, module_files, &snap.module, &s)
                    {
                        Some(std::fs::read_to_string(&resolved_file).map_err(|e| {
                            Error::at(snap.span, format!("snapshot `{}` read failed: {e}", snap.name))
                        })?)
                    } else if s.trim_start().starts_with('[')
                        || s.trim_start().starts_with('{')
                        || s.contains('=')
                    {
                        Some(s)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        } else {
            None
        };

        let Some(payload) = raw_payload else { continue };
        let engine = &mut SnapshotWriter { engine, rows };
        let trimmed = payload.trim();
        if trimmed.starts_with('[') || trimmed.starts_with('{') {
            if let Ok(jval) = serde_json::from_str::<serde_json::Value>(trimmed) {
                match jval {
                    serde_json::Value::Array(items) => {
                        if let Some(ttid) = explicit_target_tid {
                            insert_typed_json_rows(engine, ttid, &items, &snap.module);
                        } else if let Some(stid) = snap_tid {
                            insert_typed_json_rows(engine, stid, &items, &snap.module);
                        }
                        continue;
                    }
                    serde_json::Value::Object(map) => {
                        if let Some(ttid) = explicit_target_tid {
                            let target_short = snap
                                .table
                                .as_ref()
                                .and_then(|cp| cp.parts().last().copied())
                                .unwrap_or("");
                            if let Some(serde_json::Value::Array(items)) = map
                                .get(target_short)
                                .or_else(|| map.get("rows"))
                            {
                                insert_typed_json_rows(engine, ttid, items, &snap.module);
                            }
                        } else {
                            for (k, v) in &map {
                                if let serde_json::Value::Array(items) = v {
                                    if let Some(ttid) = resolve_snapshot_target_table(
                                        engine.engine.registry,
                                        &snap.module,
                                        k,
                                    ) {
                                        insert_typed_json_rows(engine, ttid, items, &snap.module);
                                    }
                                }
                                if let Some(stid) = snap_tid {
                                    let val = match v {
                                        serde_json::Value::String(s) => s.clone(),
                                        other => serde_json::to_string(other).unwrap_or_default(),
                                    };
                                    engine.insert_fact(
                                        stid,
                                        &[MetaValue::String(k.clone()), MetaValue::String(val)],
                                    );
                                }
                            }
                        }
                        continue;
                    }
                    _ => {}
                }
            }
        }

        if let Some(stid) = snap_tid {
            for line in trimmed.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    engine.insert_fact(
                        stid,
                        &[
                            MetaValue::String(k.trim().to_string()),
                            MetaValue::String(v.trim().to_string()),
                        ],
                    );
                }
            }
        }
    }
    Ok(frozen)
}

/// Extract the head type constructor name from an AST `Type` expression for orphan checking.
#[crate::grows_stack]
pub fn type_head_name(ty: &ast::Type) -> Option<String> {
    match ty {
        ast::Type::Con(p, _) => p.parts().last().map(|s| (*s).to_string()),
        ast::Type::App(f, _, _) => type_head_name(f),
        ast::Type::Via(inner, _, _)
        | ast::Type::IndexAnnotated(inner, _, _) => type_head_name(inner),
        ast::Type::Tuple(_, _) => Some("Tuple".into()),
        ast::Type::List(_, _) => Some("List".into()),
        ast::Type::Fun { .. } => Some("Fn".into()),
        ast::Type::Unit(_) => Some("Unit".into()),
        _ => None,
    }
}

/// Format one AST `Type` argument for `compiler/InstanceIndex` coherence keying:
/// unapplied or purely-parametric `Con a b` normalizes to `resolve_con("Con")`
/// (matching `DeriveRequest`'s `type_sym`), while concrete applications, repeated
/// diagonal variables (`As a a` vs `As s t`), and refined heads (`{ n: U64 | ... }`)
/// retain their canonicalized structure.
#[crate::grows_stack]
pub fn format_inst_arg_ast(ty: &ast::Type, resolve_con: &dyn Fn(&str) -> String) -> String {
    let mut var_ids = Vec::new();
    format_inst_arg_ast_with_vars(ty, resolve_con, &mut var_ids)
}

fn intern_inst_key_var(name: &str, var_ids: &mut Vec<String>) -> String {
    if let Some(pos) = var_ids.iter().position(|v| v == name) {
        format!("_{pos}")
    } else {
        let pos = var_ids.len();
        var_ids.push(name.to_string());
        format!("_{pos}")
    }
}

#[crate::grows_stack]
fn format_refine_pred_ast(
    ty: &ast::Type,
    binder: &str,
    resolve_con: &dyn Fn(&str) -> String,
    var_ids: &mut Vec<String>,
) -> String {
    match ty {
        ast::Type::Var(n, _) => {
            if !binder.is_empty() && n.text == binder {
                "$b".to_string()
            } else {
                n.text.clone()
            }
        }
        ast::Type::Con(p, _) => p.parts().join("/"),
        ast::Type::Num(n, _) => n.clone(),
        ast::Type::StrLit(s, _) => format!("{s:?}"),
        ast::Type::Unit(_) => "()".to_string(),
        ast::Type::App(f, a, _) => format!(
            "({} {})",
            format_refine_pred_ast(f, binder, resolve_con, var_ids),
            format_refine_pred_ast(a, binder, resolve_con, var_ids)
        ),
        ast::Type::Infix(terms, ops, _) => {
            let mut out = String::from("(");
            for (i, t) in terms.iter().enumerate() {
                if i > 0 {
                    if let Some(op) = ops.get(i - 1) {
                        out.push_str(&op.text);
                    }
                }
                out.push_str(&format_refine_pred_ast(t, binder, resolve_con, var_ids));
            }
            out.push(')');
            out
        }
        ast::Type::Proj(inner, field, _) => format!(
            "{}.{}",
            format_refine_pred_ast(inner, binder, resolve_con, var_ids),
            field.text
        ),
        ast::Type::IndexAnnotated(inner, _, _) | ast::Type::Via(inner, _, _) => {
            format_refine_pred_ast(inner, binder, resolve_con, var_ids)
        }
        other => format_inst_arg_ast_with_vars(other, resolve_con, var_ids),
    }
}

#[crate::grows_stack]
fn format_inst_arg_ast_with_vars(
    ty: &ast::Type,
    resolve_con: &dyn Fn(&str) -> String,
    var_ids: &mut Vec<String>,
) -> String {
    let mut args = Vec::new();
    let mut cur = ty;
    loop {
        match cur {
            ast::Type::App(f, a, _) => {
                args.push(a.as_ref());
                cur = f;
            }
            ast::Type::Via(inner, _, _) | ast::Type::IndexAnnotated(inner, _, _) => {
                cur = inner;
            }
            _ => break,
        }
    }
    args.reverse();
    match cur {
        ast::Type::Var(n, _) => {
            let v = intern_inst_key_var(&n.text, var_ids);
            if args.is_empty() {
                v
            } else {
                let rendered: Vec<String> = args
                    .into_iter()
                    .map(|a| format_inst_arg_ast_with_vars(a, resolve_con, var_ids))
                    .collect();
                format!("({v} {})", rendered.join(" "))
            }
        }
        ast::Type::Con(p, _) => {
            let raw = p.parts().last().copied().unwrap_or("");
            let head = if p.parts().len() > 1 {
                let mod_part = p.parts()[..p.parts().len() - 1].join("/");
                format!("{mod_part}.{raw}")
            } else {
                resolve_con(raw)
            };
            let all_distinct_vars = !args.is_empty() && {
                let mut seen = std::collections::HashSet::new();
                args.iter()
                    .all(|a| matches!(a, ast::Type::Var(v, _) if seen.insert(v.text.as_str())))
            };
            if args.is_empty() || all_distinct_vars {
                for a in &args {
                    if let ast::Type::Var(v, _) = a {
                        let _ = intern_inst_key_var(&v.text, var_ids);
                    }
                }
                head
            } else {
                let rendered: Vec<String> = args
                    .into_iter()
                    .map(|a| format_inst_arg_ast_with_vars(a, resolve_con, var_ids))
                    .collect();
                format!("({head} {})", rendered.join(" "))
            }
        }
        ast::Type::Refine {
            binder,
            base,
            pred,
            ..
        } => {
            let base_s = format_inst_arg_ast_with_vars(base, resolve_con, var_ids);
            let pred_s = format_refine_pred_ast(pred, &binder.text, resolve_con, var_ids);
            format!("(Refine {base_s} {pred_s})")
        }
        ast::Type::Tuple(ts, _) => {
            let rendered: Vec<String> = ts
                .iter()
                .map(|a| format_inst_arg_ast_with_vars(a, resolve_con, var_ids))
                .collect();
            format!("(Tuple {})", rendered.join(" "))
        }
        ast::Type::List(items, _) => {
            let rendered: Vec<String> = items
                .iter()
                .map(|a| format_inst_arg_ast_with_vars(a, resolve_con, var_ids))
                .collect();
            format!("(List {})", rendered.join(" "))
        }
        ast::Type::Unit(_) => "Unit".to_string(),
        _ => type_head_name(cur).unwrap_or_else(|| "_".to_string()),
    }
}

/// Extract `(class_name, first_head_type_name)` from an AST `InstDecl.target`.
pub fn inst_class_and_head(inst: &ast::InstDecl) -> (String, Option<String>) {
    let (class_name, spine) = inst_class_and_spine(inst);
    let head = spine.first().and_then(|t| type_head_name(t));
    (class_name, head)
}

/// Extract `(class_name, target_arg_types)` from an AST `InstDecl.target` (`Class Arg0 Arg1 ...`).
pub fn inst_class_and_spine(inst: &ast::InstDecl) -> (String, Vec<&ast::Type>) {
    let mut spine = Vec::new();
    let mut cur = &inst.target;
    while let ast::Type::App(f, a, _) = cur {
        spine.push(a.as_ref());
        cur = f;
    }
    spine.reverse();
    let class_name = match cur {
        ast::Type::Con(p, _) => p.parts().join("/"),
        _ => String::new(),
    };
    (class_name, spine)
}

/// Build the full multi-parameter coherence key for `compiler/InstanceIndex` from an `InstDecl`.
pub fn inst_coherence_head_key(
    inst: &ast::InstDecl,
    resolve_con: &dyn Fn(&str) -> String,
) -> String {
    let mut var_ids = Vec::new();
    let (_, spine) = inst_class_and_spine(inst);
    let mut parts: Vec<String> = spine
        .into_iter()
        .map(|a| format_inst_arg_ast_with_vars(a, resolve_con, &mut var_ids))
        .collect();
    let mut guards = Vec::new();
    for oblig in &inst.ctx {
        match oblig {
            ast::Oblig::Class(c)
                if c.class.parts().last() == Some(&"Apart") && c.args.len() == 2 =>
            {
                let mut a = format_inst_arg_ast_with_vars(&c.args[0], resolve_con, &mut var_ids);
                let mut b = format_inst_arg_ast_with_vars(&c.args[1], resolve_con, &mut var_ids);
                if b < a {
                    std::mem::swap(&mut a, &mut b);
                }
                guards.push(format!("[apart:{a}#{b}]"));
            }
            ast::Oblig::Pred(p) => {
                let ps = format_refine_pred_ast(p, "", resolve_con, &mut var_ids);
                guards.push(format!("[pred:{ps}]"));
            }
            _ => {}
        }
    }
    guards.sort();
    parts.extend(guards);
    parts.join(" ")
}

/// Strict orphan rule enforcement (`E-META-ORPHAN`) for `compiler/InstanceDecl`:
/// Either the class `sig` OR the head type constructor of the target type must be owned
/// by `target_module`'s package (not both owned by external/prelude packages!).
pub fn check_instance_orphan_rule(
    target_module: &str,
    class_module: Option<&str>,
    head_type_module: Option<&str>,
    inst: &ast::InstDecl,
    module_owners: &HashMap<String, String>,
    span: Span,
) -> Result<()> {
    let target_owner = module_owners
        .get(target_module)
        .map(String::as_str)
        .unwrap_or(if target_module == "<builtin>" { "<prelude>" } else { "<user>" });
    let owner_of = |mod_opt: Option<&str>| -> &str {
        match mod_opt {
            None => "<prelude>",
            Some("<builtin>") => "<prelude>",
            Some(m) => {
                if m == "Prelude" || m.starts_with("Data/") || m.starts_with("Text/")
                    || m.starts_with("Effect/") || m.starts_with("Control/")
                    || m.starts_with("Cinch/") || m.starts_with("System/")
                {
                    module_owners.get(m).map(String::as_str).unwrap_or("<prelude>")
                } else {
                    module_owners.get(m).map(String::as_str).unwrap_or("<user>")
                }
            }
        }
    };

    let class_owner = owner_of(class_module);
    let head_owner = owner_of(head_type_module);
    let owns_class = class_owner == target_owner;
    let owns_head = head_owner == target_owner;

    if !owns_class && !owns_head {
        let (class_name, head_opt) = inst_class_and_head(inst);
        let head_desc = head_opt.unwrap_or_else(|| "<type>".into());
        return Err(Error::at(
            span,
            format!(
                "E-META-ORPHAN: orphan `instance {class_name} {head_desc}` emitted into `{target_module}`: neither class `{class_name}` (owner `{class_owner}`) nor head type `{head_desc}` (owner `{head_owner}`) is owned by `{target_owner}`"
            ),
        ));
    }
    Ok(())
}

/// Common-indent dedent helper for multiline `check-snippet """ ... """` strings.
pub fn dedent_snippet(raw: &str) -> String {
    let mut lines: Vec<&str> = raw.split('\n').collect();
    if lines.first().is_some_and(|l| l.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| *c == ' ' || *c == '\t').count())
        .min()
        .unwrap_or(0);
    lines
        .into_iter()
        .map(|l| {
            if l.len() >= min_indent && !l.trim().is_empty() {
                &l[min_indent..]
            } else {
                l.trim()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Output captured by running an in-memory `meta test` snippet against Step 1–2.
#[derive(Clone, Debug, Default)]
pub struct SnippetRunOutcome {
    pub compile_error: Option<String>,
    pub diagnostics: Vec<MetaDiagnosticRecord>,
    pub hidden_symbols: HashSet<String>,
    pub derived_names: HashSet<String>,
    pub tables: HashMap<String, Vec<Vec<MetaValue>>>,
    pub table_cols: HashMap<String, Vec<String>>,
    pub snippet_module: Option<String>,
}

#[derive(Clone, Debug)]
enum ParsedTestAssertion {
    ExpectDiagnostic {
        code: String,
        line: Option<usize>,
        message_substr: Option<String>,
    },
    ExpectNoDiagnostics,
    ExpectHidden {
        symbol: String,
    },
    ExpectDerives {
        name: String,
    },
    ExpectTableContains {
        table: String,
        kv_filters: Vec<(String, MetaValue)>,
    },
}

#[crate::grows_stack]
fn flatten_pipe_chain<'a>(term: &'a ast::Term, out: &mut Vec<&'a ast::Term>) {
    match term {
        ast::Term::Infix(terms, ops, _) => {
            if ops.iter().all(|o| o.text == "|>") {
                for t in terms {
                    flatten_pipe_chain(t, out);
                }
            } else {
                out.push(term);
            }
        }
        ast::Term::App(f, args, _) => {
            if let ast::Term::Var(vp) = f.as_ref() {
                if vp.name.text == "|>" && args.len() == 2 {
                    flatten_pipe_chain(&args[0], out);
                    flatten_pipe_chain(&args[1], out);
                    return;
                }
            }
            out.push(term);
        }
        _ => out.push(term),
    }
}

fn extract_str_arg(term: &ast::Term) -> Option<String> {
    match term {
        ast::Term::Str(s, _) => Some(s.clone()),
        ast::Term::Sym(s, _) => Some(s.strip_prefix('\'').unwrap_or(s).to_string()),
        ast::Term::Var(vp) => Some(vp.name.text.clone()),
        ast::Term::Con(cp) => cp.parts().last().map(|s| (*s).to_string()),
        _ => None,
    }
}

fn parse_named_test_option(term: &ast::Term) -> Option<(String, &ast::Term)> {
    match term {
        ast::Term::Infix(terms, ops, _) if terms.len() == 2 && ops.len() == 1 && ops[0].text == "=" => {
            if let ast::Term::Var(vp) = &terms[0] {
                return Some((vp.name.text.clone(), &terms[1]));
            }
            None
        }
        ast::Term::App(f, args, _) if args.len() == 2 => {
            if let ast::Term::Var(op) = f.as_ref() {
                if op.name.text == "=" {
                    if let ast::Term::Var(vp) = &args[0] {
                        return Some((vp.name.text.clone(), &args[1]));
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn parse_meta_test_body(
    body: &ast::Term,
) -> std::result::Result<(String, Vec<ParsedTestAssertion>), String> {
    let mut steps = Vec::new();
    match body {
        ast::Term::Do { stmts, .. } => {
            for s in stmts {
                if let ast::DoStmt::Expr { term, .. } | ast::DoStmt::Bind { term, .. } = s {
                    flatten_pipe_chain(term, &mut steps);
                }
            }
        }
        other => flatten_pipe_chain(other, &mut steps),
    }

    if steps.is_empty() {
        return Err("empty `meta test` body".into());
    }

    // First step must be `check-snippet "..."`
    let snippet = match steps[0] {
        ast::Term::App(f, args, _) => {
            let fname = match f.as_ref() {
                ast::Term::Var(vp) => vp.name.text.as_str(),
                _ => "",
            };
            if fname != "check-snippet" || args.is_empty() {
                return Err("`meta test` must start with `check-snippet \"...\"`".into());
            }
            let raw = extract_str_arg(&args[0])
                .ok_or_else(|| "`check-snippet` requires a string literal snippet".to_string())?;
            dedent_snippet(&raw)
        }
        _ => return Err("`meta test` must start with `check-snippet \"...\"`".into()),
    };

    let mut assertions = Vec::new();
    for step in &steps[1..] {
        match *step {
            ast::Term::Var(vp) if vp.name.text == "expect-no-diagnostics" => {
                assertions.push(ParsedTestAssertion::ExpectNoDiagnostics);
            }
            ast::Term::App(f, args, _) => {
                let fname = match f.as_ref() {
                    ast::Term::Var(vp) => vp.name.text.as_str(),
                    _ => "",
                };
                match fname {
                    "expect-diagnostic" => {
                        let code = args
                            .first()
                            .and_then(extract_str_arg)
                            .ok_or_else(|| "`expect-diagnostic` expects diagnostic code string".to_string())?;
                        let mut line = None;
                        let mut message_substr = None;
                        for arg in &args[1..] {
                            if let Some((k, v)) = parse_named_test_option(arg) {
                                if k == "line" {
                                    if let ast::Term::Int(d, _) = v {
                                        line = d.parse::<usize>().ok();
                                    }
                                } else if k == "message" || k == "contains" {
                                    message_substr = extract_str_arg(v);
                                }
                            }
                        }
                        assertions.push(ParsedTestAssertion::ExpectDiagnostic {
                            code,
                            line,
                            message_substr,
                        });
                    }
                    "expect-no-diagnostics" => {
                        assertions.push(ParsedTestAssertion::ExpectNoDiagnostics);
                    }
                    "expect-hidden" => {
                        let symbol = args
                            .first()
                            .and_then(extract_str_arg)
                            .ok_or_else(|| "`expect-hidden` expects a symbol string/name".to_string())?;
                        assertions.push(ParsedTestAssertion::ExpectHidden { symbol });
                    }
                    "expect-derives" => {
                        let name = args
                            .first()
                            .and_then(extract_str_arg)
                            .ok_or_else(|| "`expect-derives` expects a derived declaration name".to_string())?;
                        assertions.push(ParsedTestAssertion::ExpectDerives { name });
                    }
                    "expect-table-contains" => {
                        let table = args
                            .first()
                            .and_then(extract_str_arg)
                            .ok_or_else(|| "`expect-table-contains` expects a table name".to_string())?;
                        let mut kv_filters = Vec::new();
                        if let Some(arg) = args.get(1) {
                            if let ast::Term::Record { fields, .. } = arg {
                                for rf in fields {
                                    if let ast::RecordFieldInit::Field { path, value, .. } = rf {
                                        if let (Some(ast::OpticSeg::Field(col)), Some(val_tm)) = (path.last(), value) {
                                            kv_filters.push((col.text.clone(), eval_meta_const_term(val_tm)));
                                        }
                                    }
                                }
                            }
                        }
                        assertions.push(ParsedTestAssertion::ExpectTableContains { table, kv_filters });
                    }
                    other => {
                        return Err(format!("unknown `meta test` assertion `{other}`"));
                    }
                }
            }
            _ => return Err("unrecognized `meta test` assertion expression".into()),
        }
    }

    Ok((snippet, assertions))
}

/// Evaluate one `meta test` assertion list against a real `SnippetRunOutcome`.
pub fn evaluate_meta_test_body(
    module: &str,
    name: &str,
    body: &ast::Term,
    run_snippet: &mut dyn FnMut(&str, &str) -> SnippetRunOutcome,
) -> (bool, Option<String>) {
    let (snippet, assertions) = match parse_meta_test_body(body) {
        Ok(parsed) => parsed,
        Err(msg) => return (false, Some(msg)),
    };

    let outcome = run_snippet(module, &snippet);
    let mut failures = Vec::new();

    for assertion in assertions {
        match assertion {
            ParsedTestAssertion::ExpectDiagnostic {
                code,
                line,
                message_substr,
            } => {
                let matched_diag = outcome.diagnostics.iter().any(|d| {
                    (d.code == code || d.message.contains(&code))
                        && line.is_none_or(|ln| d.span.line() as usize == ln)
                        && message_substr
                            .as_ref()
                            .is_none_or(|sub| d.message.contains(sub.as_str()))
                });
                let matched_err = outcome.compile_error.as_ref().is_some_and(|err| {
                    err.contains(&code)
                        && message_substr
                            .as_ref()
                            .is_none_or(|sub| err.contains(sub.as_str()))
                });
                if !matched_diag && !matched_err {
                    failures.push(format!(
                        "expected diagnostic `{code}`{}{}, got diagnostics={:?} compile_error={:?}",
                        line.map(|l| format!(" at line {l}")).unwrap_or_default(),
                        message_substr
                            .as_ref()
                            .map(|s| format!(" containing `{s}`"))
                            .unwrap_or_default(),
                        outcome
                            .diagnostics
                            .iter()
                            .map(|d| (&d.code, d.span.line(), &d.message))
                            .collect::<Vec<_>>(),
                        outcome.compile_error
                    ));
                }
            }
            ParsedTestAssertion::ExpectNoDiagnostics => {
                if outcome.compile_error.is_some() || !outcome.diagnostics.is_empty() {
                    failures.push(format!(
                        "expected no diagnostics, found compile_error={:?}, diagnostics={:?}",
                        outcome.compile_error,
                        outcome
                            .diagnostics
                            .iter()
                            .map(|d| (&d.code, &d.message))
                            .collect::<Vec<_>>()
                    ));
                }
            }
            ParsedTestAssertion::ExpectHidden { symbol } => {
                if !outcome.hidden_symbols.contains(&symbol) {
                    failures.push(format!(
                        "expected symbol `{symbol}` to be hidden, hidden={:?}",
                        outcome.hidden_symbols
                    ));
                }
            }
            ParsedTestAssertion::ExpectDerives { name: target } => {
                let found = outcome.derived_names.contains(&target)
                    || outcome
                        .derived_names
                        .iter()
                        .any(|n| n == &target || n.ends_with(&format!(".{target}")));
                if !found {
                    failures.push(format!(
                        "expected derived declaration `{target}`, derived={:?}",
                        outcome.derived_names
                    ));
                }
            }
            ParsedTestAssertion::ExpectTableContains { table, kv_filters } => {
                let rows_opt = outcome
                    .tables
                    .get(&table)
                    .or_else(|| outcome.tables.get(&format!("user/{module}/{table}")))
                    .or_else(|| {
                        outcome
                            .snippet_module
                            .as_deref()
                            .and_then(|sm| outcome.tables.get(&format!("user/{sm}/{table}")))
                    })
                    .or_else(|| outcome.tables.get(&format!("user/Snippet/{table}")))
                    .or_else(|| outcome.tables.get(&format!("user/{table}")));
                let cols_opt = outcome
                    .table_cols
                    .get(&table)
                    .or_else(|| outcome.table_cols.get(&format!("user/{module}/{table}")))
                    .or_else(|| {
                        outcome
                            .snippet_module
                            .as_deref()
                            .and_then(|sm| outcome.table_cols.get(&format!("user/{sm}/{table}")))
                    })
                    .or_else(|| outcome.table_cols.get(&format!("user/Snippet/{table}")))
                    .or_else(|| outcome.table_cols.get(&format!("user/{table}")));
                match (rows_opt, cols_opt) {
                    (Some(rows), Some(cols)) => {
                        let matched = rows.iter().any(|row| {
                            kv_filters.iter().all(|(col_name, expected)| {
                                cols.iter()
                                    .position(|c| c == col_name)
                                    .and_then(|ci| row.get(ci))
                                    .is_some_and(|v| {
                                        v == expected
                                            || crate::meta_tables::rel_meta_eq(v, expected)
                                            || format!("{v:?}") == format!("{expected:?}")
                                    })
                            })
                        });
                        if !matched {
                            failures.push(format!(
                                "table `{table}` did not contain matching row {:?}",
                                kv_filters
                            ));
                        }
                    }
                    _ => {
                        failures.push(format!("table `{table}` was not present in meta evaluation"));
                    }
                }
            }
        }
    }

    if failures.is_empty() {
        (true, None)
    } else {
        (false, Some(format!("[{name}] {}", failures.join("; "))))
    }
}

/// Insert all `Fact` declarations from `MetaState` into `MetaEngine`.
pub fn insert_declared_facts(
    state: &MetaState,
    engine: &mut MetaEngine<'_>,
    active_uses: &HashMap<String, Vec<String>>,
    meta_plugins: &[crate::pkg::MetaPluginGrant],
    root_package: &str,
    module_owners: &HashMap<String, String>,
    is_root_target: bool,
) -> Result<()> {
    for fact in &state.facts {
        if fact.scoped && !state.any_uses_plugin(&fact.module, active_uses) {
            continue;
        }
        let table_str = fact.table.path.parts().join("/");
        let Some(schema) = engine.registry.lookup(&table_str).cloned() else {
            return Err(Error::at(
                fact.span,
                format!("unknown table `{table_str}` in `fact` declaration"),
            ));
        };
        if let Some(target_table) = schema.canonical_name.strip_prefix("compiler/").map(|_| schema.canonical_name.as_str()) {
            let target_mod = match &fact.payload {
                ast::FactPayload::Row(fields) => fields
                    .iter()
                    .find_map(|rf| {
                        if let ast::RecordFieldInit::Field { path, value: Some(v), .. } = rf {
                            if let Some(ast::OpticSeg::Field(col)) = path.last() {
                                if matches!(col.text.as_str(), "module" | "in_module" | "target_module") {
                                    if let MetaValue::ModulePath(s) | MetaValue::String(s) | MetaValue::Symbol(s) = eval_meta_const_term(v) {
                                        return Some(s);
                                    }
                                }
                            }
                        }
                        None
                    })
                    .unwrap_or_else(|| fact.module.clone()),
                _ => fact.module.clone(),
            };
            let rule_owner = module_owners.get(&fact.module).map(String::as_str);
            let target_owner = module_owners.get(&target_mod).map(String::as_str);
            let same_package = match (rule_owner, target_owner) {
                (Some(ro), Some(to)) => ro == to,
                (Some(_), None) | (None, Some(_)) => false,
                (None, None) => fact.module == target_mod || target_mod == fact.module,
            };
            let ctx = crate::pkg::MetaWriteAuthContext {
                rule_name: "<fact>",
                rule_module: &fact.module,
                target_table,
                same_package,
                is_root_package: is_root_target && (rule_owner.is_none() || rule_owner == Some(root_package)),
                is_world_scope: false,
                scoped_derive_authorized: false,
                open_variant_owned_by_rule_pkg: same_package,
                wrap_mode: None,
                artifact_rel_path: None,
                grants: meta_plugins,
                local_use_meta: &[],
                span: Some(fact.span),
            };
            crate::pkg::authorize_meta_write(&ctx)?;
        }

        match &fact.payload {
            ast::FactPayload::Row(fields) => {
                let mut row = vec![MetaValue::Unit; schema.columns.len()];
                for rf in fields {
                    if let ast::RecordFieldInit::Field { path, value, .. } = rf {
                        if let Some(ast::OpticSeg::Field(col)) = path.last() {
                            let Some(ci) = schema.col_index(&col.text) else {
                                return Err(Error::at(
                                    col.span,
                                    format!(
                                        "unknown column `{}` in table `{}`",
                                        col.text, schema.canonical_name
                                    ),
                                ));
                            };
                            let raw = value
                                .as_ref()
                                .map(eval_meta_const_term)
                                .unwrap_or(MetaValue::Unit);
                            if crate::meta_tables::text_in_type_expr_column(&raw, &schema.columns[ci].col_type) {
                                return Err(Error::at(
                                    col.span,
                                    format!(
                                        "column `{}` of `{}` holds a `TypeExpr`, which a string cannot spell; write the type with `quote-type` in a rule",
                                        col.text, schema.canonical_name
                                    ),
                                ));
                            }
                            row[ci] = crate::meta_tables::coerce_meta_value_for_col(
                                raw,
                                &schema.columns[ci].col_type,
                            );
                        }
                    }
                }
                engine
                    .try_insert_fact_deferred_fk(schema.id, &row)
                    .map_err(|e| Error::at(fact.span, e.to_string()))?;
            }
            ast::FactPayload::LatticeCell { keys, value } => {
                let key_vals: Vec<MetaValue> = keys
                    .iter()
                    .enumerate()
                    .map(|(i, k)| {
                        let raw = eval_meta_const_term(k);
                        schema
                            .columns
                            .get(i)
                            .map(|c| crate::meta_tables::coerce_meta_value_for_col(raw.clone(), &c.col_type))
                            .unwrap_or(raw)
                    })
                    .collect();
                let val = eval_meta_const_term(value);
                if schema.lattice.is_some() {
                    engine
                        .join_lattice_fact(schema.id, &key_vals, &val, fact.span)
                        .map_err(|e| Error::at(fact.span, e.to_string()))?;
                } else {
                    let mut full = key_vals;
                    full.push(val);
                    engine.insert_fact(schema.id, &full);
                }
            }
        }
    }
    Ok(())
}

/// Canonical `ExpSite` + provenance registration helper for declarations injected by `meta rule`.
pub fn stamp_meta_generated_decl(
    decl: &mut ast::Decl,
    rule_name: &str,
    rule_module: &str,
    deriv_id: Option<u32>,
    origin_file: &str,
) {
    let sp = match decl {
        ast::Decl::Data(x) => x.span,
        ast::Decl::Instance(x) => x.span,
        ast::Decl::ValueSig { span, .. } => *span,
        ast::Decl::Equation { eq, .. } => eq.span,
        _ => Span::new(1, 1),
    };
    let site = crate::lexer::ExpSite {
        name: format!("meta rule `{rule_name}`"),
        call: sp,
        origin: origin_file.to_string(),
        template: sp,
        parent: None,
        derivation: deriv_id,
    };
    let _ = rule_module;
    let stamped_span = crate::lexer::record_expansion(site);
    let _ = stamped_span;
}

/// Decode converged tables and lattices into `MetaValue` matrices for `meta test`.
pub fn snapshot_all_tables(engine: &MetaEngine<'_>) -> (HashMap<String, Vec<Vec<MetaValue>>>, HashMap<String, Vec<String>>) {
    let mut tables = HashMap::new();
    let mut cols = HashMap::new();
    for schema in engine.registry.all_schemas() {
        let rows = if let Some(lat) = engine.lattices.get(&schema.id) {
            let mut out = Vec::with_capacity(lat.key_count());
            for kid in 0..lat.key_count() {
                let mut full: Vec<MetaValue> = lat
                    .keys_table
                    .row(kid)
                    .iter()
                    .map(|&w| {
                        engine
                            .interner
                            .resolve_value(w)
                            .cloned()
                            .unwrap_or(MetaValue::Unit)
                    })
                    .collect();
                full.push(lat.get_by_key_id(&engine.interner, kid));
                out.push(full);
            }
            out
        } else {
            engine.table_rows_decoded(schema.id)
        };
        let col_names: Vec<String> = schema.columns.iter().map(|c| c.name.clone()).collect();
        tables.insert(schema.canonical_name.clone(), rows);
        cols.insert(schema.canonical_name.clone(), col_names);
    }
    (tables, cols)
}
